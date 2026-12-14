//! Claude Code: the only official source of plan limits is the JSON Claude Code sends to a
//! status line command. RefillBar can act as that command: it saves `rate_limits` to a local
//! file and prints a short status line. The app reads the file. No token is ever read.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::model::{
    ProviderReport, QuotaGroup, QuotaWindow, Status, WindowKind, mark_passed, remaining_from_used,
};
use crate::process::home_dir;

pub const ID: &str = "claude";
pub const NAME: &str = "Claude Code";

pub struct Claude;

impl super::Provider for Claude {
    fn id(&self) -> &'static str {
        ID
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn fetch(&self, now: i64) -> ProviderReport {
        fetch(now)
    }
}
pub const BRIDGE_FLAG: &str = "--claude-statusline";

pub fn data_file() -> Option<PathBuf> {
    Some(
        crate::dirs::data_dir()?
            .join("RefillBar")
            .join("claude-rate-limits.json"),
    )
}

/// Where RefillBar keeps the user's own status line while it is chained behind RefillBar.
/// Outside the install folder, so an update or reinstall never loses it. Same folder as the app's
/// settings (Tauri's config dir for the `dev.thread.refillbar` identifier).
pub fn chain_file() -> Option<PathBuf> {
    Some(
        crate::dirs::config_dir()?
            .join("dev.thread.refillbar")
            .join("claude-chained-statusline.json"),
    )
}

/// The user's own status line that RefillBar runs after reading the limits, if chained.
pub fn chained_status_line() -> Option<Value> {
    let text = fs::read_to_string(chain_file()?).ok()?;
    serde_json::from_str::<Value>(&text)
        .ok()
        .filter(Value::is_object)
}

pub fn claude_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join(".claude")))
}

pub fn settings_file() -> Option<PathBuf> {
    claude_dir().map(|dir| dir.join("settings.json"))
}

// ---------------------------------------------------------------- bridge (runs inside Claude Code)

/// Entry point for `refillbar --claude-statusline`. Must be fast and must never fail loudly.
pub fn run_bridge() {
    let mut input = String::new();
    if std::io::stdin()
        .take(1 << 20)
        .read_to_string(&mut input)
        .is_err()
    {
        return;
    }
    // Some Windows shells put a byte order mark before piped text.
    let input = input.strip_prefix('\u{feff}').unwrap_or(&input).to_owned();
    let now = crate::time::now_unix();
    if let (Some(record), Some(path)) = (capture(&input, now), data_file()) {
        save_record(&path, &record, now);
    }
    // Chained: the user's own status line gets the same input and its output is shown unchanged.
    let chained = chained_status_line()
        .as_ref()
        .and_then(|line| line.get("command")?.as_str().map(str::to_owned))
        .and_then(|command| run_chained(&command, &input));
    match chained {
        Some(output) => print!("{output}"),
        None => println!("{}", status_text(&input)),
    }
}

/// Runs the user's status line command the way Claude Code does on this system: Git Bash when it
/// is available, otherwise PowerShell. Returns its output, or None if it failed or took too long.
pub fn run_chained(command: &str, input: &str) -> Option<String> {
    let mut process = chained_shell(command);
    process
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x0800_0000);
    }
    let output = crate::process::run_with_input(
        process,
        Some(input.as_bytes().to_vec()),
        std::time::Duration::from_secs(5),
    )
    .ok()?;
    (!output.trim().is_empty()).then_some(output)
}

fn chained_shell(command: &str) -> std::process::Command {
    if let Some(bash) = git_bash() {
        let mut process = std::process::Command::new(bash);
        process.args(["-c", command]);
        return process;
    }
    if cfg!(windows) {
        let mut process = std::process::Command::new("powershell.exe");
        process.args(["-NoProfile", "-NonInteractive", "-Command", command]);
        process
    } else {
        let mut process = std::process::Command::new("sh");
        process.args(["-c", command]);
        process
    }
}

/// Git for Windows' bash, never WSL's `C:\Windows\System32\bash.exe`.
fn git_bash() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    if let Some(path) = std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
    {
        return Some(path);
    }
    let git = match crate::process::find_on_path("git")? {
        crate::process::Launcher::Native(path) | crate::process::Launcher::Shim(path) => path,
    };
    // git.exe lives in <Git>\cmd or <Git>\bin; bash.exe in <Git>\bin or <Git>\usr\bin.
    let root = git.parent()?.parent()?;
    [
        root.join("bin").join("bash.exe"),
        root.join("usr").join("bin").join("bash.exe"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
}

/// Several Claude Code sessions can run the bridge at once: each writes its own temporary file,
/// and a record never replaces one observed later.
fn save_record(path: &Path, record: &str, now: i64) {
    let newer_exists = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.get("observed_at")?.as_i64())
        .is_some_and(|observed| observed > now);
    if newer_exists {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let temporary = unique_temporary(path);
    if fs::write(&temporary, record).is_err() || fs::rename(&temporary, path).is_err() {
        let _ = fs::remove_file(&temporary);
    }
}

fn unique_temporary(path: &Path) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos())
        .unwrap_or(0);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.{}-{nanos}.tmp", std::process::id()))
}

/// Keeps only the rate limits, never the rest of the session JSON (paths, session id, model).
pub fn capture(input: &str, now: i64) -> Option<String> {
    let value: Value = serde_json::from_str(input).ok()?;
    let limits = value.get("rate_limits")?.as_object()?;
    let mut kept = Map::new();
    for key in ["five_hour", "seven_day"] {
        if let Some(window) = limits.get(key) {
            let used = window.get("used_percentage").and_then(Value::as_f64);
            let resets = window.get("resets_at").and_then(Value::as_i64);
            if let Some(used) = used {
                kept.insert(
                    key.into(),
                    json!({"used_percentage": used, "resets_at": resets}),
                );
            }
        }
    }
    if kept.is_empty() {
        return None;
    }
    Some(json!({"version": 1, "observed_at": now, "rate_limits": kept}).to_string())
}

pub fn status_text(input: &str) -> String {
    let value: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let part = |key: &str, label: &str| {
        value
            .pointer(&format!("/rate_limits/{key}/used_percentage"))
            .and_then(Value::as_f64)
            .map(|used| format!("{label} {:.0}% left", remaining_from_used(used)))
    };
    let parts: Vec<String> = [part("five_hour", "5h"), part("seven_day", "7d")]
        .into_iter()
        .flatten()
        .collect();
    if parts.is_empty() {
        "RefillBar".into()
    } else {
        format!("RefillBar · {}", parts.join(" · "))
    }
}

// ---------------------------------------------------------------- reading (runs in the app)

/// Claude Code sends limits only while it is in use; older records are shown as last known.
const FRESH_SECONDS: i64 = 10 * 60;

pub fn fetch(now: i64) -> ProviderReport {
    let installed = claude_dir().is_some_and(|dir| dir.is_dir());
    let connected = settings_file()
        .and_then(|path| fs::read_to_string(path).ok())
        .is_some_and(|text| is_ours(&text));
    let record = data_file().and_then(|path| fs::read_to_string(path).ok());
    match (
        record.as_deref().and_then(parse_record),
        connected,
        installed,
    ) {
        (Some((mut groups, observed_at)), connected, _) => {
            mark_passed(&mut groups, now);
            let fresh = connected && now - observed_at <= FRESH_SECONDS;
            ProviderReport {
                source: Some("status-line".into()),
                groups,
                observed_at: Some(observed_at),
                detail: (!connected)
                    .then(|| "status line bridge is off; showing the last saved values".into()),
                ..ProviderReport::empty(
                    ID,
                    NAME,
                    if fresh { Status::Ok } else { Status::Stale },
                    now,
                    None,
                )
            }
        }
        (None, true, _) => ProviderReport::empty(ID, NAME, Status::NoData, now, None),
        (None, false, true) => ProviderReport::empty(ID, NAME, Status::NotConnected, now, None),
        (None, false, false) => ProviderReport::empty(ID, NAME, Status::NotInstalled, now, None),
    }
}

pub fn parse_record(text: &str) -> Option<(Vec<QuotaGroup>, i64)> {
    let value: Value = serde_json::from_str(text).ok()?;
    let observed = value.get("observed_at")?.as_i64()?;
    let windows: Vec<QuotaWindow> = [("five_hour", 300), ("seven_day", 10080)]
        .into_iter()
        .filter_map(|(key, minutes)| {
            let window = value.pointer(&format!("/rate_limits/{key}"))?;
            Some(QuotaWindow {
                kind: WindowKind::from_minutes(Some(minutes)),
                window_minutes: Some(minutes),
                remaining_percent: remaining_from_used(window.get("used_percentage")?.as_f64()?),
                resets_at: window.get("resets_at").and_then(Value::as_i64),
                reset_passed: false,
            })
        })
        .collect();
    (!windows.is_empty()).then(|| {
        (
            vec![QuotaGroup {
                label: "Claude".into(),
                windows,
            }],
            observed,
        )
    })
}

// ---------------------------------------------------------------- connecting the bridge

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum BridgeState {
    /// Claude Code's settings point the status line at RefillBar. `chained`: the user's own
    /// status line runs behind RefillBar and is still what Claude Code shows.
    Connected { chained: bool },
    /// No status line is configured; RefillBar can connect.
    Available,
    /// Another status line is configured; RefillBar will not replace it.
    Occupied,
    /// Claude Code is not installed or its settings cannot be read.
    Unavailable,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BridgeError {
    Occupied,
    InvalidSettings,
    /// The executable path cannot be written as a command both shells run the same way.
    UnsafePath,
    /// Claude Code changed its settings while RefillBar was editing them.
    Changed,
    /// Chaining needs an existing status line command to run.
    NothingToChain,
    Io,
}

/// The status line command. Claude Code runs it through Git Bash or PowerShell on Windows, which
/// quote differently, so the path is written without quotes and must contain only characters that
/// mean the same in both. On Windows a path with spaces is replaced by its short (8.3) form.
pub fn bridge_command(executable: &Path) -> Option<String> {
    let path = shell_safe(executable)?;
    Some(format!("{path} {BRIDGE_FLAG}"))
}

/// The program Claude Code should start. An AppImage runs from a temporary mount that is gone
/// once it exits, so the AppImage file itself is used.
pub fn bridge_program() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .or_else(|| std::env::current_exe().ok())
}

fn plain(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '/' | '.' | '_' | '-' | '~'))
}

fn shell_safe(executable: &Path) -> Option<String> {
    let direct = executable.to_string_lossy().replace('\\', "/");
    if plain(&direct) {
        return Some(direct);
    }
    if !cfg!(windows) {
        // macOS and Linux run the status line through sh, where single quotes keep any path as is.
        let path = executable.to_str()?;
        return (!path.contains(['\'', '\n'])).then(|| format!("'{path}'"));
    }
    let short = short_path(executable)?.replace('\\', "/");
    plain(&short).then_some(short)
}

#[cfg(windows)]
fn short_path(path: &Path) -> Option<String> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetShortPathNameW(long: *const u16, short: *mut u16, length: u32) -> u32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer = vec![0u16; 1024];
    // SAFETY: `wide` is NUL-terminated and `buffer` holds `buffer.len()` elements.
    let length =
        unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32) }
            as usize;
    (length > 0 && length < buffer.len()).then(|| {
        std::ffi::OsString::from_wide(&buffer[..length])
            .to_string_lossy()
            .into_owned()
    })
}

#[cfg(not(windows))]
fn short_path(_path: &Path) -> Option<String> {
    None
}

/// True only for a command RefillBar wrote: one executable named refillbar(.exe), then the flag.
/// Another tool that merely passes the same flag is not RefillBar's.
pub fn command_is_ours(command: &str) -> bool {
    let Some(program) = command.trim().strip_suffix(BRIDGE_FLAG).map(str::trim_end) else {
        return false;
    };
    let quoted = program.len() >= 3
        && ((program.starts_with('"') && program.ends_with('"'))
            || (program.starts_with('\'') && program.ends_with('\'')));
    if program.is_empty() || program.contains(char::is_whitespace) && !quoted {
        return false;
    }
    let program = if quoted {
        &program[1..program.len() - 1]
    } else {
        program
    };
    if program.is_empty() || program.contains(['"', '\'']) {
        return false;
    }
    let name = program
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(program)
        .to_ascii_lowercase();
    // The 8.3 short form of refillbar.exe is REFILL~1.EXE (or ~2, ~3...).
    name == "refillbar.exe"
        || name == "refillbar"
        || (name.starts_with("refill~") && name.ends_with(".exe"))
        // Linux AppImage, e.g. RefillBar_0.1.0_amd64.AppImage
        || (name.starts_with("refillbar") && name.ends_with(".appimage"))
}

fn status_line_is_ours(status_line: &Value) -> bool {
    status_line.get("type").and_then(Value::as_str) == Some("command")
        && status_line
            .get("command")
            .and_then(Value::as_str)
            .is_some_and(command_is_ours)
}

pub fn is_ours(settings: &str) -> bool {
    serde_json::from_str::<Value>(settings)
        .ok()
        .and_then(|value| value.get("statusLine").map(status_line_is_ours))
        .unwrap_or(false)
}

pub fn bridge_state() -> BridgeState {
    let Some(dir) = claude_dir().filter(|dir| dir.is_dir()) else {
        return BridgeState::Unavailable;
    };
    match fs::read_to_string(dir.join("settings.json")) {
        Err(_) => BridgeState::Available,
        Ok(text) if is_ours(&text) => BridgeState::Connected {
            chained: chained_status_line().is_some(),
        },
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) if value.get("statusLine").is_some() => BridgeState::Occupied,
            Ok(_) => BridgeState::Available,
            Err(_) => BridgeState::Unavailable,
        },
    }
}

/// Adds RefillBar as the status line. Keeps every other setting and key order; refuses to replace a foreign status line.
/// Puts RefillBar in front of an existing status line. Returns the new settings and the user's
/// original status line, which RefillBar then runs itself. Display options such as `padding`
/// stay as the user set them; only the command changes.
pub fn chain_onto(settings: &str, command: &str) -> Result<(String, Value), BridgeError> {
    let mut value: Value =
        serde_json::from_str(settings).map_err(|_| BridgeError::InvalidSettings)?;
    let object = value.as_object_mut().ok_or(BridgeError::InvalidSettings)?;
    let original = object
        .get("statusLine")
        .filter(|line| !status_line_is_ours(line))
        .filter(|line| line.get("command").and_then(Value::as_str).is_some())
        .cloned()
        .ok_or(BridgeError::NothingToChain)?;
    let mut ours = original.clone();
    let line = ours.as_object_mut().ok_or(BridgeError::InvalidSettings)?;
    line.insert("type".into(), json!("command"));
    line.insert("command".into(), json!(command));
    object.insert("statusLine".into(), ours);
    let text = serde_json::to_string_pretty(&value).map_err(|_| BridgeError::InvalidSettings)?;
    Ok((text + "\n", original))
}

pub fn with_bridge(settings: Option<&str>, command: &str) -> Result<String, BridgeError> {
    let mut value: Value = match settings.map(str::trim) {
        None | Some("") => Value::Object(Map::new()),
        Some(text) => serde_json::from_str(text).map_err(|_| BridgeError::InvalidSettings)?,
    };
    let object = value.as_object_mut().ok_or(BridgeError::InvalidSettings)?;
    if object
        .get("statusLine")
        .is_some_and(|existing| !status_line_is_ours(existing))
    {
        return Err(BridgeError::Occupied);
    }
    object.insert(
        "statusLine".into(),
        json!({"type": "command", "command": command, "padding": 0}),
    );
    serde_json::to_string_pretty(&value)
        .map(|text| text + "\n")
        .map_err(|_| BridgeError::InvalidSettings)
}

/// Removes the status line only if it is RefillBar's.
/// Removes RefillBar's status line, putting the user's original back when it was chained.
pub fn without_bridge(
    settings: &str,
    original: Option<&Value>,
) -> Result<Option<String>, BridgeError> {
    if !is_ours(settings) {
        return Ok(None);
    }
    let mut value: Value =
        serde_json::from_str(settings).map_err(|_| BridgeError::InvalidSettings)?;
    let object = value.as_object_mut().ok_or(BridgeError::InvalidSettings)?;
    match original {
        Some(original) => object.insert("statusLine".into(), original.clone()),
        None => object.remove("statusLine"),
    };
    serde_json::to_string_pretty(&value)
        .map(|text| Some(text + "\n"))
        .map_err(|_| BridgeError::InvalidSettings)
}

pub fn connect(executable: &Path) -> Result<(), BridgeError> {
    let path = settings_file().ok_or(BridgeError::Io)?;
    let command = bridge_command(executable).ok_or(BridgeError::UnsafePath)?;
    let current = read_settings(&path)?;
    let updated = with_bridge(current.as_deref(), &command)?;
    replace_settings(&path, current.as_deref(), &updated)
}

/// Connects in front of the user's existing status line, which keeps working unchanged.
pub fn connect_chained(executable: &Path) -> Result<(), BridgeError> {
    let path = settings_file().ok_or(BridgeError::Io)?;
    let chain = chain_file().ok_or(BridgeError::Io)?;
    let command = bridge_command(executable).ok_or(BridgeError::UnsafePath)?;
    let current = read_settings(&path)?.ok_or(BridgeError::NothingToChain)?;
    let (updated, original) = chain_onto(&current, &command)?;
    // The original is saved first: if anything later fails, nothing of the user's is lost.
    if let Some(parent) = chain.parent() {
        fs::create_dir_all(parent).map_err(|_| BridgeError::Io)?;
    }
    let text = serde_json::to_string_pretty(&original).map_err(|_| BridgeError::Io)?;
    fs::write(&chain, text).map_err(|_| BridgeError::Io)?;
    replace_settings(&path, Some(&current), &updated).inspect_err(|_| {
        let _ = fs::remove_file(&chain);
    })
}

pub fn disconnect() -> Result<(), BridgeError> {
    let path = settings_file().ok_or(BridgeError::Io)?;
    let original = chained_status_line();
    let Some(current) = read_settings(&path)? else {
        return Ok(());
    };
    if let Some(updated) = without_bridge(&current, original.as_ref())? {
        replace_settings(&path, Some(&current), &updated)?;
    }
    // Only once the user's status line is back in settings.json.
    if let Some(chain) = chain_file() {
        let _ = fs::remove_file(chain);
    }
    Ok(())
}

/// `None` only when the file does not exist. Any other read failure (locked, not UTF-8) stops the
/// change, so an unreadable file is never treated as empty and overwritten.
fn read_settings(path: &Path) -> Result<Option<String>, BridgeError> {
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| BridgeError::InvalidSettings),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(BridgeError::Io),
    }
}

/// Writes the new settings through a temporary file. No copy of the settings is kept anywhere
/// else (they may hold secrets). If Claude Code changed the file meanwhile, nothing is written.
fn replace_settings(path: &Path, expected: Option<&str>, updated: &str) -> Result<(), BridgeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| BridgeError::Io)?;
    }
    let temporary = unique_temporary(path);
    if fs::write(&temporary, updated).is_err() {
        let _ = fs::remove_file(&temporary);
        return Err(BridgeError::Io);
    }
    let unchanged = read_settings(path).ok().as_ref().map(Option::as_deref) == Some(expected);
    if !unchanged {
        let _ = fs::remove_file(&temporary);
        return Err(BridgeError::Changed);
    }
    fs::rename(&temporary, path).map_err(|_| {
        let _ = fs::remove_file(&temporary);
        BridgeError::Io
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS: &str = r#"{"session_id":"secret-session","cwd":"C:\\work","model":{"id":"x"},
        "rate_limits":{"five_hour":{"used_percentage":23.5,"resets_at":1738425600},
        "seven_day":{"used_percentage":41.2,"resets_at":1738857600}}}"#;

    #[test]
    fn capture_keeps_only_rate_limits() {
        let record = capture(STATUS, 1000).unwrap();
        assert!(
            !record.contains("secret-session")
                && !record.contains("work")
                && !record.contains("model")
        );
        let (groups, observed) = parse_record(&record).unwrap();
        assert_eq!(observed, 1000);
        assert_eq!(groups[0].windows.len(), 2);
        assert_eq!(groups[0].windows[0].kind, WindowKind::FiveHour);
        assert!((groups[0].windows[0].remaining_percent - 76.5).abs() < 1e-9);
        assert_eq!(groups[0].windows[1].resets_at, Some(1_738_857_600));
    }

    #[test]
    fn nothing_is_saved_without_rate_limits() {
        assert_eq!(capture(r#"{"session_id":"x"}"#, 1), None);
        assert_eq!(capture(r#"{"rate_limits":{}}"#, 1), None);
        assert_eq!(capture("garbage", 1), None);
    }

    #[test]
    fn keeps_a_single_reported_window() {
        let record = capture(
            r#"{"rate_limits":{"seven_day":{"used_percentage":10,"resets_at":5}}}"#,
            2,
        )
        .unwrap();
        let (groups, _) = parse_record(&record).unwrap();
        assert_eq!(groups[0].windows.len(), 1);
        assert_eq!(groups[0].windows[0].kind, WindowKind::Weekly);
    }

    #[test]
    fn status_text_is_short() {
        assert_eq!(status_text(STATUS), "RefillBar · 5h 76% left · 7d 59% left");
        assert_eq!(status_text("{}"), "RefillBar");
    }

    const OURS: &str = "C:/Users/me/AppData/Local/RefillBar/refillbar.exe --claude-statusline";

    #[test]
    fn the_command_runs_the_same_in_bash_and_powershell() {
        assert_eq!(
            bridge_command(Path::new(
                r"C:\Users\me\AppData\Local\RefillBar\refillbar.exe"
            ))
            .as_deref(),
            Some(OURS)
        );
        // Quotes, `$` and spaces would be read differently by the two shells.
        assert!(!plain("C:/Program Files/RefillBar/refillbar.exe"));
        assert!(!plain("C:/Users/a$b/refillbar.exe"));
        assert!(!plain("\"C:/x/refillbar.exe\""));
        assert!(plain("C:/PROGRA~1/REFILL~1/REFILL~1.EXE"));
    }

    #[test]
    fn only_refillbars_own_command_counts_as_ours() {
        assert!(command_is_ours(OURS));
        assert!(command_is_ours(
            "C:/PROGRA~1/RefillBar/REFILL~1.EXE --claude-statusline"
        ));
        assert!(command_is_ours(
            "\"C:/Program Files/RefillBar/refillbar.exe\" --claude-statusline"
        ));
        for foreign in [
            "node my-line.js --claude-statusline",
            "C:/tools/wrapper.exe --claude-statusline",
            "bash -c 'refillbar.exe --claude-statusline'",
            "C:/x/refillbar.exe --claude-statusline && rm -rf ~",
            "C:/x/refillbar.exe",
        ] {
            assert!(!command_is_ours(foreign), "{foreign}");
        }
        let wrapper =
            r#"{"statusLine":{"type":"command","command":"node line.js --claude-statusline"}}"#;
        assert!(!is_ours(wrapper));
        assert_eq!(with_bridge(Some(wrapper), OURS), Err(BridgeError::Occupied));
        assert_eq!(without_bridge(wrapper, None), Ok(None));
    }

    #[test]
    fn connects_without_touching_other_settings() {
        let settings = r#"{"model":"opus","hooks":{"Stop":[]},"permissions":{"allow":["Read"]}}"#;
        let updated = with_bridge(Some(settings), OURS).unwrap();
        let value: Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(value["model"], "opus");
        assert_eq!(value["permissions"]["allow"][0], "Read");
        assert_eq!(value["statusLine"]["command"], OURS);
        let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["model", "hooks", "permissions", "statusLine"]);
        assert!(is_ours(&updated));
        // Reconnecting replaces only our own entry.
        assert!(with_bridge(Some(&updated), "D:/new/refillbar.exe --claude-statusline").is_ok());
    }

    #[test]
    fn never_replaces_a_foreign_status_line() {
        let settings = r#"{"statusLine":{"type":"command","command":"~/.claude/my-line.sh"}}"#;
        assert_eq!(
            with_bridge(Some(settings), OURS),
            Err(BridgeError::Occupied)
        );
        assert_eq!(without_bridge(settings, None), Ok(None));
    }

    #[test]
    fn handles_missing_and_invalid_settings() {
        assert!(is_ours(&with_bridge(None, OURS).unwrap()));
        assert_eq!(
            with_bridge(Some("{ broken"), OURS),
            Err(BridgeError::InvalidSettings)
        );
        assert_eq!(
            with_bridge(Some("[1,2]"), OURS),
            Err(BridgeError::InvalidSettings)
        );
    }

    #[test]
    fn disconnect_removes_only_our_entry() {
        let connected = with_bridge(Some(r#"{"model":"opus"}"#), OURS).unwrap();
        let removed = without_bridge(&connected, None).unwrap().unwrap();
        let value: Value = serde_json::from_str(&removed).unwrap();
        assert_eq!(value, json!({"model": "opus"}));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("refillbar-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn unreadable_settings_are_never_overwritten() {
        let dir = scratch("utf8");
        let path = dir.join("settings.json");
        fs::write(&path, [0xff, 0xfe, b'{', b'}']).unwrap();
        assert_eq!(read_settings(&path), Err(BridgeError::InvalidSettings));
        assert_eq!(read_settings(&dir.join("missing.json")), Ok(None));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn replace_refuses_when_the_file_changed_and_leaves_no_copies() {
        let dir = scratch("replace");
        let path = dir.join("settings.json");
        fs::write(&path, "{\"a\":1}").unwrap();
        assert_eq!(
            replace_settings(&path, Some("{\"a\":0}"), "{}"),
            Err(BridgeError::Changed)
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"a\":1}");
        replace_settings(&path, Some("{\"a\":1}"), "{\"a\":2}").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"a\":2}");
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(
            names,
            ["settings.json"],
            "no backup or temporary file may remain"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_older_record_never_replaces_a_newer_one() {
        let dir = scratch("record");
        let path = dir.join("claude-rate-limits.json");
        let newer = capture(STATUS, 2000).unwrap();
        save_record(&path, &newer, 2000);
        save_record(&path, &capture(STATUS, 1000).unwrap(), 1000);
        assert_eq!(fs::read_to_string(&path).unwrap(), newer);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn chaining_keeps_the_users_status_line_and_its_display_options() {
        let settings = r#"{"model":"opus","statusLine":{"type":"command","command":"bash ~/.claude/statusline-command.sh","padding":2}}"#;
        let (updated, original) = chain_onto(settings, OURS).unwrap();
        let value: Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(value["statusLine"]["command"], OURS);
        assert_eq!(
            value["statusLine"]["padding"], 2,
            "the user's padding is kept"
        );
        assert_eq!(value["model"], "opus");
        assert!(is_ours(&updated));
        assert_eq!(original["command"], "bash ~/.claude/statusline-command.sh");
        // Disconnecting puts the original back exactly.
        let restored = without_bridge(&updated, Some(&original)).unwrap().unwrap();
        let restored: Value = serde_json::from_str(&restored).unwrap();
        assert_eq!(restored, serde_json::from_str::<Value>(settings).unwrap());
    }

    #[test]
    fn chaining_needs_a_foreign_command() {
        assert_eq!(
            chain_onto(r#"{"model":"x"}"#, OURS),
            Err(BridgeError::NothingToChain)
        );
        let ours = with_bridge(None, OURS).unwrap();
        assert_eq!(chain_onto(&ours, OURS), Err(BridgeError::NothingToChain));
        assert_eq!(
            chain_onto("{ broken", OURS),
            Err(BridgeError::InvalidSettings)
        );
    }

    #[test]
    fn the_chained_command_gets_the_input_and_its_output_is_passed_through() {
        if git_bash().is_none() && cfg!(windows) {
            return; // needs Git Bash, as Claude Code itself does on Windows
        }
        let output = run_chained("read line; echo \"got: $line\"", "{\"x\":1}\n").unwrap();
        assert_eq!(output.trim(), "got: {\"x\":1}");
        assert_eq!(run_chained("exit 3", "{}"), None);
    }

    #[test]
    fn recognises_macos_and_linux_commands() {
        assert!(command_is_ours(
            "/Applications/RefillBar.app/Contents/MacOS/refillbar --claude-statusline"
        ));
        assert!(command_is_ours(
            "'/home/me/My Apps/RefillBar_0.1.0_amd64.AppImage' --claude-statusline"
        ));
        assert!(!command_is_ours(
            "'/x/refillbar' && rm -rf ~ '/y/refillbar' --claude-statusline"
        ));
        assert!(!command_is_ours("'/x/other.AppImage' --claude-statusline"));
        assert!(!command_is_ours("'' --claude-statusline"));
        assert!(!command_is_ours("' --claude-statusline"));
    }

    #[cfg(not(windows))]
    #[test]
    fn unix_paths_with_spaces_are_single_quoted() {
        let command = bridge_command(Path::new("/home/me/My Apps/refillbar")).unwrap();
        assert_eq!(command, "'/home/me/My Apps/refillbar' --claude-statusline");
        assert!(command_is_ours(&command));
        assert_eq!(bridge_command(Path::new("/x/it's/refillbar")), None);
    }
}

//! Claude Code: the only official source of plan limits is the JSON Claude Code sends to a
//! status line command. QuotaDeck can act as that command: it saves `rate_limits` to a local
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
pub const BRIDGE_FLAG: &str = "--claude-statusline";

pub fn data_file() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join(".local").join("share")))?;
    Some(base.join("QuotaDeck").join("claude-rate-limits.json"))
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

/// Entry point for `quotadeck --claude-statusline`. Must be fast and must never fail loudly.
pub fn run_bridge() {
    let mut input = String::new();
    if std::io::stdin()
        .take(1 << 20)
        .read_to_string(&mut input)
        .is_err()
    {
        return;
    }
    let now = crate::time::now_unix();
    if let (Some(record), Some(path)) = (capture(&input, now), data_file()) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let temporary = path.with_extension("json.tmp");
        if fs::write(&temporary, &record).is_ok() {
            let _ = fs::rename(&temporary, &path);
        }
    }
    println!("{}", status_text(&input));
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
        "QuotaDeck".into()
    } else {
        format!("QuotaDeck · {}", parts.join(" · "))
    }
}

// ---------------------------------------------------------------- reading (runs in the app)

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
            ProviderReport {
                source: Some("status-line".into()),
                groups,
                observed_at: Some(observed_at),
                detail: (!connected)
                    .then(|| "status line bridge is off; showing the last saved values".into()),
                ..ProviderReport::empty(
                    ID,
                    NAME,
                    if connected { Status::Ok } else { Status::Stale },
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
    /// Claude Code's settings point the status line at QuotaDeck.
    Connected,
    /// No status line is configured; QuotaDeck can connect.
    Available,
    /// Another status line is configured; QuotaDeck will not replace it.
    Occupied,
    /// Claude Code is not installed or its settings cannot be read.
    Unavailable,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BridgeError {
    Occupied,
    InvalidSettings,
    Io,
}

pub fn bridge_command(executable: &Path) -> String {
    // Forward slashes work both in Git Bash, which Claude Code uses on Windows, and in cmd.
    format!(
        "\"{}\" {BRIDGE_FLAG}",
        executable.to_string_lossy().replace('\\', "/")
    )
}

pub fn is_ours(settings: &str) -> bool {
    serde_json::from_str::<Value>(settings)
        .ok()
        .and_then(|value| {
            value
                .pointer("/statusLine/command")?
                .as_str()
                .map(|command| command.contains(BRIDGE_FLAG))
        })
        .unwrap_or(false)
}

pub fn bridge_state() -> BridgeState {
    let Some(dir) = claude_dir().filter(|dir| dir.is_dir()) else {
        return BridgeState::Unavailable;
    };
    match fs::read_to_string(dir.join("settings.json")) {
        Err(_) => BridgeState::Available,
        Ok(text) if is_ours(&text) => BridgeState::Connected,
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) if value.get("statusLine").is_some() => BridgeState::Occupied,
            Ok(_) => BridgeState::Available,
            Err(_) => BridgeState::Unavailable,
        },
    }
}

/// Adds QuotaDeck as the status line. Keeps every other setting and key order; refuses to replace a foreign status line.
pub fn with_bridge(settings: Option<&str>, command: &str) -> Result<String, BridgeError> {
    let mut value: Value = match settings.map(str::trim) {
        None | Some("") => Value::Object(Map::new()),
        Some(text) => serde_json::from_str(text).map_err(|_| BridgeError::InvalidSettings)?,
    };
    let object = value.as_object_mut().ok_or(BridgeError::InvalidSettings)?;
    if let Some(existing) = object.get("statusLine") {
        let ours = existing
            .get("command")
            .and_then(Value::as_str)
            .is_some_and(|command| command.contains(BRIDGE_FLAG));
        if !ours {
            return Err(BridgeError::Occupied);
        }
    }
    object.insert(
        "statusLine".into(),
        json!({"type": "command", "command": command, "padding": 0}),
    );
    serde_json::to_string_pretty(&value)
        .map(|text| text + "\n")
        .map_err(|_| BridgeError::InvalidSettings)
}

/// Removes the status line only if it is QuotaDeck's.
pub fn without_bridge(settings: &str) -> Result<Option<String>, BridgeError> {
    if !is_ours(settings) {
        return Ok(None);
    }
    let mut value: Value =
        serde_json::from_str(settings).map_err(|_| BridgeError::InvalidSettings)?;
    value
        .as_object_mut()
        .ok_or(BridgeError::InvalidSettings)?
        .remove("statusLine");
    serde_json::to_string_pretty(&value)
        .map(|text| Some(text + "\n"))
        .map_err(|_| BridgeError::InvalidSettings)
}

pub fn connect(executable: &Path) -> Result<(), BridgeError> {
    let path = settings_file().ok_or(BridgeError::Io)?;
    let current = fs::read_to_string(&path).ok();
    let updated = with_bridge(current.as_deref(), &bridge_command(executable))?;
    write_with_backup(&path, current.as_deref(), &updated)
}

pub fn disconnect() -> Result<(), BridgeError> {
    let path = settings_file().ok_or(BridgeError::Io)?;
    let Ok(current) = fs::read_to_string(&path) else {
        return Ok(());
    };
    match without_bridge(&current)? {
        Some(updated) => write_with_backup(&path, Some(&current), &updated),
        None => Ok(()),
    }
}

fn write_with_backup(path: &Path, current: Option<&str>, updated: &str) -> Result<(), BridgeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| BridgeError::Io)?;
    }
    if let Some(current) = current {
        fs::write(path.with_extension("json.quotadeck-backup"), current)
            .map_err(|_| BridgeError::Io)?;
    }
    let temporary = path.with_extension("json.quotadeck-tmp");
    fs::write(&temporary, updated).map_err(|_| BridgeError::Io)?;
    fs::rename(&temporary, path).map_err(|_| BridgeError::Io)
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
        assert_eq!(status_text(STATUS), "QuotaDeck · 5h 76% left · 7d 59% left");
        assert_eq!(status_text("{}"), "QuotaDeck");
    }

    #[test]
    fn connects_without_touching_other_settings() {
        let settings = r#"{"model":"opus","hooks":{"Stop":[]},"permissions":{"allow":["Read"]}}"#;
        let command = bridge_command(Path::new(r"C:\Program Files\QuotaDeck\quotadeck.exe"));
        assert_eq!(
            command,
            "\"C:/Program Files/QuotaDeck/quotadeck.exe\" --claude-statusline"
        );
        let updated = with_bridge(Some(settings), &command).unwrap();
        let value: Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(value["model"], "opus");
        assert_eq!(value["permissions"]["allow"][0], "Read");
        assert_eq!(value["statusLine"]["command"], command);
        let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["model", "hooks", "permissions", "statusLine"]);
        assert!(is_ours(&updated));
        // Reconnecting replaces only our own entry.
        assert!(with_bridge(Some(&updated), "\"D:/new.exe\" --claude-statusline").is_ok());
    }

    #[test]
    fn never_replaces_a_foreign_status_line() {
        let settings = r#"{"statusLine":{"type":"command","command":"~/.claude/my-line.sh"}}"#;
        assert_eq!(
            with_bridge(Some(settings), "x --claude-statusline"),
            Err(BridgeError::Occupied)
        );
        assert_eq!(without_bridge(settings), Ok(None));
    }

    #[test]
    fn handles_missing_and_invalid_settings() {
        assert!(is_ours(
            &with_bridge(None, "q --claude-statusline").unwrap()
        ));
        assert_eq!(
            with_bridge(Some("{ broken"), "q"),
            Err(BridgeError::InvalidSettings)
        );
        assert_eq!(
            with_bridge(Some("[1,2]"), "q"),
            Err(BridgeError::InvalidSettings)
        );
    }

    #[test]
    fn disconnect_removes_only_our_entry() {
        let connected = with_bridge(Some(r#"{"model":"opus"}"#), "q --claude-statusline").unwrap();
        let removed = without_bridge(&connected).unwrap().unwrap();
        let value: Value = serde_json::from_str(&removed).unwrap();
        assert_eq!(value, json!({"model": "opus"}));
    }
}

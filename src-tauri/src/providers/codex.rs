//! Codex: `account/rateLimits/read` on the official `codex app-server`, with the
//! `rate_limits` record Codex writes to its own session logs as a fallback.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use crate::model::{
    ProviderReport, QuotaGroup, QuotaWindow, Status, WindowKind, mark_passed, remaining_from_used,
};
use crate::process::{Launcher, LineSession, find_on_path, home_dir};

pub const ID: &str = "codex";
pub const NAME: &str = "Codex";

pub struct Codex;

impl super::Provider for Codex {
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

pub fn fetch(now: i64) -> ProviderReport {
    let launcher = resolve_codex();
    let live_error = match &launcher {
        Some(launcher) => match read_live(launcher) {
            Ok(mut groups) => {
                mark_passed(&mut groups, now);
                return ProviderReport {
                    source: Some("app-server".into()),
                    groups,
                    observed_at: Some(now),
                    ..ProviderReport::empty(ID, NAME, Status::Ok, now, None)
                };
            }
            Err(error) => Some(error),
        },
        None => None,
    };
    if let Some((mut groups, observed_at)) = codex_home().and_then(|home| latest_logged(&home)) {
        mark_passed(&mut groups, now);
        return ProviderReport {
            source: Some("session-log".into()),
            groups,
            observed_at,
            ..ProviderReport::empty(
                ID,
                NAME,
                Status::Stale,
                now,
                live_error.map(|error| format!("app-server: {error}")),
            )
        };
    }
    match (launcher, live_error) {
        (None, _) => ProviderReport::empty(ID, NAME, Status::NotInstalled, now, None),
        (Some(_), Some(error)) => ProviderReport::empty(
            ID,
            NAME,
            Status::Error,
            now,
            Some(format!("app-server: {error}")),
        ),
        (Some(_), None) => ProviderReport::empty(ID, NAME, Status::NoData, now, None),
    }
}

fn codex_home() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join(".codex")))
}

/// Prefers the native binary behind the npm shim, so the server runs without a Node or cmd wrapper.
fn resolve_codex() -> Option<Launcher> {
    match find_on_path("codex")? {
        Launcher::Shim(shim) => Some(
            npm_native(&shim)
                .map(Launcher::Native)
                .unwrap_or(Launcher::Shim(shim)),
        ),
        native => Some(native),
    }
}

fn npm_native(shim: &Path) -> Option<PathBuf> {
    let packages = shim
        .parent()?
        .join("node_modules")
        .join("@openai")
        .join("codex")
        .join("node_modules")
        .join("@openai");
    for platform in ["codex-win32-x64", "codex-win32-arm64"] {
        let vendor = packages.join(platform).join("vendor");
        let Ok(entries) = fs::read_dir(&vendor) else {
            continue;
        };
        for entry in entries.flatten() {
            let candidate = entry.path().join("bin").join("codex.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn read_live(launcher: &Launcher) -> Result<Vec<QuotaGroup>, String> {
    let mut session =
        LineSession::start(launcher.command(&["app-server"]), Duration::from_secs(20))?;
    let initialize = json!({"id": 1, "method": "initialize", "params": {
        "clientInfo": {"name": "refillbar", "title": "RefillBar", "version": env!("CARGO_PKG_VERSION")},
        "capabilities": null}});
    session.send(&initialize.to_string())?;
    wait_for_response(&mut session, 1)?;
    session.send(&json!({"method": "initialized"}).to_string())?;
    session.send(&json!({"id": 2, "method": "account/rateLimits/read", "params": {"excludeResetCreditDetails": true}}).to_string())?;
    let response = wait_for_response(&mut session, 2)?;
    parse_live(&response)
}

fn wait_for_response(session: &mut LineSession, id: i64) -> Result<Value, String> {
    loop {
        let line = session.next_line()?;
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if value.get("id").and_then(Value::as_i64) != Some(id) {
            continue; // notifications such as configWarning
        }
        if value.get("error").is_some() {
            // The error text can mention account state; report only that the request failed.
            return Err("request was refused (is Codex signed in?)".into());
        }
        return value
            .get("result")
            .cloned()
            .ok_or_else(|| "empty response".to_string());
    }
}

pub fn parse_live(result: &Value) -> Result<Vec<QuotaGroup>, String> {
    let snapshots: Vec<&Value> = match result.get("rateLimitsByLimitId").and_then(Value::as_object)
    {
        Some(by_id) if !by_id.is_empty() => by_id.values().collect(),
        _ => result.get("rateLimits").into_iter().collect(),
    };
    let groups: Vec<QuotaGroup> = snapshots
        .into_iter()
        .filter_map(|snapshot| {
            let windows: Vec<QuotaWindow> = ["primary", "secondary"]
                .iter()
                .filter_map(|key| live_window(snapshot.get(*key)?))
                .collect();
            (!windows.is_empty()).then(|| QuotaGroup {
                label: group_label(snapshot, "limitName", "limitId"),
                windows,
            })
        })
        .collect();
    if groups.is_empty() {
        Err("Codex did not report any limit".into())
    } else {
        Ok(groups)
    }
}

fn live_window(value: &Value) -> Option<QuotaWindow> {
    let minutes = value
        .get("windowDurationMins")
        .and_then(Value::as_u64)
        .map(|minutes| minutes as u32);
    Some(QuotaWindow {
        kind: WindowKind::from_minutes(minutes),
        window_minutes: minutes,
        remaining_percent: remaining_from_used(value.get("usedPercent")?.as_f64()?),
        resets_at: value.get("resetsAt").and_then(Value::as_i64),
        reset_passed: false,
    })
}

fn group_label(snapshot: &Value, name_key: &str, id_key: &str) -> String {
    let name = snapshot.get(name_key).and_then(Value::as_str);
    match name.or_else(|| snapshot.get(id_key).and_then(Value::as_str)) {
        None | Some("codex") => "Codex".into(),
        Some(other) => other.into(),
    }
}

/// Bytes read from the end of each session log; rate-limit events are small and frequent.
const LOG_TAIL_BYTES: u64 = 256 * 1024;
/// Lines longer than this are conversation content, never a rate-limit event, and are skipped unparsed.
const MAX_EVENT_LINE: usize = 16 * 1024;

/// The newest `rate_limits` record in Codex's own session logs: real data, possibly old.
/// Only the tail of the most recently written logs is read, and only rate-limit events are parsed.
pub fn latest_logged(home: &Path) -> Option<(Vec<QuotaGroup>, Option<i64>)> {
    // A long session started earlier can hold a newer event than a later, finished one,
    // so candidates are ordered by write time and compared by the event's own timestamp.
    let mut files: Vec<(std::time::SystemTime, PathBuf)> =
        newest_session_files(&home.join("sessions"))
            .take(60)
            .filter_map(|file| Some((fs::metadata(&file).ok()?.modified().ok()?, file)))
            .collect();
    files.sort_by_key(|(written, _)| std::cmp::Reverse(*written));
    files
        .iter()
        .take(10)
        .filter_map(|(_, file)| read_tail(file, LOG_TAIL_BYTES))
        .filter_map(|text| {
            text.lines()
                .rev()
                .filter(|line| line.len() <= MAX_EVENT_LINE)
                .find_map(parse_logged_line)
        })
        .max_by_key(|(_, observed)| observed.unwrap_or(i64::MIN))
}

fn read_tail(path: &Path, bytes: u64) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = length.saturating_sub(bytes);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut buffer = Vec::new();
    file.take(bytes).read_to_end(&mut buffer).ok()?;
    let text = String::from_utf8_lossy(&buffer);
    // Drop the partial first line when the read started mid-file.
    Some(match (start > 0, text.find('\n')) {
        (true, Some(newline)) => text[newline + 1..].to_string(),
        (true, None) => String::new(),
        _ => text.into_owned(),
    })
}

pub fn parse_logged_line(line: &str) -> Option<(Vec<QuotaGroup>, Option<i64>)> {
    if !line.contains("\"rate_limits\"") {
        return None;
    }
    let value: Value = serde_json::from_str(line).ok()?;
    let limits = value.pointer("/payload/rate_limits")?;
    let windows: Vec<QuotaWindow> = ["primary", "secondary"]
        .iter()
        .filter_map(|key| {
            let window = limits.get(*key)?;
            let minutes = window
                .get("window_minutes")
                .and_then(Value::as_u64)
                .map(|minutes| minutes as u32);
            Some(QuotaWindow {
                kind: WindowKind::from_minutes(minutes),
                window_minutes: minutes,
                remaining_percent: remaining_from_used(window.get("used_percent")?.as_f64()?),
                resets_at: window.get("resets_at").and_then(Value::as_i64),
                reset_passed: false,
            })
        })
        .collect();
    if windows.is_empty() {
        return None;
    }
    let observed = value
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(crate::time::parse_rfc3339);
    Some((
        vec![QuotaGroup {
            label: group_label(limits, "limit_name", "limit_id"),
            windows,
        }],
        observed,
    ))
}

/// Session files newest first. Codex stores them as sessions/YYYY/MM/DD/rollout-<timestamp>-<id>.jsonl.
fn newest_session_files(root: &Path) -> impl Iterator<Item = PathBuf> {
    fn sorted_desc(dir: &Path, want_dirs: bool) -> Vec<PathBuf> {
        let mut entries: Vec<PathBuf> = fs::read_dir(dir)
            .map(|read| {
                read.flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir() == want_dirs)
                    .collect()
            })
            .unwrap_or_default();
        entries.sort();
        entries.reverse();
        entries
    }
    sorted_desc(root, true).into_iter().flat_map(|year| {
        sorted_desc(&year, true).into_iter().flat_map(|month| {
            sorted_desc(&month, true).into_iter().flat_map(|day| {
                sorted_desc(&day, false).into_iter().filter(|file| {
                    file.extension()
                        .is_some_and(|extension| extension == "jsonl")
                })
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_live_response() {
        let result = json!({"rateLimits": {"limitId": "codex", "limitName": null,
            "primary": {"usedPercent": 15, "windowDurationMins": 300, "resetsAt": 1_796_753_273},
            "secondary": {"usedPercent": 29, "windowDurationMins": 10080, "resetsAt": 1_797_185_769}},
            "rateLimitsByLimitId": {"codex": {"limitId": "codex", "limitName": null,
            "primary": {"usedPercent": 15, "windowDurationMins": 300, "resetsAt": 1_796_753_273},
            "secondary": {"usedPercent": 29, "windowDurationMins": 10080, "resetsAt": 1_797_185_769}}}});
        let groups = parse_live(&result).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].label, "Codex");
        assert_eq!(groups[0].windows[0].kind, WindowKind::FiveHour);
        assert_eq!(groups[0].windows[0].remaining_percent, 85.0);
        assert_eq!(groups[0].windows[1].kind, WindowKind::Weekly);
        assert_eq!(groups[0].windows[1].remaining_percent, 71.0);
        assert_eq!(groups[0].windows[1].resets_at, Some(1_797_185_769));
    }

    #[test]
    fn live_response_without_windows_is_an_error() {
        assert!(
            parse_live(
                &json!({"rateLimits": {"limitId": "codex", "primary": null, "secondary": null}})
            )
            .is_err()
        );
        assert!(parse_live(&json!({})).is_err());
    }

    #[test]
    fn reads_a_session_log_line() {
        let line = r#"{"timestamp":"2026-12-08T15:56:24.268Z","type":"event_msg","payload":{"type":"token_count","info":null,"rate_limits":{"limit_id":"codex","limit_name":null,"primary":{"used_percent":15.0,"window_minutes":300,"resets_at":1796753273},"secondary":{"used_percent":29.0,"window_minutes":10080,"resets_at":1797185769},"credits":{"has_credits":false}}}}"#;
        let (groups, observed) = parse_logged_line(line).unwrap();
        assert_eq!(observed, Some(1_796_745_384));
        assert_eq!(groups[0].windows[0].remaining_percent, 85.0);
        assert!(
            parse_logged_line(r#"{"type":"event_msg","payload":{"type":"agent_message"}}"#)
                .is_none()
        );
    }

    #[test]
    fn finds_the_newest_logged_record() {
        let root = std::env::temp_dir().join(format!("refillbar-codex-{}", std::process::id()));
        let day = |path: &str| root.join("sessions").join(path);
        fs::create_dir_all(day("2026/12/07")).unwrap();
        fs::create_dir_all(day("2026/12/08")).unwrap();
        let record = |used: f64, time: &str| {
            format!(
                r#"{{"timestamp":"2026-12-08T{time}Z","payload":{{"rate_limits":{{"primary":{{"used_percent":{used},"window_minutes":300,"resets_at":1}}}}}}}}"#
            )
        };
        fs::write(day("2026/12/07/rollout-a.jsonl"), record(90.0, "08:00:00")).unwrap();
        // Started first (older name) but still running: its last event is the newest.
        fs::write(
            day("2026/12/08/rollout-09.jsonl"),
            format!(
                "{}\n{}\n",
                record(70.0, "09:30:00"),
                record(40.0, "13:00:00")
            ),
        )
        .unwrap();
        fs::write(
            day("2026/12/08/rollout-11.jsonl"),
            format!("{}\n{{\"payload\":{{}}}}\n", record(20.0, "11:05:00")),
        )
        .unwrap();
        fs::write(day("2026/12/08/rollout-12.jsonl"), "{\"payload\":{}}\n").unwrap();
        let (groups, observed) = latest_logged(&root).unwrap();
        assert_eq!(groups[0].windows[0].remaining_percent, 60.0);
        assert_eq!(observed, crate::time::parse_rfc3339("2026-12-08T13:00:00Z"));
        // A partial first line from a mid-file read is dropped, not parsed.
        let big = day("2026/12/08/rollout-13.jsonl");
        fs::write(
            &big,
            format!("{}\n{}\n", "x".repeat(300_000), record(10.0, "07:00:00")),
        )
        .unwrap();
        assert!(
            read_tail(&big, LOG_TAIL_BYTES)
                .unwrap()
                .starts_with("{\"timestamp\"")
        );
        fs::remove_dir_all(&root).unwrap();
    }
}

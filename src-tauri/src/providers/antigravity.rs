//! Antigravity: the official `agy usage --json` command.

use std::time::Duration;

use serde_json::Value;

use crate::model::{ProviderReport, QuotaGroup, QuotaWindow, Status, WindowKind, mark_passed};
use crate::process::{find_on_path, run_with_timeout};

pub const ID: &str = "antigravity";
pub const NAME: &str = "Antigravity";

pub struct Antigravity;

impl super::Provider for Antigravity {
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
    let Some(launcher) = find_on_path("agy") else {
        return ProviderReport::empty(ID, NAME, Status::NotInstalled, now, None);
    };
    let output = match run_with_timeout(
        launcher.command(&["usage", "--json"]),
        Duration::from_secs(30),
    ) {
        Ok(output) => output,
        Err(error) => {
            return ProviderReport::empty(
                ID,
                NAME,
                Status::Error,
                now,
                Some(format!("agy usage: {error}")),
            );
        }
    };
    match parse(&output) {
        Ok(mut groups) => {
            mark_passed(&mut groups, now);
            ProviderReport {
                status: Status::Ok,
                source: Some("agy-usage".into()),
                groups,
                observed_at: Some(now),
                ..ProviderReport::empty(ID, NAME, Status::Ok, now, None)
            }
        }
        Err(error) => ProviderReport::empty(ID, NAME, Status::Error, now, Some(error)),
    }
}

pub fn parse(output: &str) -> Result<Vec<QuotaGroup>, String> {
    // The JSON document is the last non-empty line; earlier lines may be notices.
    let line = output
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'))
        .ok_or("agy usage returned no JSON")?;
    let value: Value = serde_json::from_str(line).map_err(|_| "agy usage returned invalid JSON")?;
    if value
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status != "SUCCESS")
    {
        return Err("agy usage reported a failure".into());
    }
    let groups = value
        .pointer("/command/data/groups")
        .and_then(Value::as_array)
        .ok_or("agy usage did not include quota groups")?;
    let parsed: Vec<QuotaGroup> = groups
        .iter()
        .filter_map(|group| {
            let label = group.get("name")?.as_str()?.to_string();
            let windows = group
                .get("buckets")?
                .as_array()?
                .iter()
                .filter_map(bucket)
                .collect::<Vec<_>>();
            (!windows.is_empty()).then_some(QuotaGroup { label, windows })
        })
        .collect();
    if parsed.is_empty() {
        return Err("agy usage did not include any quota window".into());
    }
    Ok(parsed)
}

fn bucket(value: &Value) -> Option<QuotaWindow> {
    let fraction = value.get("remaining_fraction")?.as_f64()?;
    let (kind, minutes) = match value.get("window").and_then(Value::as_str) {
        Some("5h") => (WindowKind::FiveHour, Some(300)),
        Some("weekly") => (WindowKind::Weekly, Some(10080)),
        _ => (WindowKind::Other, None),
    };
    // agy reports the epoch for a window that has not started; that is "no active window", not a date.
    let resets_at = value
        .get("reset_time")
        .and_then(Value::as_str)
        .and_then(crate::time::parse_rfc3339)
        .filter(|at| *at > 0);
    Some(QuotaWindow {
        kind,
        window_minutes: minutes,
        remaining_percent: (fraction * 100.0).clamp(0.0, 100.0),
        resets_at,
        reset_passed: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"status":"SUCCESS","response":"text","command":{"name":"usage","data":{"groups":[
        {"name":"Gemini Models","buckets":[
            {"id":"gemini-weekly","window":"weekly","remaining_fraction":0.9748799800872803,"reset_time":"2026-12-14T22:28:42Z"},
            {"id":"gemini-5h","window":"5h","remaining_fraction":0.984,"reset_time":"2026-12-08T18:07:42Z"}]},
        {"name":"Claude and GPT models","buckets":[
            {"id":"3p-weekly","window":"weekly","remaining_fraction":0.5,"reset_time":"2026-12-13T13:55:39Z"},
            {"id":"3p-5h","window":"5h","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"}]}]}}}"#;

    #[test]
    fn reads_both_groups_and_windows() {
        let groups = parse(&SAMPLE.replace('\n', "")).unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].label, "Gemini Models");
        let weekly = &groups[0].windows[0];
        assert_eq!(weekly.kind, WindowKind::Weekly);
        assert!((weekly.remaining_percent - 97.488).abs() < 0.01);
        assert_eq!(weekly.resets_at, Some(1_797_287_322));
        assert_eq!(groups[0].windows[1].kind, WindowKind::FiveHour);
    }

    #[test]
    fn epoch_reset_means_no_active_window() {
        let groups = parse(&SAMPLE.replace('\n', "")).unwrap();
        let idle = &groups[1].windows[1];
        assert_eq!(idle.remaining_percent, 100.0);
        assert_eq!(idle.resets_at, None);
    }

    #[test]
    fn ignores_leading_notices_and_rejects_failures() {
        let noisy = format!("update available\n{}", SAMPLE.replace('\n', ""));
        assert_eq!(parse(&noisy).unwrap().len(), 2);
        assert!(parse(r#"{"status":"ERROR"}"#).is_err());
        assert!(parse("not json").is_err());
        assert!(parse(r#"{"status":"SUCCESS","command":{"data":{"groups":[]}}}"#).is_err());
    }
}

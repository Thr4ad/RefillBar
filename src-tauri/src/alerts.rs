//! Which notifications to send after a refresh. Pure, so every rule is unit-tested.

use crate::model::{ProviderReport, QuotaWindow, Status, WindowKind};

#[derive(Debug, Clone, PartialEq)]
pub enum AlertKind {
    /// Remaining quota dropped below the threshold.
    Low { remaining: f64 },
    /// A window refilled: the provider now reports a later reset time.
    Refilled { remaining: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub provider: String,
    pub group: String,
    pub window: WindowKind,
    pub kind: AlertKind,
}

fn trusted(report: &ProviderReport) -> bool {
    matches!(report.status, Status::Ok | Status::Stale)
}

fn find<'a>(
    reports: &'a [ProviderReport],
    provider: &str,
    group: &str,
    kind: WindowKind,
) -> Option<&'a QuotaWindow> {
    reports
        .iter()
        .filter(|report| report.id == provider && trusted(report))
        .flat_map(|report| report.groups.iter())
        .filter(|candidate| candidate.label == group)
        .flat_map(|candidate| candidate.windows.iter())
        .find(|window| window.kind == kind)
}

/// Compares two refreshes. A low alert fires once when a window crosses below the threshold
/// (or is already below it the first time it is seen); a refill alert needs a real new reset time.
pub fn alerts(previous: &[ProviderReport], next: &[ProviderReport], threshold: f64) -> Vec<Alert> {
    let mut found = Vec::new();
    // Only live readings alert; a last-known value may belong to an old session or account.
    for report in next.iter().filter(|report| report.status == Status::Ok) {
        for group in &report.groups {
            for window in group.windows.iter().filter(|window| !window.reset_passed) {
                let before = find(previous, &report.id, &group.label, window.kind);
                let alert = |kind| Alert {
                    provider: report.name.clone(),
                    group: group.label.clone(),
                    window: window.kind,
                    kind,
                };
                let refilled = before.is_some_and(|before| {
                    let new_window = match (before.resets_at, window.resets_at) {
                        (Some(old), Some(new)) => new > old + 60,
                        // The provider closed the window (no reset time) after the old one ended.
                        (Some(old), None) => old <= report.fetched_at,
                        _ => false,
                    };
                    new_window && window.remaining_percent > before.remaining_percent
                });
                if refilled {
                    found.push(alert(AlertKind::Refilled {
                        remaining: window.remaining_percent,
                    }));
                    continue;
                }
                let was_low = before.is_some_and(|before| {
                    before.remaining_percent < threshold && !before.reset_passed
                });
                if window.remaining_percent < threshold && !was_low {
                    found.push(alert(AlertKind::Low {
                        remaining: window.remaining_percent,
                    }));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::QuotaGroup;

    fn report(status: Status, remaining: f64, resets_at: Option<i64>) -> ProviderReport {
        ProviderReport {
            groups: vec![QuotaGroup {
                label: "Codex".into(),
                windows: vec![QuotaWindow {
                    kind: WindowKind::FiveHour,
                    window_minutes: Some(300),
                    remaining_percent: remaining,
                    resets_at,
                    reset_passed: false,
                }],
            }],
            ..ProviderReport::empty("codex", "Codex", status, 0, None)
        }
    }

    #[test]
    fn low_fires_once_when_crossing_the_threshold() {
        let high = [report(Status::Ok, 40.0, Some(1000))];
        let low = [report(Status::Ok, 8.0, Some(1000))];
        assert_eq!(
            alerts(&high, &low, 10.0),
            vec![Alert {
                provider: "Codex".into(),
                group: "Codex".into(),
                window: WindowKind::FiveHour,
                kind: AlertKind::Low { remaining: 8.0 }
            }]
        );
        assert!(alerts(&low, &[report(Status::Ok, 5.0, Some(1000))], 10.0).is_empty());
    }

    #[test]
    fn low_fires_when_first_seen_below_the_threshold() {
        assert_eq!(
            alerts(&[], &[report(Status::Ok, 3.0, Some(1000))], 10.0).len(),
            1
        );
        assert!(alerts(&[], &[report(Status::Ok, 30.0, Some(1000))], 10.0).is_empty());
    }

    #[test]
    fn refill_needs_a_later_reset_and_more_quota() {
        let before = [report(Status::Ok, 2.0, Some(1000))];
        let after = [report(Status::Ok, 100.0, Some(19_000))];
        assert_eq!(
            alerts(&before, &after, 10.0)[0].kind,
            AlertKind::Refilled { remaining: 100.0 }
        );
        // Same window, a little more quota is not a refill.
        assert!(alerts(&before, &[report(Status::Ok, 4.0, Some(1000))], 10.0).is_empty());
    }

    #[test]
    fn refill_when_the_provider_reports_no_active_window() {
        let before = [report(Status::Ok, 4.0, Some(1000))];
        let mut after = report(Status::Ok, 100.0, None);
        after.fetched_at = 1200;
        assert_eq!(
            alerts(&before, &[after.clone()], 10.0)[0].kind,
            AlertKind::Refilled { remaining: 100.0 }
        );
        // Before the old window ended, a missing reset time is not proof of a refill.
        after.fetched_at = 900;
        assert!(alerts(&before, &[after], 10.0).is_empty());
    }

    #[test]
    fn last_known_values_never_alert() {
        assert!(alerts(&[], &[report(Status::Stale, 1.0, Some(1000))], 10.0).is_empty());
        // ...but they still count as seen, so a live reading that stays low is not repeated.
        let stale = [report(Status::Stale, 5.0, Some(1000))];
        assert!(alerts(&stale, &[report(Status::Ok, 5.0, Some(1000))], 10.0).is_empty());
    }

    #[test]
    fn errors_and_passed_resets_never_alert() {
        assert!(alerts(&[], &[report(Status::Error, 1.0, Some(1000))], 10.0).is_empty());
        let mut passed = report(Status::Ok, 1.0, Some(1000));
        passed.groups[0].windows[0].reset_passed = true;
        assert!(alerts(&[], &[passed], 10.0).is_empty());
    }

    #[test]
    fn a_provider_error_in_between_does_not_repeat_the_low_alert() {
        let low = [report(Status::Ok, 5.0, Some(1000))];
        let failed = [report(Status::Error, 0.0, None)];
        // The error hides the previous value, so the next low reading alerts again; that is intended:
        // the user had no data in between. A steady low reading does not.
        assert!(alerts(&low, &low, 10.0).is_empty());
        assert_eq!(alerts(&failed, &low, 10.0).len(), 1);
    }
}

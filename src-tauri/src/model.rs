use serde::{Deserialize, Serialize};

/// How fresh and trustworthy a provider's numbers are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Read live from an official source.
    Ok,
    /// Real provider data, but from a passive record that may be old.
    Stale,
    /// The tool is not installed or cannot be found.
    NotInstalled,
    /// Installed, but RefillBar is not connected yet (Claude status line bridge).
    NotConnected,
    /// Connected, but the provider has not reported any quota yet.
    NoData,
    /// The source failed; no numbers are shown.
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowKind {
    FiveHour,
    Weekly,
    Other,
}

impl WindowKind {
    pub fn from_minutes(minutes: Option<u32>) -> Self {
        match minutes {
            Some(300) => Self::FiveHour,
            Some(10080) => Self::Weekly,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindow {
    pub kind: WindowKind,
    pub window_minutes: Option<u32>,
    /// Remaining share of the window as reported by the provider, 0 to 100.
    pub remaining_percent: f64,
    /// Unix seconds when the window refills. None: no active window or not reported.
    pub resets_at: Option<i64>,
    /// The reset time has passed since this was reported; the real value is unknown until the provider reports again.
    pub reset_passed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaGroup {
    pub label: String,
    pub windows: Vec<QuotaWindow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderReport {
    pub id: String,
    pub name: String,
    pub status: Status,
    /// Which source produced the numbers, e.g. `app-server`, `session-log`, `agy-usage`, `status-line`.
    pub source: Option<String>,
    pub groups: Vec<QuotaGroup>,
    /// When the provider produced the data (Unix seconds), if known.
    pub observed_at: Option<i64>,
    pub fetched_at: i64,
    /// Short technical detail for the user. Never contains tokens, account data or raw tool output.
    pub detail: Option<String>,
}

impl ProviderReport {
    pub fn empty(id: &str, name: &str, status: Status, now: i64, detail: Option<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status,
            source: None,
            groups: Vec::new(),
            observed_at: None,
            fetched_at: now,
            detail,
        }
    }
}

pub fn remaining_from_used(used: f64) -> f64 {
    (100.0 - used).clamp(0.0, 100.0)
}

/// Marks windows whose reset time has passed, so the UI never shows an old percentage as current.
pub fn mark_passed(groups: &mut [QuotaGroup], now: i64) {
    for window in groups.iter_mut().flat_map(|group| group.windows.iter_mut()) {
        window.reset_passed = window.resets_at.is_some_and(|at| at <= now);
    }
}

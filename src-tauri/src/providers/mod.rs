pub mod antigravity;
pub mod claude;
pub mod codex;

use crate::model::{ProviderReport, Status};

/// One AI coding tool whose plan limits RefillBar can read.
///
/// An implementation must use only an official or documented local interface of the tool,
/// never read tokens, cookies or credential files, and report what it cannot read through
/// [`Status`] instead of guessing.
pub trait Provider: Send + Sync {
    /// Stable identifier used by the frontend and in settings, for example `codex`.
    fn id(&self) -> &'static str;
    /// Name shown to the user.
    fn name(&self) -> &'static str;
    /// Reads the current limits. Runs on its own thread and may block.
    fn fetch(&self, now: i64) -> ProviderReport;
}

/// Every provider, in the order the cards are shown.
pub fn all() -> Vec<&'static dyn Provider> {
    vec![&codex::Codex, &claude::Claude, &antigravity::Antigravity]
}

/// Fetches every provider in parallel; a slow or failing one never blocks the others.
pub fn fetch_all(now: i64) -> Vec<ProviderReport> {
    fetch_with(&all(), now)
}

/// Fetches the given providers in parallel and returns their reports in the same order.
/// A provider that panics gets an error report; the others are not affected.
pub fn fetch_with(providers: &[&'static dyn Provider], now: i64) -> Vec<ProviderReport> {
    let handles: Vec<_> = providers
        .iter()
        .map(|&provider| (provider, std::thread::spawn(move || provider.fetch(now))))
        .collect();
    handles
        .into_iter()
        .map(|(provider, handle)| {
            handle.join().unwrap_or_else(|_| {
                ProviderReport::empty(
                    provider.id(),
                    provider.name(),
                    Status::Error,
                    now,
                    Some("internal error".into()),
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(&'static str);

    impl Provider for Fake {
        fn id(&self) -> &'static str {
            self.0
        }

        fn name(&self) -> &'static str {
            self.0
        }

        fn fetch(&self, now: i64) -> ProviderReport {
            if self.0 == "broken" {
                panic!("provider failed");
            }
            ProviderReport::empty(self.0, self.0, Status::NoData, now, None)
        }
    }

    static FIRST: Fake = Fake("first");
    static BROKEN: Fake = Fake("broken");
    static LAST: Fake = Fake("last");

    #[test]
    fn keeps_the_order_of_the_providers() {
        let reports = fetch_with(&[&LAST, &FIRST], 7);
        let ids: Vec<_> = reports.iter().map(|report| report.id.as_str()).collect();
        assert_eq!(ids, ["last", "first"]);
        assert!(reports.iter().all(|report| report.fetched_at == 7));
    }

    #[test]
    fn a_panicking_provider_only_breaks_its_own_report() {
        let reports = fetch_with(&[&FIRST, &BROKEN, &LAST], 7);
        assert_eq!(reports[0].status, Status::NoData);
        assert_eq!(reports[1].id, "broken");
        assert_eq!(reports[1].status, Status::Error);
        assert_eq!(reports[1].detail.as_deref(), Some("internal error"));
        assert_eq!(reports[2].status, Status::NoData);
    }

    #[test]
    fn lists_every_provider_in_card_order() {
        let ids: Vec<_> = all().iter().map(|provider| provider.id()).collect();
        assert_eq!(ids, ["codex", "claude", "antigravity"]);
    }
}

#[cfg(test)]
mod live {
    /// Reads the real tools on this machine. Run with `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn reads_every_provider_on_this_machine() {
        for report in super::fetch_all(crate::time::now_unix()) {
            println!(
                "{} {:?} source={:?} detail={:?}",
                report.name, report.status, report.source, report.detail
            );
            for group in &report.groups {
                for window in &group.windows {
                    println!(
                        "  {} {:?} {:.1}% left, resets {:?}, passed {}",
                        group.label,
                        window.kind,
                        window.remaining_percent,
                        window.resets_at,
                        window.reset_passed
                    );
                }
            }
        }
    }
}

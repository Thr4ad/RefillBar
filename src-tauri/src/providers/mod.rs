pub mod antigravity;
pub mod claude;
pub mod codex;

use crate::model::ProviderReport;

type Fetcher = (fn(i64) -> ProviderReport, &'static str, &'static str);

/// Fetches every provider in parallel; a slow or failing one never blocks the others.
pub fn fetch_all(now: i64) -> Vec<ProviderReport> {
    let fetchers: [Fetcher; 3] = [
        (codex::fetch, codex::ID, codex::NAME),
        (claude::fetch, claude::ID, claude::NAME),
        (antigravity::fetch, antigravity::ID, antigravity::NAME),
    ];
    let handles: Vec<_> = fetchers
        .iter()
        .map(|&(fetch, id, name)| (std::thread::spawn(move || fetch(now)), id, name))
        .collect();
    handles
        .into_iter()
        .map(|(handle, id, name)| {
            handle.join().unwrap_or_else(|_| {
                ProviderReport::empty(
                    id,
                    name,
                    crate::model::Status::Error,
                    now,
                    Some("internal error".into()),
                )
            })
        })
        .collect()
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

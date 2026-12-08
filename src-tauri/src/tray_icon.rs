//! The tray icon doubles as a meter: the top bar is the tightest 5-hour window, the bottom bar the
//! tightest weekly window across all providers. Readable even when Windows hides the icon's tooltip.

use crate::model::{ProviderReport, Status, WindowKind};

pub const SIZE: u32 = 32;

const TRACK: [u8; 4] = [70, 70, 70, 255];
const GOOD: [u8; 4] = [34, 197, 94, 255];
const WARN: [u8; 4] = [251, 191, 36, 255];
const LOW: [u8; 4] = [239, 68, 68, 255];
const NONE: [u8; 4] = [115, 115, 115, 255];

/// Lowest live remaining share for one window kind; last-known and passed windows are ignored.
pub fn lowest(reports: &[ProviderReport], kind: WindowKind) -> Option<f64> {
    reports
        .iter()
        .filter(|report| matches!(report.status, Status::Ok | Status::Stale))
        .flat_map(|report| report.groups.iter())
        .flat_map(|group| group.windows.iter())
        .filter(|window| window.kind == kind && !window.reset_passed)
        .map(|window| window.remaining_percent.clamp(0.0, 100.0))
        .reduce(f64::min)
}

/// Same grading as the interface (format.ts `level`).
fn colour(remaining: f64, threshold: f64) -> [u8; 4] {
    if remaining < threshold {
        LOW
    } else if remaining < (threshold * 3.0).max(30.0) {
        WARN
    } else {
        GOOD
    }
}

/// RGBA pixels of a SIZE×SIZE icon with two horizontal bars on a transparent background.
pub fn meter(five_hour: Option<f64>, weekly: Option<f64>, threshold: f64) -> Vec<u8> {
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    let mut bar = |top: u32, value: Option<f64>| {
        let (left, right, height) = (2u32, SIZE - 2, 12u32);
        let width = right - left;
        // Anything above zero stays visible as a sliver.
        let filled = match value {
            Some(value) if value > 0.0 => {
                (((value / 100.0) * f64::from(width)).round() as u32).max(2)
            }
            _ => 0,
        };
        let fill = value.map_or(NONE, |value| colour(value, threshold));
        for y in top..top + height {
            for x in left..right {
                // Square corners read better than rounded ones at 16 px.
                let colour = if value.is_none() {
                    NONE
                } else if x - left < filled {
                    fill
                } else {
                    TRACK
                };
                let index = ((y * SIZE + x) * 4) as usize;
                pixels[index..index + 4].copy_from_slice(&colour);
            }
        }
    };
    bar(3, five_hour);
    bar(17, weekly);
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{QuotaGroup, QuotaWindow};

    fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
        let index = ((y * SIZE + x) * 4) as usize;
        pixels[index..index + 4].try_into().unwrap()
    }

    #[test]
    fn bars_fill_in_proportion_and_take_the_level_colour() {
        let icon = meter(Some(50.0), Some(5.0), 10.0);
        assert_eq!(icon.len(), (SIZE * SIZE * 4) as usize);
        assert_eq!(pixel(&icon, 3, 5), GOOD);
        assert_eq!(pixel(&icon, 28, 5), TRACK);
        assert_eq!(pixel(&icon, 2, 20), LOW);
        assert_eq!(pixel(&icon, 20, 20), TRACK);
        assert_eq!(
            pixel(&icon, 0, 0),
            [0, 0, 0, 0],
            "background stays transparent"
        );
        assert_eq!(pixel(&meter(None, None, 10.0), 10, 5), NONE);
    }

    #[test]
    fn picks_the_tightest_live_window() {
        let window = |kind, remaining, passed| QuotaWindow {
            kind,
            window_minutes: None,
            remaining_percent: remaining,
            resets_at: None,
            reset_passed: passed,
        };
        let report = |status, windows| ProviderReport {
            groups: vec![QuotaGroup {
                label: "x".into(),
                windows,
            }],
            ..ProviderReport::empty("x", "X", status, 0, None)
        };
        let reports = [
            report(
                Status::Ok,
                vec![
                    window(WindowKind::FiveHour, 80.0, false),
                    window(WindowKind::Weekly, 40.0, false),
                ],
            ),
            report(
                Status::Ok,
                vec![
                    window(WindowKind::FiveHour, 30.0, false),
                    window(WindowKind::FiveHour, 1.0, true),
                ],
            ),
            report(Status::Error, vec![window(WindowKind::Weekly, 2.0, false)]),
        ];
        assert_eq!(lowest(&reports, WindowKind::FiveHour), Some(30.0));
        assert_eq!(lowest(&reports, WindowKind::Weekly), Some(40.0));
        assert_eq!(lowest(&[], WindowKind::Weekly), None);
    }
}

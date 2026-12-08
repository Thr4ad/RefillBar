use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Minutes between automatic refreshes; 0 turns automatic refresh off.
    pub refresh_minutes: u32,
    /// `auto`, `en` or `tr`.
    pub language: String,
    pub notifications: bool,
    /// Notify when the remaining share drops below this percentage.
    pub low_threshold: f64,
    /// Keep the widget above other windows.
    pub always_on_top: bool,
    /// Background opacity of the widget in percent; text and bars stay fully opaque.
    pub opacity: u32,
    /// Show the widget fully opaque while the pointer is over it.
    pub solid_on_hover: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            refresh_minutes: 5,
            language: "auto".into(),
            notifications: true,
            low_threshold: 10.0,
            always_on_top: true,
            opacity: 100,
            solid_on_hover: true,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        if self.refresh_minutes != 0 {
            self.refresh_minutes = self.refresh_minutes.clamp(1, 240);
        }
        if !["auto", "en", "tr"].contains(&self.language.as_str()) {
            self.language = "auto".into();
        }
        if !self.low_threshold.is_finite() {
            self.low_threshold = 10.0;
        }
        self.low_threshold = self.low_threshold.clamp(1.0, 50.0);
        // Below 30% the widget is hard to find on a busy screen.
        self.opacity = self.opacity.clamp(30, 100);
        self
    }

    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, text)?;
        fs::rename(temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_out_of_range_values() {
        let settings = Settings {
            refresh_minutes: 100_000,
            language: "de".into(),
            notifications: true,
            low_threshold: f64::NAN,
            always_on_top: true,
            opacity: 5,
            solid_on_hover: true,
        }
        .sanitized();
        assert_eq!(
            settings,
            Settings {
                refresh_minutes: 240,
                language: "auto".into(),
                notifications: true,
                low_threshold: 10.0,
                always_on_top: true,
                opacity: 30,
                solid_on_hover: true,
            }
        );
        assert_eq!(
            Settings {
                refresh_minutes: 0,
                ..Settings::default()
            }
            .sanitized()
            .refresh_minutes,
            0
        );
    }

    #[test]
    fn missing_fields_take_defaults_and_round_trip() {
        let partial: Settings = serde_json::from_str(r#"{"language":"tr"}"#).unwrap();
        assert_eq!(
            partial,
            Settings {
                language: "tr".into(),
                ..Settings::default()
            }
        );
        let path =
            std::env::temp_dir().join(format!("quotadeck-settings-{}.json", std::process::id()));
        partial.save(&path).unwrap();
        assert_eq!(Settings::load(&path), partial);
        fs::remove_file(path).unwrap();
        assert_eq!(
            Settings::load(Path::new("Z:/missing/settings.json")),
            Settings::default()
        );
    }
}

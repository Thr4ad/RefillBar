//! Per-user folders on each platform. Matches what Tauri uses for the app config folder, so the
//! status line bridge (which runs without Tauri) and the app agree on where things are.

use std::path::PathBuf;

use crate::process::home_dir;

/// Roaming settings: `%APPDATA%` on Windows, `~/Library/Application Support` on macOS,
/// `$XDG_CONFIG_HOME` or `~/.config` on Linux.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home_dir().map(|home| home.join("Library").join("Application Support"))
    } else {
        xdg("XDG_CONFIG_HOME").or_else(|| home_dir().map(|home| home.join(".config")))
    }
}

/// Local data: `%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS,
/// `$XDG_DATA_HOME` or `~/.local/share` on Linux.
pub fn data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home_dir().map(|home| home.join("Library").join("Application Support"))
    } else {
        xdg("XDG_DATA_HOME").or_else(|| home_dir().map(|home| home.join(".local").join("share")))
    }
}

/// XDG variables count only when they hold an absolute path (the specification says so).
fn xdg(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

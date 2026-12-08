mod alerts;
mod dirs;
mod model;
mod process;
mod providers;
mod settings;
mod time;
mod tray_icon;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use serde::Serialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_notification::NotificationExt;

use alerts::{Alert, AlertKind};
use model::{ProviderReport, WindowKind};
use providers::claude::{self, BridgeError, BridgeState};
use settings::Settings;

pub use providers::claude::{BRIDGE_FLAG, run_bridge};

/// Run by the uninstaller: gives Claude Code its own status line back before RefillBar is removed.
pub const DISCONNECT_FLAG: &str = "--claude-disconnect";

pub fn disconnect_bridge() {
    let _ = providers::claude::disconnect();
}

const MINIMIZED_FLAG: &str = "--minimized";

enum Signal {
    Refresh,
}

struct AppState {
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    reports: Mutex<Vec<ProviderReport>>,
    refreshing: Mutex<bool>,
    /// The language the interface resolved, used for notifications.
    language: Mutex<String>,
    wake: Mutex<Sender<Signal>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    reports: Vec<ProviderReport>,
    settings: Settings,
    refreshing: bool,
    autostart: bool,
    bridge: BridgeState,
}

fn snapshot(app: &AppHandle) -> Snapshot {
    let state = app.state::<AppState>();
    let reports = state
        .reports
        .lock()
        .map(|reports| reports.clone())
        .unwrap_or_default();
    let settings = state
        .settings
        .lock()
        .map(|settings| settings.clone())
        .unwrap_or_default();
    let refreshing = state.refreshing.lock().map(|flag| *flag).unwrap_or(false);
    Snapshot {
        reports,
        settings,
        refreshing,
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        bridge: claude::bridge_state(),
    }
}

fn publish(app: &AppHandle) {
    let _ = app.emit("snapshot", snapshot(app));
}

fn wake(app: &AppHandle) {
    if let Ok(sender) = app.state::<AppState>().wake.lock() {
        let _ = sender.send(Signal::Refresh);
    }
}

#[tauri::command]
fn get_snapshot(app: AppHandle) -> Snapshot {
    snapshot(&app)
}

#[tauri::command]
fn refresh_now(app: AppHandle) {
    wake(&app);
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<Snapshot, String> {
    let settings = settings.sanitized();
    let state = app.state::<AppState>();
    settings
        .save(&state.settings_path)
        .map_err(|_| "settingsNotSaved".to_string())?;
    apply_window_settings(&app, &settings);
    if let Ok(mut current) = state.settings.lock() {
        *current = settings;
    }
    wake(&app); // the loop picks up the new interval
    Ok(snapshot(&app))
}

fn apply_window_settings(app: &AppHandle, settings: &Settings) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(settings.always_on_top);
    }
}

/// The widget's own close button: RefillBar keeps running in the tray.
#[tauri::command]
fn hide_window(app: AppHandle) {
    save_placement(&app);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

fn save_placement(app: &AppHandle) {
    use tauri_plugin_window_state::{AppHandleExt, StateFlags};
    let _ = app.save_window_state(StateFlags::SIZE | StateFlags::POSITION);
}

fn quit_app(app: &AppHandle) {
    save_placement(app);
    app.exit(0);
}

#[tauri::command]
fn set_language(app: AppHandle, language: String) {
    if let Ok(mut current) = app.state::<AppState>().language.lock() {
        *current = if language == "tr" {
            "tr".into()
        } else {
            "en".into()
        };
    }
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<Snapshot, String> {
    let launcher = app.autolaunch();
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|_| "autostartFailed".to_string())?;
    Ok(snapshot(&app))
}

#[tauri::command]
/// `chain`: keep the user's existing status line and run it behind RefillBar.
fn claude_connect(app: AppHandle, chain: Option<bool>) -> Result<Snapshot, String> {
    let executable = claude::bridge_program().ok_or_else(|| "bridgeFailed".to_string())?;
    let result = if chain.unwrap_or(false) {
        claude::connect_chained(&executable)
    } else {
        claude::connect(&executable)
    };
    result.map_err(|error| match error {
        BridgeError::Occupied => "bridgeOccupied".to_string(),
        BridgeError::InvalidSettings => "bridgeInvalidSettings".to_string(),
        BridgeError::UnsafePath => "bridgeUnsafePath".to_string(),
        BridgeError::Changed => "bridgeChanged".to_string(),
        BridgeError::NothingToChain | BridgeError::Io => "bridgeFailed".to_string(),
    })?;
    wake(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
fn claude_disconnect(app: AppHandle) -> Result<Snapshot, String> {
    claude::disconnect().map_err(|_| "bridgeFailed".to_string())?;
    wake(&app);
    Ok(snapshot(&app))
}

fn refresh_loop(app: AppHandle, signals: Receiver<Signal>) {
    loop {
        let state = app.state::<AppState>();
        if let Ok(mut flag) = state.refreshing.lock() {
            *flag = true;
        }
        publish(&app);
        let next = providers::fetch_all(time::now_unix());
        let settings = state
            .settings
            .lock()
            .map(|settings| settings.clone())
            .unwrap_or_default();
        let previous = state
            .reports
            .lock()
            .map(|mut reports| std::mem::replace(&mut *reports, next.clone()))
            .unwrap_or_default();
        if let Ok(mut flag) = state.refreshing.lock() {
            *flag = false;
        }
        if settings.notifications {
            notify(
                &app,
                &alerts::alerts(&previous, &next, settings.low_threshold),
            );
        }
        update_tray(&app, &next, settings.low_threshold);
        publish(&app);

        let wait = match settings.refresh_minutes {
            0 => Duration::from_secs(u64::MAX / 4),
            minutes => Duration::from_secs(u64::from(minutes) * 60),
        };
        match signals.recv_timeout(wait) {
            Ok(Signal::Refresh) | Err(RecvTimeoutError::Timeout) => {
                // Collapse bursts of clicks into one refresh.
                while signals.try_recv().is_ok() {}
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn window_name(kind: WindowKind, turkish: bool) -> &'static str {
    match (kind, turkish) {
        (WindowKind::FiveHour, true) => "5 saatlik",
        (WindowKind::FiveHour, false) => "5-hour",
        (WindowKind::Weekly, true) => "haftalık",
        (WindowKind::Weekly, false) => "weekly",
        (WindowKind::Other, true) => "",
        (WindowKind::Other, false) => "",
    }
}

fn notify(app: &AppHandle, found: &[Alert]) {
    let turkish = app
        .state::<AppState>()
        .language
        .lock()
        .map(|language| language.as_str() == "tr")
        .unwrap_or(false);
    for alert in found {
        let scope = if alert.group == alert.provider {
            alert.provider.clone()
        } else {
            format!("{} · {}", alert.provider, alert.group)
        };
        let window = window_name(alert.window, turkish);
        let (title, body) = match (&alert.kind, turkish) {
            (AlertKind::Low { remaining }, true) => (
                format!("{scope}: kota azaldı"),
                format!("{window} kotanın %{remaining:.0}'i kaldı."),
            ),
            (AlertKind::Low { remaining }, false) => (
                format!("{scope}: quota running low"),
                format!("{remaining:.0}% of the {window} quota is left."),
            ),
            (AlertKind::Refilled { remaining }, true) => (
                format!("{scope}: kota yenilendi"),
                format!("{window} kota yenilendi, %{remaining:.0} kullanılabilir."),
            ),
            (AlertKind::Refilled { remaining }, false) => (
                format!("{scope}: quota refilled"),
                format!("The {window} quota refilled; {remaining:.0}% is available."),
            ),
        };
        let _ = app
            .notification()
            .builder()
            .title(title.replace("  ", " "))
            .body(body.replace("  ", " ").trim())
            .show();
    }
}

fn update_tray(app: &AppHandle, reports: &[ProviderReport], threshold: f64) {
    let turkish = app
        .state::<AppState>()
        .language
        .lock()
        .map(|language| language.as_str() == "tr")
        .unwrap_or(false);
    let (five, week) = if turkish {
        ("5 sa", "hafta")
    } else {
        ("5h", "week")
    };
    let lines: Vec<String> = reports
        .iter()
        .filter(|report| !report.groups.is_empty())
        .map(|report| {
            let value = |kind| {
                tray_icon::lowest(std::slice::from_ref(report), kind).map(|value| {
                    let value = value.floor();
                    if turkish {
                        format!("%{value}")
                    } else {
                        format!("{value}%")
                    }
                })
            };
            let parts: Vec<String> = [(WindowKind::FiveHour, five), (WindowKind::Weekly, week)]
                .into_iter()
                .filter_map(|(kind, name)| value(kind).map(|value| format!("{name} {value}")))
                .collect();
            format!("{}: {}", report.name, parts.join(" · "))
        })
        .collect();
    let tooltip = if lines.is_empty() {
        "RefillBar".to_string()
    } else {
        format!(
            "RefillBar
{}",
            lines.join(
                "
"
            )
        )
    };
    let icon = tray_icon::meter(
        tray_icon::lowest(reports, WindowKind::FiveHour),
        tray_icon::lowest(reports, WindowKind::Weekly),
        threshold,
    );
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(tooltip));
        let _ = tray.set_icon(Some(tauri::image::Image::new_owned(
            icon,
            tray_icon::SIZE,
            tray_icon::SIZE,
        )));
    }
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn toggle_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let start_hidden = std::env::args().any(|argument| argument == MINIMIZED_FLAG);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            |app, _arguments, _cwd| show_main(app),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(
            // Remembers where the widget was placed and how large it was.
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION,
                )
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![MINIMIZED_FLAG]),
        ))
        .setup(move |app| {
            // A menu bar widget: no Dock icon on macOS, like skipTaskbar on Windows.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let settings_path = app.path().app_config_dir()?.join("settings.json");
            let (sender, receiver) = mpsc::channel();
            let settings = Settings::load(&settings_path);
            apply_window_settings(app.handle(), &settings);
            app.manage(AppState {
                settings: Mutex::new(settings),
                settings_path,
                reports: Mutex::new(Vec::new()),
                refreshing: Mutex::new(false),
                language: Mutex::new("en".into()),
                wake: Mutex::new(sender),
            });

            let show = MenuItem::with_id(app, "show", "Show RefillBar", true, None::<&str>)?;
            let refresh = MenuItem::with_id(app, "refresh", "Refresh", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[&show, &refresh, &PredefinedMenuItem::separator(app)?, &quit],
            )?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("RefillBar")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
                    "refresh" => wake(app),
                    "quit" => quit_app(app),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            if !start_hidden {
                show_main(app.handle());
            }
            let handle = app.handle().clone();
            std::thread::spawn(move || refresh_loop(handle, receiver));
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing the window keeps RefillBar in the tray; Quit is in the tray menu.
            WindowEvent::CloseRequested { api, .. } => {
                let _ = window.hide();
                api.prevent_close();
            }
            // Saved when the user moves on, so the place survives a shutdown or a crash.
            WindowEvent::Focused(false) => save_placement(window.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            refresh_now,
            save_settings,
            hide_window,
            set_language,
            set_autostart,
            claude_connect,
            claude_disconnect
        ])
        .run(tauri::generate_context!())
        .expect("error while running RefillBar");
}

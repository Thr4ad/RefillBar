// Prevents an additional console window on Windows in release builds. Do not remove.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Claude Code runs QuotaDeck as its status line command: answer and exit before any window starts.
    if std::env::args().any(|argument| argument == quotadeck_lib::BRIDGE_FLAG) {
        quotadeck_lib::run_bridge();
        return;
    }
    if std::env::args().any(|argument| argument == quotadeck_lib::DISCONNECT_FLAG) {
        quotadeck_lib::disconnect_bridge();
        return;
    }
    quotadeck_lib::run()
}

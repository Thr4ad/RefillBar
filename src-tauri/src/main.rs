// Prevents an additional console window on Windows in release builds. Do not remove.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Claude Code runs RefillBar as its status line command: answer and exit before any window starts.
    if std::env::args().any(|argument| argument == refillbar_lib::BRIDGE_FLAG) {
        refillbar_lib::run_bridge();
        return;
    }
    if std::env::args().any(|argument| argument == refillbar_lib::DISCONNECT_FLAG) {
        refillbar_lib::disconnect_bridge();
        return;
    }
    refillbar_lib::run()
}

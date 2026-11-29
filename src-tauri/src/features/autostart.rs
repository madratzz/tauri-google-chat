//! Launch at login. The entry starts the app with `--hidden`, so it lands in
//! the tray instead of opening a window mid-login. Debug builds never register
//! (the entry would point at `target/debug`).
//!
//! Adapted from ankurk91/google-chat-tauri (GPL-3.0-only).

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

pub const HIDDEN_ARG: &str = "--hidden";

/// Reads the OS state, since the user may remove the entry elsewhere.
pub fn is_enabled(app: &AppHandle) -> bool {
    !cfg!(debug_assertions) && app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn set(app: &AppHandle, enabled: bool) {
    if cfg!(debug_assertions) {
        log::warn!("autostart: ignored set({enabled}) in a debug build");
        return;
    }
    let m = app.autolaunch();
    let result = if enabled { m.enable() } else { m.disable() };
    if let Err(e) = result {
        log::error!("autostart: failed to set {enabled}: {e}");
    }
}

/// True when this launch should stay in the tray.
pub fn launched_hidden() -> bool {
    std::env::args().any(|a| a == HIDDEN_ARG)
}

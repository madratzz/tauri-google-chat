//! App icon (window, Dock, tray) and title bar theme.

use tauri::{image::Image, AppHandle, Manager, Theme};

use crate::settings::Settings;

const COLOR_ICON: &[u8] = include_bytes!("../../icons/google-chat-color.png");
const DARK_ICON: &[u8] = include_bytes!("../../icons/google-chat-dark.png");
const WHITE_ICON: &[u8] = include_bytes!("../../icons/google-chat-white.png");
/// Full-colour mark with a black top bar, for light system themes.
const BAR_DARK_ICON: &[u8] = include_bytes!("../../icons/google-chat-bar-dark.png");
/// Full-colour mark with a white top bar, for dark system themes.
const BAR_WHITE_ICON: &[u8] = include_bytes!("../../icons/google-chat-bar-white.png");

/// Sets the native window appearance (title bar) to follow the system or a
/// fixed light/dark theme, since it can't see Google Chat's own theme.
pub(crate) fn apply_title_bar(app: &AppHandle, prefs: &Settings) {
    let theme = match prefs.title_bar.as_str() {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    };
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_theme(theme);
    }
}

/// The window's current appearance, used to pick a monochrome icon.
pub(crate) fn current_theme(app: &AppHandle) -> Option<Theme> {
    app.get_webview_window("main").and_then(|w| w.theme().ok())
}

/// Chooses the icon bytes for a setting. "system" (the default) keeps the
/// colour mark and makes only its top bar white on dark themes and black on
/// light or unknown themes.
pub(crate) fn icon_bytes(icon: &str, theme: Option<Theme>) -> &'static [u8] {
    match icon {
        "color" => COLOR_ICON,
        "dark" => DARK_ICON,
        "white" => WHITE_ICON,
        _ => match theme {
            Some(Theme::Dark) => BAR_WHITE_ICON,
            _ => BAR_DARK_ICON,
        },
    }
}

/// Applies the icon to the window (taskbar), the macOS Dock, and the tray.
pub(crate) fn apply_icon(app: &AppHandle, prefs: &Settings, theme: Option<Theme>) {
    let bytes = icon_bytes(&prefs.icon, theme);
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Ok(icon) = Image::from_bytes(bytes) {
        let _ = window.set_icon(icon);
    }
    #[cfg(target_os = "macos")]
    set_macos_dock_icon(bytes);

    if let Some(tray) = app.tray_by_id("main") {
        if let Ok(icon) = Image::from_bytes(bytes) {
            let _ = tray.set_icon(Some(icon));
        }
        #[cfg(target_os = "macos")]
        let _ = tray.set_icon_as_template(prefs.icon != "color");
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn set_macos_dock_icon(icon_bytes: &[u8]) {
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(icon_bytes);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };
    let ns_app = NSApplication::sharedApplication(mtm);
    // SAFETY: called on the main thread with a valid, retained NSImage.
    unsafe { ns_app.setApplicationIconImage(Some(&image)) };
}

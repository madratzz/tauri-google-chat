//! Tray icon: left click toggles the window, menu has Show and Quit.

use std::sync::atomic::AtomicBool;

use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle,
};

use crate::features::appearance::{current_theme, icon_bytes};
use crate::settings::Settings;
use crate::toggle_main;

/// Hide-to-tray is only safe when a tray icon exists to bring the window back.
pub static TRAY_READY: AtomicBool = AtomicBool::new(false);

pub(crate) fn build_tray(app: &AppHandle, prefs: &Settings) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "show", "Show Google Chat", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;
    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Google Chat")
        .menu(&menu)
        .show_menu_on_left_click(false)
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
    let bytes = icon_bytes(&prefs.icon, current_theme(app));
    match Image::from_bytes(bytes) {
        Ok(icon) => builder = builder.icon(icon),
        Err(_) => {
            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }
        }
    }
    // macOS template images are tinted by the menu bar, so the monochrome
    // variants render black or white automatically. Color stays as-is.
    #[cfg(target_os = "macos")]
    {
        builder = builder.icon_as_template(prefs.icon != "color");
    }
    builder.build(app)?;
    Ok(())
}

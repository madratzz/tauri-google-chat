//! Application menu and its actions.

use std::sync::Mutex;

use tauri::{
    menu::{CheckMenuItem, CheckMenuItemBuilder, Menu, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Manager, Url, Wry,
};
use tauri_plugin_opener::OpenerExt;

use crate::features::{appearance, autostart, peek, reset};
use crate::settings::{self, Settings};
use crate::util::{self, clamp_zoom};
use crate::{navigate_main, show_main, CHAT_URL, SIGN_OUT_URL};

/// Preferences check items, kept so their ticks can follow the real state.
static PREF_ITEMS: Mutex<Vec<CheckMenuItem<Wry>>> = Mutex::new(Vec::new());

pub(crate) fn build_menu(app: &AppHandle, prefs: &Settings) -> tauri::Result<Menu<Wry>> {
    #[cfg(target_os = "macos")]
    let (back_key, fwd_key, home_key) = ("Cmd+[", "Cmd+]", "Cmd+Shift+H");
    #[cfg(not(target_os = "macos"))]
    let (back_key, fwd_key, home_key) = ("Alt+Left", "Alt+Right", "Alt+Home");

    let sep = || PredefinedMenuItem::separator(app);

    let reload = MenuItem::with_id(app, "reload", "Reload", true, Some("CmdOrCtrl+R"))?;
    let back = MenuItem::with_id(app, "back", "Back", true, Some(back_key))?;
    let forward = MenuItem::with_id(app, "forward", "Forward", true, Some(fwd_key))?;
    let home = MenuItem::with_id(app, "go-home", "Go to Chat", true, Some(home_key))?;
    let find = MenuItem::with_id(app, "find", "Search Chat", true, Some("CmdOrCtrl+F"))?;
    let zoom_in = MenuItem::with_id(app, "zoom-in", "Zoom In", true, Some("CmdOrCtrl+="))?;
    let zoom_out = MenuItem::with_id(app, "zoom-out", "Zoom Out", true, Some("CmdOrCtrl+-"))?;
    let zoom_reset =
        MenuItem::with_id(app, "zoom-reset", "Actual Size", true, Some("CmdOrCtrl+0"))?;
    let quit = MenuItem::with_id(app, "quit", "Quit Google Chat", true, Some("CmdOrCtrl+Q"))?;
    let sign_out = MenuItem::with_id(app, "sign-out", "Sign Out", true, None::<&str>)?;
    // Native, so it works even when a peek page hides the injected toolbar.
    let close = MenuItem::with_id(app, "close", "Close", true, Some("CmdOrCtrl+W"))?;

    let icon_menu = Submenu::with_items(
        app,
        "App Icon",
        true,
        &[
            &MenuItem::with_id(app, "icon-system", "Match System", true, None::<&str>)?,
            &MenuItem::with_id(app, "icon-color", "Color", true, None::<&str>)?,
            &MenuItem::with_id(app, "icon-dark", "Dark", true, None::<&str>)?,
            &MenuItem::with_id(app, "icon-white", "White", true, None::<&str>)?,
        ],
    )?;

    let title_bar_menu = Submenu::with_items(
        app,
        "Title Bar",
        true,
        &[
            &MenuItem::with_id(app, "titlebar-system", "Match System", true, None::<&str>)?,
            &MenuItem::with_id(app, "titlebar-light", "Light", true, None::<&str>)?,
            &MenuItem::with_id(app, "titlebar-dark", "Dark", true, None::<&str>)?,
        ],
    )?;

    let login = CheckMenuItemBuilder::with_id("pref-autostart", "Launch at Login")
        .checked(autostart::is_enabled(app))
        .enabled(!cfg!(debug_assertions))
        .build(app)?;
    let hidden = CheckMenuItemBuilder::with_id("pref-start-hidden", "Start Hidden in Tray")
        .checked(prefs.start_hidden)
        .build(app)?;
    if let Ok(mut items) = PREF_ITEMS.lock() {
        *items = vec![login.clone(), hidden.clone()];
    }
    #[cfg(target_os = "linux")]
    let spelling = crate::features::spellcheck::submenu(app, prefs)?;
    #[cfg(target_os = "linux")]
    let prefs_menu = Submenu::with_items(
        app,
        "Preferences",
        true,
        &[&login, &hidden, &sep()?, &spelling],
    )?;
    #[cfg(not(target_os = "linux"))]
    let prefs_menu = Submenu::with_items(app, "Preferences", true, &[&login, &hidden])?;

    #[cfg(target_os = "macos")]
    let app_menu = Submenu::with_items(
        app,
        "Google Chat",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &sep()?,
            &prefs_menu,
            &sep()?,
            &sign_out,
            &sep()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &sep()?,
            &quit,
        ],
    )?;
    #[cfg(not(target_os = "macos"))]
    let app_menu = Submenu::with_items(app, "File", true, &[&sign_out, &sep()?, &quit])?;

    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &sep()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &sep()?,
            &PredefinedMenuItem::select_all(app, None)?,
            &sep()?,
            &find,
        ],
    )?;

    let view_menu = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &reload,
            &back,
            &forward,
            &home,
            &sep()?,
            &zoom_in,
            &zoom_out,
            &zoom_reset,
            &sep()?,
            &icon_menu,
            &title_bar_menu,
        ],
    )?;

    let window_menu = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &sep()?,
            &close,
        ],
    )?;

    let help_menu = Submenu::with_items(
        app,
        "Help",
        true,
        &[
            &MenuItem::with_id(app, "show-logs", "Show Logs", true, None::<&str>)?,
            &MenuItem::with_id(app, "reset", "Reset App Data…", true, None::<&str>)?,
        ],
    )?;

    #[cfg(target_os = "macos")]
    return Menu::with_items(
        app,
        &[&app_menu, &edit_menu, &view_menu, &window_menu, &help_menu],
    );
    #[cfg(not(target_os = "macos"))]
    Menu::with_items(
        app,
        &[
            &app_menu,
            &edit_menu,
            &view_menu,
            &prefs_menu,
            &window_menu,
            &help_menu,
        ],
    )
}

fn sync_pref_items(app: &AppHandle) {
    let prefs = settings::get(app);
    if let Ok(items) = PREF_ITEMS.lock() {
        for item in items.iter() {
            let checked = match item.id().as_ref() {
                "pref-autostart" => autostart::is_enabled(app),
                "pref-start-hidden" => prefs.start_hidden,
                _ => continue,
            };
            let _ = item.set_checked(checked);
        }
    }
}

pub(crate) fn handle_menu(app: &AppHandle, id: &str) {
    let main = app.get_webview_window("main");
    #[cfg(target_os = "linux")]
    if id.starts_with(crate::features::spellcheck::MENU_PREFIX) {
        crate::features::spellcheck::handle(app, id);
        return;
    }
    match id {
        "close" => {
            // Close the preview first; otherwise close the focused window.
            if app.get_webview("peek").is_some() {
                peek::close_peek(app);
            } else if let Some(w) = app
                .webview_windows()
                .into_values()
                .find(|w| w.is_focused().unwrap_or(false))
            {
                let _ = w.close();
            }
        }
        "reload" => {
            if let Some(w) = main {
                let _ = w.reload();
            }
        }
        "back" => {
            if let Some(w) = main {
                let _ = w.eval("history.back()");
            }
        }
        "forward" => {
            if let Some(w) = main {
                let _ = w.eval("history.forward()");
            }
        }
        "go-home" => navigate_main(app, CHAT_URL.parse().expect("valid Chat URL")),
        "find" => {
            if let Some(w) = main {
                let _ = w.eval("window.__gcdFocusSearch && window.__gcdFocusSearch()");
            }
        }
        "sign-out" => {
            let url: Url = SIGN_OUT_URL.parse().expect("valid sign-out URL");
            navigate_main(app, url);
            show_main(app);
        }
        "zoom-in" | "zoom-out" | "zoom-reset" => {
            let s = settings::update(app, |s| {
                s.zoom = match id {
                    "zoom-in" => clamp_zoom(s.zoom + util::ZOOM_STEP),
                    "zoom-out" => clamp_zoom(s.zoom - util::ZOOM_STEP),
                    _ => 1.0,
                }
            });
            if let Some(w) = main {
                let _ = w.set_zoom(s.zoom);
            }
        }
        "icon-system" | "icon-color" | "icon-dark" | "icon-white" => {
            let s = settings::update(app, |s| s.icon = id.trim_start_matches("icon-").into());
            appearance::apply_icon(app, &s, appearance::current_theme(app));
        }
        "titlebar-system" | "titlebar-light" | "titlebar-dark" => {
            let s = settings::update(app, |s| {
                s.title_bar = id.trim_start_matches("titlebar-").into()
            });
            appearance::apply_title_bar(app, &s);
        }
        "pref-autostart" => {
            autostart::set(app, !autostart::is_enabled(app));
            sync_pref_items(app);
        }
        "pref-start-hidden" => {
            settings::update(app, |s| s.start_hidden = !s.start_hidden);
            sync_pref_items(app);
        }
        "show-logs" => {
            if let Ok(dir) = app.path().app_log_dir() {
                let _ = std::fs::create_dir_all(&dir);
                if let Err(e) = app.opener().open_path(dir.to_string_lossy(), None::<&str>) {
                    log::error!("failed to open log folder: {e}");
                }
            }
        }
        "reset" => reset::request(app),
        "show" => show_main(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

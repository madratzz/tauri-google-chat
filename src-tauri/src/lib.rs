mod features;
mod settings;
mod util;

use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::StateFlags;

use features::{
    appearance, autostart, downloads, media, menu, notifications, peek, reset, tray, unread,
};
use settings::SettingsState;
use util::{
    is_blank_url, is_in_app_url, is_openable_externally, is_sign_in_url, is_signed_out_landing,
};

pub(crate) const CHAT_URL: &str = "https://chat.google.com/";
/// Google sign-in for Chat; returns to Chat afterwards (and passes straight
/// through when already signed in).
const SIGN_IN_URL: &str =
    "https://accounts.google.com/ServiceLogin?service=dynamite&continue=https%3A%2F%2Fchat.google.com%2F";
/// Ends the Google session inside the app only, then returns to Chat (which
/// then redirects to sign-in).
pub(crate) const SIGN_OUT_URL: &str =
    "https://accounts.google.com/Logout?continue=https%3A%2F%2Fchat.google.com%2F";
// Intentional: Google blocks some embedded-browser user agents. Retest before changing.
pub(crate) const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.4 Safari/605.1.15";

/// Main-window script: Google Chat serves this user agent a single-file
/// attachment picker; mark file inputs `multiple` so several can be attached.
const MULTI_FILE_JS: &str = include_str!("inject/multi_file.js");
/// Main-window script: offline banner with Retry; reloads when back online.
const OFFLINE_JS: &str = include_str!("inject/offline.js");
/// Main-window script: Ctrl/Cmd+F opens and focuses Chat's search box.
const SEARCH_JS: &str = include_str!("inject/search.js");

pub fn run() {
    let context = tauri::generate_context!();
    // Before Tauri or any webview touches the data directories.
    reset::take_pending(&context.config().identifier);

    let start_hidden_arg = autostart::launched_hidden();

    let app = tauri::Builder::default()
        // Must be registered first: a second launch focuses the existing window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app)
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Never restore a hidden (tray) state, and only track the main window.
                .with_state_flags(StateFlags::all() - StateFlags::VISIBLE)
                .with_filter(|label| label == "main")
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(2_000_000)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![autostart::HIDDEN_ARG]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(peek::PeekUrl(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![notifications::show_notification])
        .setup(move |app| {
            let handle = app.handle().clone();
            let prefs = settings::load(&handle);
            app.manage(SettingsState(Mutex::new(prefs.clone())));
            let start_hidden = start_hidden_arg || prefs.start_hidden;

            let app_new_window = handle.clone();
            let main = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(CHAT_URL.parse().expect("valid Google Chat URL")),
            )
            .title("Google Chat")
            .inner_size(1280.0, 860.0)
            .min_inner_size(600.0, 400.0)
            .resizable(true)
            // Created hidden; shown below unless starting in the tray. The
            // window-state plugin never restores visibility.
            .visible(false)
            .user_agent(USER_AGENT)
            // Let file drops reach the page (Chat attachments) instead of Tauri.
            .disable_drag_drop_handler()
            .on_download(|webview, event| downloads::handle_download(webview.app_handle(), event))
            .on_permission_request(media::answer)
            .initialization_script(OFFLINE_JS)
            .initialization_script(peek::MAIN_PEEK_CLOSE_JS)
            .initialization_script(MULTI_FILE_JS)
            .initialization_script(notifications::SCRIPT)
            .initialization_script(SEARCH_JS)
            .on_navigation({
                let app = handle.clone();
                move |nav_url| {
                    if nav_url.host_str() == Some(peek::PEEK_ACTION_HOST) {
                        let app = app.clone();
                        tauri::async_runtime::spawn(async move { peek::close_peek(&app) });
                        return false;
                    }
                    true
                }
            })
            .on_new_window(move |url, _| {
                log::debug!("new window requested: {url}");
                let app = app_new_window.clone();
                if is_blank_url(&url) {
                    // Script-driven popups (window.open() then write/redirect) can't
                    // be followed once denied; a peek of them is just a blank page.
                } else if is_sign_in_url(&url) {
                    // Sign-in must run in the main window, not the peek overlay.
                    tauri::async_runtime::spawn(async move { navigate_main(&app, url) });
                } else if is_in_app_url(&url) {
                    // Defer: creating a webview inside this callback is unsafe on
                    // macOS and Windows.
                    tauri::async_runtime::spawn(
                        async move { peek::create_peek_overlay(&app, url) },
                    );
                } else {
                    open_externally(&app, &url);
                }
                NewWindowResponse::Deny
            })
            .on_page_load({
                let app = handle.clone();
                move |_, payload| {
                    // Signed out, chat.google.com redirects to a marketing page whose
                    // Sign in button does nothing in an embedded webview. Go straight
                    // to Google's sign-in for Chat instead.
                    if matches!(payload.event(), PageLoadEvent::Started)
                        && is_signed_out_landing(payload.url())
                        && claim_sign_in_redirect()
                    {
                        let url: Url = SIGN_IN_URL.parse().expect("valid sign-in URL");
                        log::info!("signed-out landing page; opening sign-in");
                        let app = app.clone();
                        tauri::async_runtime::spawn(async move { navigate_main(&app, url) });
                    }
                }
            })
            .on_document_title_changed({
                let app = handle.clone();
                move |_, title| unread::update_unread(&app, &title)
            })
            .build()?;

            if (prefs.zoom - 1.0).abs() > f64::EPSILON {
                let _ = main.set_zoom(prefs.zoom);
            }

            let app_events = handle.clone();
            main.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    peek::schedule_peek_reposition(&app_events)
                }
                WindowEvent::ThemeChanged(theme) => {
                    appearance::apply_icon(&app_events, &settings::get(&app_events), Some(*theme))
                }
                WindowEvent::CloseRequested { api, .. }
                    if tray::TRAY_READY.load(Ordering::Relaxed) =>
                {
                    api.prevent_close();
                    if let Some(w) = app_events.get_webview_window("main") {
                        let _ = w.hide();
                    }
                }
                _ => {}
            });

            app.set_menu(menu::build_menu(&handle, &prefs)?)?;
            match tray::build_tray(&handle, &prefs) {
                Ok(()) => tray::TRAY_READY.store(true, Ordering::Relaxed),
                Err(e) => log::warn!("tray unavailable, closing the window will quit: {e}"),
            }
            appearance::apply_icon(&handle, &prefs, appearance::current_theme(&handle));
            appearance::apply_title_bar(&handle, &prefs);
            #[cfg(target_os = "linux")]
            features::spellcheck::apply(&handle);

            // Without a tray there is no way back to a hidden window.
            if !(start_hidden && tray::TRAY_READY.load(Ordering::Relaxed)) {
                show_main(&handle);
            }
            Ok(())
        })
        .on_menu_event(|app, event| menu::handle_menu(app, event.id().as_ref()))
        .build(context)
        .expect("failed to build Google Chat desktop app");

    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            show_main(_app);
        }
    });
}

pub(crate) fn show_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub(crate) fn toggle_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
            let _ = w.hide();
        } else {
            show_main(app);
        }
    }
}

// Link policy is applied only to new-window requests (how Chat opens message
// links). In-page navigations are never filtered: on macOS the navigation
// handler also fires for iframes and `javascript:` links, and filtering them
// breaks Google sign-in.

/// Allows at most one automatic sign-in redirect per minute, so an account
/// that keeps landing on the marketing page can't loop.
fn claim_sign_in_redirect() -> bool {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let last = LAST.load(Ordering::Relaxed);
    if now.saturating_sub(last) < 60 {
        return false;
    }
    LAST.store(now, Ordering::Relaxed);
    true
}

/// Loads `url` in the main window (sign-in, sign-out, Go to Chat).
pub(crate) fn navigate_main(app: &AppHandle, url: Url) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        peek::close_peek(&app2);
        if let Some(w) = app2.get_webview_window("main") {
            if let Err(e) = w.navigate(url) {
                log::error!("failed to navigate main window: {e}");
            }
        }
    });
}

pub(crate) fn open_externally(app: &AppHandle, url: &Url) {
    if !is_openable_externally(url) {
        log::warn!("ignored link with unsupported scheme: {}", url.scheme());
        return;
    }
    // Navigation callbacks run on a webview thread on Windows; don't block it.
    let app = app.clone();
    let url = url.to_string();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = app.opener().open_url(url, None::<&str>) {
            log::error!("failed to open link externally: {e}");
        }
    });
}

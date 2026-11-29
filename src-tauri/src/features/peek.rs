//! In-window peek overlay for Google links, and pop-out windows.

use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};
use std::time::Duration;

#[cfg(target_os = "windows")]
use tauri::WindowEvent;
use tauri::{
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, LogicalPosition, LogicalSize, Manager, Url, WebviewUrl, WebviewWindowBuilder,
};

use crate::features::downloads::handle_download;
use crate::util::{self, is_blank_url, is_in_app_url, title_for_url};
use crate::{open_externally, USER_AGENT};

pub const PEEK_ACTION_HOST: &str = "peek-action.tauri.internal";
/// Floating toolbar in peek webviews. Buttons navigate to sentinel URLs that
/// `on_navigation` intercepts on the Rust side.
const PEEK_TOOLBAR_JS: &str = include_str!("../inject/peek_toolbar.js");
/// Main-window script: while a peek is open, Escape or a click on the main
/// window closes it, so a blank peek can never trap the user.
pub const MAIN_PEEK_CLOSE_JS: &str = include_str!("../inject/main_peek_close.js");

static CHILD_WINDOW_COUNTER: AtomicU64 = AtomicU64::new(1);
/// Bumped on every resize; a deferred reposition only runs if it is still the latest.
static RESIZE_GENERATION: AtomicU64 = AtomicU64::new(0);

// Holds the real URL of the current peek webview.
// On Windows/WebView2, on_navigation fires on a background thread and
// the navigation cancel is async — by the time expand_peek runs,
// peek.url() already returns the sentinel URL, not the real content URL.
pub struct PeekUrl(pub Mutex<Option<Url>>);

/// Creates a child webview overlay inside the main window, centred.
/// This is a true in-window PiP — no separate OS window.
pub(crate) fn create_peek_overlay(app: &AppHandle, url: Url) {
    if let Some(existing) = app.get_webview("peek") {
        let _ = existing.close();
    }
    let Some(main_window) = app.get_window("main") else {
        return;
    };
    let (size, pos) = peek_size_and_position_logical(app);

    // Store the real URL before creating the webview (see `PeekUrl`).
    if let Ok(mut guard) = app.state::<PeekUrl>().0.lock() {
        *guard = Some(url.clone());
    }

    let app_for_nav = app.clone();
    let app_for_new = app.clone();
    let builder = WebviewBuilder::new("peek", WebviewUrl::External(url))
        .user_agent(USER_AGENT)
        // Let file drops reach the page (Chat attachments) instead of Tauri.
        .disable_drag_drop_handler()
        .on_download(|webview, event| {
            // A link that turns out to be a download leaves the peek blank.
            if matches!(event, DownloadEvent::Requested { .. }) {
                let app = webview.app_handle().clone();
                tauri::async_runtime::spawn(async move { close_peek(&app) });
            }
            handle_download(webview.app_handle(), event)
        })
        .initialization_script(PEEK_TOOLBAR_JS)
        .on_page_load(|webview, payload| {
            // Init scripts don't always run (e.g. about:blank, error pages);
            // re-inject so Close is always reachable.
            if matches!(payload.event(), PageLoadEvent::Finished) {
                let _ = webview.eval(PEEK_TOOLBAR_JS);
            }
        })
        .on_navigation(move |nav_url| {
            if nav_url.host_str() == Some(PEEK_ACTION_HOST) {
                // On Windows/WebView2 this runs on a background thread and window
                // ops would deadlock, so defer the work to the async runtime.
                let app = app_for_nav.clone();
                match nav_url.path() {
                    "/expand" => {
                        tauri::async_runtime::spawn(async move { expand_peek(&app) });
                    }
                    "/close" => {
                        tauri::async_runtime::spawn(async move { close_peek(&app) });
                    }
                    _ => {}
                }
                return false;
            }
            true
        })
        .on_new_window(move |url, _| {
            if is_blank_url(&url) {
                eprintln!("[gcd] ignored blank popup");
            } else if is_in_app_url(&url) {
                let app = app_for_new.clone();
                tauri::async_runtime::spawn(async move { open_child_window(&app, url) });
            } else {
                open_externally(&app_for_new, &url);
            }
            NewWindowResponse::Deny
        });

    match main_window.add_child(builder, pos, size) {
        Ok(_) => set_main_peek_flag(app, true),
        Err(e) => eprintln!("failed to create peek overlay: {e}"),
    }
}

/// Tells the main page whether a peek is open (see `MAIN_PEEK_CLOSE_JS`).
pub(crate) fn set_main_peek_flag(app: &AppHandle, open: bool) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.eval(format!("window.__gcdPeekOpen = {open};"));
    }
}

/// Pops the peek webview out into a standalone window, then closes the overlay.
pub(crate) fn expand_peek(app: &AppHandle) {
    let Some(peek) = app.get_webview("peek") else {
        return;
    };
    // Read (and clear) the real URL from state rather than peek.url(); see `PeekUrl`.
    let url = app
        .state::<PeekUrl>()
        .0
        .lock()
        .ok()
        .and_then(|mut g| g.take());
    let _ = peek.close();
    set_main_peek_flag(app, false);
    if let Some(url) = url {
        open_child_window(app, url);
    }
}

/// Standalone window for Google Workspace content (Docs, Drive, Meet, ...).
pub(crate) fn open_child_window(app: &AppHandle, url: Url) {
    let label = format!(
        "expanded-{}",
        CHILD_WINDOW_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let app_new = app.clone();

    // Creating a new WebviewWindow (instead of navigate()) avoids corrupting
    // WebView2 internal state on Windows.
    let result = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url.clone()))
        .title(title_for_url(&url))
        .inner_size(1180.0, 820.0)
        .min_inner_size(480.0, 360.0)
        .resizable(true)
        .user_agent(USER_AGENT)
        // Let file drops reach the page (Chat attachments) instead of Tauri.
        .disable_drag_drop_handler()
        .on_download(|webview, event| handle_download(webview.app_handle(), event))
        .on_new_window(move |new_url, _| {
            if is_blank_url(&new_url) {
                eprintln!("[gcd] ignored blank popup");
            } else if is_in_app_url(&new_url) {
                let app = app_new.clone();
                tauri::async_runtime::spawn(async move { open_child_window(&app, new_url) });
            } else {
                open_externally(&app_new, &new_url);
            }
            NewWindowResponse::Deny
        })
        .build();

    match result {
        // WebView2 can silently swallow close(); force-release the process.
        #[cfg(target_os = "windows")]
        Ok(win) => {
            let win_clone = win.clone();
            win.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = win_clone.destroy();
                }
            });
        }
        #[cfg(not(target_os = "windows"))]
        Ok(_) => {}
        Err(e) => eprintln!("failed to open window: {e}"),
    }
}

pub(crate) fn close_peek(app: &AppHandle) {
    if let Ok(mut g) = app.state::<PeekUrl>().0.lock() {
        *g = None;
    }
    if let Some(peek) = app.get_webview("peek") {
        let _ = peek.close();
    }
    set_main_peek_flag(app, false);
}

/// Debounced: a resize drag fires many events; only reposition once it settles.
pub(crate) fn schedule_peek_reposition(app: &AppHandle) {
    if app.get_webview("peek").is_none() {
        return;
    }
    let generation = RESIZE_GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        if RESIZE_GENERATION.load(Ordering::Relaxed) != generation {
            return;
        }
        let app2 = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(peek) = app2.get_webview("peek") {
                let (size, pos) = peek_size_and_position_logical(&app2);
                let _ = peek.set_size(size);
                let _ = peek.set_position(pos);
            }
        });
    });
}

pub(crate) fn peek_size_and_position_logical(
    app: &AppHandle,
) -> (LogicalSize<f64>, LogicalPosition<f64>) {
    let fallback = (
        LogicalSize::new(800.0, 600.0),
        LogicalPosition::new(100.0, 100.0),
    );
    let Some(main_window) = app.get_window("main") else {
        return fallback;
    };
    let Ok(phys) = main_window.inner_size() else {
        return fallback;
    };
    let scale = main_window.scale_factor().unwrap_or(1.0);
    let (x, y, w, h) = util::peek_geometry(phys.width as f64 / scale, phys.height as f64 / scale);
    (LogicalSize::new(w, h), LogicalPosition::new(x, y))
}

//! Dock/taskbar badge and tray tooltip from the page title's unread count.
//! (Per-message notifications come from `features::notifications`.)

use std::sync::atomic::{AtomicI64, Ordering};

use tauri::{AppHandle, Manager};

use crate::util::unread_from_title;

static LAST_UNREAD: AtomicI64 = AtomicI64::new(0);

/// Sets the dock/taskbar badge and tray tooltip from the page title.
pub(crate) fn update_unread(app: &AppHandle, title: &str) {
    let count = unread_from_title(title);
    let previous = LAST_UNREAD.swap(count, Ordering::Relaxed);
    if count == previous {
        return;
    }
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let Some(w) = app.get_webview_window("main") else {
            return;
        };
        let _ = w.set_badge_count((count > 0).then_some(count));
        if let Some(tray) = app.tray_by_id("main") {
            let tip = if count > 0 {
                format!("Google Chat — {count} unread")
            } else {
                "Google Chat".into()
            };
            let _ = tray.set_tooltip(Some(tip));
        }
    });
}

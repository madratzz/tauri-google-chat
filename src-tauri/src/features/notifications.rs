//! Per-message desktop notifications.
//!
//! `inject/notifications.js` replaces `window.Notification` and forwards each
//! notification here through the `show_notification` command. On Linux the
//! notification is clickable: a click raises the window, then runs Chat's own
//! click handler so the conversation opens. macOS and Windows show it through
//! the notification plugin, which offers no click callback.
//!
//! Adapted from ankurk91/google-chat-tauri (GPL-3.0-only).

use tauri::AppHandle;

pub const SCRIPT: &str = include_str!("../inject/notifications.js");

/// Called by the page. Text comes from a remote page, so it is clamped.
#[tauri::command]
pub fn show_notification(app: AppHandle, id: u32, title: String, body: Option<String>) {
    let title: String = title.chars().take(200).collect();
    let body = body.map(|b| b.chars().take(500).collect::<String>());
    show(&app, id, &title, body.as_deref());
}

fn show(app: &AppHandle, id: u32, title: &str, body: Option<&str>) {
    #[cfg(target_os = "linux")]
    linux::enqueue(app, id, title, body);

    #[cfg(not(target_os = "linux"))]
    {
        use tauri_plugin_notification::NotificationExt;
        let _ = id;
        let mut b = app.notification().builder().title(title);
        if let Some(body) = body {
            b = b.body(body);
        }
        if let Err(e) = b.show() {
            log::error!("notification: failed to show: {e}");
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Mutex, OnceLock};
    use std::time::Duration;

    use tauri::{AppHandle, Manager};

    /// Each clickable notification holds a thread and a D-Bus connection
    /// until it is clicked or dismissed; past this many they show unclickable.
    const MAX_WAITERS: usize = 16;
    static WAITERS: AtomicUsize = AtomicUsize::new(0);

    struct Job {
        app: AppHandle,
        id: u32,
        title: String,
        body: Option<String>,
    }

    /// `show()` is a blocking D-Bus call and commands run on the GTK main
    /// thread, so hand it to one worker that keeps notifications in order.
    pub fn enqueue(app: &AppHandle, id: u32, title: &str, body: Option<&str>) {
        static QUEUE: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
        let queue = QUEUE.get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Job>();
            let _ = std::thread::Builder::new()
                .name("notifications".into())
                .spawn(move || {
                    for job in rx {
                        deliver(job);
                    }
                });
            Mutex::new(tx)
        });
        let job = Job {
            app: app.clone(),
            id,
            title: title.to_owned(),
            body: body.map(str::to_owned),
        };
        if let Ok(tx) = queue.lock() {
            let _ = tx.send(job);
        }
    }

    #[allow(deprecated)] // `try_update` needs a newer rust-version.
    fn claim() -> bool {
        WAITERS
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < MAX_WAITERS).then_some(n + 1)
            })
            .is_ok()
    }

    fn release() {
        WAITERS.fetch_sub(1, Ordering::SeqCst);
    }

    fn deliver(job: Job) {
        let mut n = notify_rust::Notification::new();
        n.summary(&job.title)
            .appname("Google Chat")
            .icon("google-chat-desktop")
            .hint(notify_rust::Hint::Category("im.received".into()));
        if let Some(body) = &job.body {
            n.body(body);
        }

        if !claim() {
            if let Err(e) = n.show() {
                log::error!("notification: failed to show: {e}");
            }
            return;
        }
        n.action("default", "Open");
        let handle = match n.show() {
            Ok(h) => h,
            Err(e) => {
                release();
                log::error!("notification: failed to show: {e}");
                return;
            }
        };
        let (app, id) = (job.app, job.id);
        let spawned = std::thread::Builder::new()
            .name(format!("notif-wait-{id}"))
            .spawn(move || {
                handle.wait_for_action(|action| {
                    if action == "default" {
                        activated(&app, id);
                    }
                });
                release();
            });
        if spawned.is_err() {
            release();
        }
    }

    /// Raise the window first: Chat's router ignores clicks while hidden.
    fn activated(app: &AppHandle, id: u32) {
        crate::show_main(app);
        std::thread::sleep(Duration::from_millis(300));
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.eval(format!(
                "window.__gcdNotificationClicked && window.__gcdNotificationClicked({id})"
            ));
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn waiter_cap_holds_and_releases() {
            for _ in 0..MAX_WAITERS {
                assert!(claim());
            }
            assert!(!claim());
            release();
            assert!(claim());
            for _ in 0..MAX_WAITERS {
                release();
            }
            assert_eq!(WAITERS.load(Ordering::SeqCst), 0);
        }
    }
}

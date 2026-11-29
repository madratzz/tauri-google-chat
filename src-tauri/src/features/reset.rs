//! Help → Reset App Data: sign out and return every preference to its default.
//!
//! Clearing data from a running webview does not stick (the cookie jar is
//! written back as it shuts down), so this writes a marker and restarts; the
//! next launch empties the app's directories before any webview exists.
//!
//! Adapted from ankurk91/google-chat-tauri (GPL-3.0-only).

use std::path::{Path, PathBuf};
use std::time::Duration;

use tauri::{AppHandle, Manager};

const MARKER: &str = ".reset-pending";
/// Kept across a reset so the logs can explain what happened.
const KEEP: &[&str] = &["logs"];

pub fn request(app: &AppHandle) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

    let app2 = app.clone();
    app.dialog()
        .message(
            "You will be signed out and all settings will return to their defaults.\n\n\
             The app will restart.",
        )
        .title("Reset app data?")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Reset".into(),
            "Cancel".into(),
        ))
        .show(move |confirmed| {
            if confirmed {
                perform(&app2);
            }
        });
}

fn perform(app: &AppHandle) {
    crate::features::autostart::set(app, false);
    let Ok(dir) = app.path().app_config_dir() else {
        log::error!("reset: no config directory");
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    if let Err(e) = std::fs::write(dir.join(MARKER), std::process::id().to_string()) {
        log::error!("reset: could not write marker: {e}");
        return;
    }
    log::info!("reset: restarting to wipe app data");
    app.request_restart();
}

/// Runs first thing in `run()`, before Tauri or any webview starts.
pub fn take_pending(identifier: &str) {
    let Some(marker) = dirs::config_dir().map(|d| d.join(identifier).join(MARKER)) else {
        return;
    };
    if !marker.exists() {
        return;
    }
    let requester = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok());
    let _ = std::fs::remove_file(&marker);
    wait_for_previous_process(requester);
    for dir in data_dirs(identifier) {
        empty_dir(&dir, KEEP);
    }
    eprintln!("reset: app data wiped");
}

fn data_dirs(identifier: &str) -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut out: Vec<PathBuf> = [
        dirs::config_dir(),
        dirs::data_dir(),
        dirs::data_local_dir(),
        dirs::cache_dir(),
    ]
    .into_iter()
    .flatten()
    .map(|base| base.join(identifier))
    .collect();
    #[cfg(target_os = "macos")]
    if let Some(home) = dirs::home_dir() {
        out.push(home.join("Library/WebKit").join(identifier));
    }
    out.sort();
    out.dedup();
    out
}

fn empty_dir(dir: &Path, keep: &[&str]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if keep.iter().any(|k| entry.file_name() == *k) {
            continue;
        }
        let path = entry.path();
        let result = if entry.file_type().is_ok_and(|t| t.is_dir()) {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        if let Err(e) = result {
            eprintln!("reset: failed to remove {}: {e}", path.display());
        }
    }
}

/// The old process must be gone before its files are removed.
#[cfg(unix)]
fn wait_for_previous_process(requester: Option<u32>) {
    use std::time::Instant;
    let parent = std::os::unix::process::parent_id();
    if requester == Some(parent) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while std::os::unix::process::parent_id() == parent && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    std::thread::sleep(Duration::from_millis(250));
}

#[cfg(not(unix))]
fn wait_for_previous_process(_requester: Option<u32>) {
    std::thread::sleep(Duration::from_millis(1500));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dirs_are_unique_and_named_after_the_app() {
        let dirs = data_dirs("com.example.test");
        assert!(!dirs.is_empty());
        for d in &dirs {
            assert!(d.ends_with("com.example.test"), "stray path: {d:?}");
        }
    }

    #[test]
    fn empty_dir_keeps_only_logs() {
        let root = std::env::temp_dir().join(format!("gcd-reset-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("logs")).unwrap();
        std::fs::create_dir_all(root.join("localstorage")).unwrap();
        std::fs::write(root.join("logs/app.log"), "kept").unwrap();
        std::fs::write(root.join("cookies"), "gone").unwrap();
        empty_dir(&root, KEEP);
        assert!(root.join("logs/app.log").exists());
        assert!(!root.join("cookies").exists());
        assert!(!root.join("localstorage").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}

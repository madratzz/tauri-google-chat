//! Saves downloads to the Downloads folder and notifies when done.

use std::sync::Mutex;

use tauri::{webview::DownloadEvent, AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::util;

/// Path of the download in progress, for the completion notification
/// (macOS doesn't report the final path).
static LAST_DOWNLOAD: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// Saves downloads to the user's Downloads folder without overwriting, and
/// notifies when done. Without a handler, WKWebView cancels every download.
pub(crate) fn handle_download(app: &AppHandle, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            let Ok(dir) = app.path().download_dir() else {
                eprintln!("[gcd] no Downloads folder; download cancelled: {url}");
                return false;
            };
            let name = util::download_file_name(destination.file_name(), &url);
            let path = util::unique_path(&dir, &name, |p| p.exists());
            eprintln!("[gcd] downloading {url} -> {}", path.display());
            *destination = path.clone();
            if let Ok(mut last) = LAST_DOWNLOAD.lock() {
                *last = Some(path);
            }
            true
        }
        DownloadEvent::Finished { url, path, success } => {
            let path = path.or_else(|| LAST_DOWNLOAD.lock().ok().and_then(|mut l| l.take()));
            let name = path
                .as_deref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file".into());
            eprintln!("[gcd] download finished (success={success}): {url}");
            let body = if success {
                format!("Saved {name} to Downloads")
            } else {
                format!("Download of {name} failed")
            };
            let _ = app
                .notification()
                .builder()
                .title("Google Chat")
                .body(body)
                .show();
            true
        }
        _ => true,
    }
}

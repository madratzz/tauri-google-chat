//! Camera and microphone for huddles and voice notes.
//!
//! With no permission handler WebKitGTK refuses `getUserMedia` outright. Grant
//! camera and mic to Google Chat itself only; everything else keeps the
//! webview's default. macOS still shows its own system prompt the first time
//! (usage strings are in `Info.plist`).
//!
//! Adapted from ankurk91/google-chat-tauri (GPL-3.0-only).

use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::{Runtime, Url, Webview};

pub fn answer<R: Runtime>(webview: Webview<R>, kind: PermissionKind) -> PermissionResponse {
    if !matches!(kind, PermissionKind::Camera | PermissionKind::Microphone) {
        return PermissionResponse::Default;
    }
    if should_allow(webview.url().ok().as_ref()) {
        log::info!("media: allowed {kind:?}");
        PermissionResponse::Allow
    } else {
        log::info!("media: refused {kind:?}");
        PermissionResponse::Deny
    }
}

fn should_allow(page: Option<&Url>) -> bool {
    page.is_some_and(|u| u.scheme() == "https" && u.host_str() == Some("chat.google.com"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(u: &str) -> Option<Url> {
        Some(u.parse().unwrap())
    }

    #[test]
    fn only_chat_gets_camera_and_mic() {
        assert!(should_allow(
            page("https://chat.google.com/room/x").as_ref()
        ));
        assert!(!should_allow(page("https://accounts.google.com/").as_ref()));
        assert!(!should_allow(page("https://docs.google.com/").as_ref()));
        assert!(!should_allow(page("http://chat.google.com/").as_ref()));
        assert!(!should_allow(None));
    }
}

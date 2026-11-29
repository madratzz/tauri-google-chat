# Changelog

## Unreleased

Feature work ported from [ankurk91/google-chat-tauri](https://github.com/ankurk91/google-chat-tauri) (GPL-3.0-only). Not yet versioned; assign `X.Y.Z` at release (`Y` bump: backward-compatible features; licence change noted below).

- Licence: the project is now GPL-3.0-only (`LICENSE`), as required by the adapted code.
- New: a desktop notification for each message (sender and text) instead of one "N unread" notice. On Linux, clicking it raises the window and opens the conversation.
- New: camera and microphone work in Chat on Linux (huddles, voice and video messages); granted to `chat.google.com` only.
- New (Linux): spell checking in the message box, with Preferences → Spelling to pick installed dictionaries.
- New: Preferences → Launch at Login (starts hidden in the tray) and Start Hidden in Tray.
- New: File → Sign Out (macOS: app menu), Help → Show Logs and Help → Reset App Data (signs out, resets preferences, restarts).
- New: Edit → Search Chat (Ctrl/Cmd+F) and View → Go to Chat (Alt+Home / Cmd+Shift+H).
- Internal: `lib.rs` split into `src-tauri/src/features/*`; injected scripts moved to `src-tauri/src/inject/*.js`; logging via `tauri-plugin-log`.

## 1.4.29915434 — 2026-11-17T14:34:00Z

Patch release. UTC-minute identifier `29915434`; Windows MSI version `1.4.456.31018`. Fixes only.

- Fix: the default "Match System" Dock/taskbar icon showed a blank white bubble. The bar-white and bar-dark icons are re-rendered from `google-chat-2026-square.svg`, recolouring only the back bar so the front bubble and smile stay intact.

## 1.4.29915320 — 2026-11-17T12:40:00Z

Patch release. UTC-minute identifier `29915320`; Windows MSI version `1.4.456.30904`. Fixes only; no feature or breaking change.

- Fix: attaching files only allowed one file at a time. File pickers in the main window now allow selecting several files.
- Fix: some previews (e.g. rendered documents) hid the peek's Close toolbar, leaving no way to close them. The toolbar now attaches to `<html>` and re-injects itself, Escape in a peek always closes it, and Window → Close (Cmd/Ctrl+W) closes an open preview natively before closing a window.

## 1.4.29914238 — 2026-11-16T18:38:00Z

Feature release. UTC-minute identifier `29914238`; Windows MSI version `1.4.456.29822`. Minor (`Y`) bump: it adds a backward-compatible default icon behaviour and new icon artwork; no breaking change.

- Fix: opening some attachments ("Open in new tab") showed a blank white overlay that could not be closed (carried from `1.3.29913701`).
- Change: the app icon now follows the system theme by default: white on dark, black on light. The taskbar/window icon, the macOS Dock icon, and the tray icon all use it, and update when the theme changes. The tray icon was previously always the color artwork. View → App Icon adds a "Match System" option; Color, Dark, and White are unchanged. A saved explicit choice is kept.
- Change: the default "Match System" icon uses the 2026 Google Chat artwork in full colour, with only its top bar black (light theme) or white (dark theme). Dark and White are regenerated from the 2026 artwork with Dock-sized padding, so they are no longer oversized.

## 1.3.29913701 — 2026-11-16T09:41:41Z

Patch release. UTC-minute identifier `29913701`; Windows MSI version `1.3.456.29285`.

- Fix: opening some attachments ("Open in new tab") showed a blank white overlay that could not be closed. Script-driven `about:blank` popups are now ignored instead of opened as an empty peek; a peek whose link turns into a download closes itself; the peek's Close toolbar is re-injected on every page load; and Escape or a click anywhere on the main window now always closes an open peek.

## 1.3.29907877 — 2026-11-12T08:37:01Z

Patch release. UTC-minute identifier `29907877`; Windows MSI version `1.3.456.23461`.

- Fix (macOS): microphone and camera still unavailable (empty device list, no permission prompt). The app is signed with the hardened runtime, which requires the `com.apple.security.device.audio-input` and `com.apple.security.device.camera` entitlements; they were missing. Added `src-tauri/Entitlements.plist` and `bundle.macOS.entitlements`.

## 1.3.29907752 — 2026-11-12T06:32:44Z

Patch release. UTC-minute identifier `29907752`; Windows MSI version `1.3.456.23336`.

- Fix (macOS): voice/video message recording and calls spun forever. The app bundle had no `NSCameraUsageDescription` / `NSMicrophoneUsageDescription`, so macOS silently blocked camera and microphone access. Added `src-tauri/Info.plist` (merged into the bundle by Tauri); macOS now asks for permission on first use.

## 1.3.29905200 — 2026-11-10T12:00:43Z

Patch release. UTC-minute identifier `29905200`; Windows MSI version `1.3.456.20784`.

- Fix: clicking Download in Chat's file viewer got stuck. With no download handler, WKWebView cancels every download. All webviews now save downloads to the Downloads folder (unique name, sanitised) and show a notification on completion.

## 1.3.29905158 — 2026-11-10T11:18:44Z

Patch release. UTC-minute identifier `29905158`; Windows MSI version `1.3.456.20742`.

- Fix: dragging files into Google Chat (attachments) did nothing. Tauri's native file-drop handler intercepted the drop before the page saw it; it is now disabled on the main, peek and pop-out webviews.

## 1.3.29904943 — 2026-11-10T07:43:45Z

Minor release (backward-compatible feature; minor `2` → `3`). UTC-minute identifier `29904943`; Windows MSI version `1.3.456.20527`.

- New: View → Title Bar → Match System / Light / Dark. The native title bar follows the OS appearance and cannot see Google Chat's in-page theme, so users of Chat's dark theme on a light system can now make it dark. The choice is saved in `settings.json`.

## 1.2.29904922 — 2026-11-10T07:22:32Z

Patch release. UTC-minute identifier `29904922`; Windows MSI version `1.2.456.20506`.

- Fix: sign-in on macOS. When signed out, `chat.google.com` redirects to the Google Workspace marketing page, whose **Sign in** button does nothing in an embedded webview (diagnostic logs showed no navigation or new-window request on click). The app now detects that page and opens Google's sign-in for Chat directly, at most once a minute to avoid redirect loops.

## 1.2.29904373 — 2026-11-09T22:13:05Z

Patch release. UTC-minute identifier `29904373`; Windows MSI version `1.2.456.19957`.

- Fix (macOS sign-in, second attempt): Google sign-in links that open a new window now load in the main window instead of the peek overlay, and the peek overlay is created outside the new-window callback (creating a webview inside it is unsafe on macOS).
- Diagnostics: the app logs new-window requests, page loads and links sent to the browser to stderr (run the app binary from Terminal to see them), and right-click → Inspect Element is enabled.

## 1.2.29904303 — 2026-11-09T21:03:24Z

Patch release (minor stays `2`). UTC-minute identifier `29904303`; Windows MSI version `1.2.456.19887`.

- Fix: pressing **Sign in** did nothing on macOS. The 1.2 link allowlist ran on every navigation, and on macOS (WKWebView) that includes iframes and `javascript:` links, so Google sign-in was cancelled. The link policy now applies only to new-window requests; in-page navigation is never filtered.
- Country Google domains (e.g. `google.co.uk`, `accounts.google.com.pk`) are treated as in-app hosts.

## 1.2.29902849 — 2026-11-08T20:49:24Z

Minor release (backward-compatible features; minor `1` → `2`). UTC-minute identifier `29902849`; Windows MSI version `1.2.456.18433`.

- Speed: release profile with LTO, `codegen-units = 1`, `opt-level = "s"`, `panic = "abort"`, stripped binaries. Peek toolbar is injected once as an initialization script (no repeated `eval`, no `backdrop-filter`), and peek repositioning is debounced during resizes.
- Security: navigation allowlist on every webview — non-Google links open in the system browser instead of taking over the app window.
- Responsive UI: minimum window size lowered to 600×400 (child windows 480×360); window size/position persisted via `tauri-plugin-window-state`; peek overlay clamps to a usable minimum and follows DPI changes.
- UX: system tray with hide-on-close, unread badge + tray tooltip + native notifications, persisted zoom (`Ctrl/Cmd` `=`/`-`/`0`), persisted icon choice, offline Retry banner, Esc closes peek, single-instance focus, proper macOS app and Window menus, Back/Forward on `Alt+Left/Right` outside macOS.
- Robustness: removed panicking `unwrap()`s on the peek path, peek URL state is cleared on close/expand, the WebView2 close workaround is Windows-only, short window labels.
- Build/CI: new PR CI (fmt, clippy, tests on 3 OSes); unit tests for URL policy, titles, unread parsing, peek geometry and zoom; `workflow_dispatch` releases no longer use the branch name as a version; macOS dock icon code migrated from deprecated `cocoa`/`objc` to `objc2`; Tauri CLI pinned; `rust-version` raised to 1.80.

## 1.1.29823045 — 2026-09-14T10:45:22Z

Fix release: retains the 2026 Google Chat icon update and supplies the Windows MSI-specific version `1.1.455.4165`. The app version's UTC-minute identifier is `29823045`; the MSI form maps that value to two 16-bit fields (`floor(Z / 65536)` and `Z % 65536`) to satisfy WiX's numeric limits while preserving version ordering.

## 1.1.29823022 — 2026-09-14T10:22:28Z

Minor release: replaces the application icon with Google's 2026 Google Chat artwork and regenerates the platform icon variants. The major version remains `1`; the minor version increases from `0` to `1` for this backward-compatible user-facing update. The UTC-minute build identifier is `29823022`.

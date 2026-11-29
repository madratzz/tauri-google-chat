//! Tiny persisted preferences (icon, zoom, title bar, spelling, start hidden) stored as JSON in the app config dir.

use std::{fs, path::PathBuf, sync::Mutex};

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::util::clamp_zoom;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// "system" (black or white by theme), "color", "dark" or "white".
    pub icon: String,
    pub zoom: f64,
    /// "system", "light" or "dark".
    pub title_bar: String,
    /// Linux only: spell checking in the message box.
    pub spellcheck: bool,
    /// Linux only: chosen dictionaries; `None` means the system languages.
    pub spell_languages: Option<Vec<String>>,
    /// Start in the tray rather than opening the window.
    pub start_hidden: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            icon: "system".into(),
            zoom: 1.0,
            title_bar: "system".into(),
            spellcheck: true,
            spell_languages: None,
            start_hidden: false,
        }
    }
}

pub struct SettingsState(pub Mutex<Settings>);

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join("settings.json"))
}

/// Returns a copy of the current settings without touching the disk.
pub fn get(app: &AppHandle) -> Settings {
    match app.state::<SettingsState>().0.lock() {
        Ok(s) => s.clone(),
        Err(_) => Settings::default(),
    }
}

pub fn load(app: &AppHandle) -> Settings {
    let mut s = Settings::default();
    let Some(v) = path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return s;
    };
    if let Some(icon) = v.get("icon").and_then(Value::as_str) {
        if matches!(icon, "system" | "color" | "dark" | "white") {
            s.icon = icon.into();
        }
    }
    if let Some(t) = v.get("title_bar").and_then(Value::as_str) {
        if matches!(t, "system" | "light" | "dark") {
            s.title_bar = t.into();
        }
    }
    if let Some(z) = v.get("zoom").and_then(Value::as_f64) {
        s.zoom = clamp_zoom(z);
    }
    if let Some(b) = v.get("spellcheck").and_then(Value::as_bool) {
        s.spellcheck = b;
    }
    if let Some(list) = v.get("spell_languages").and_then(Value::as_array) {
        let tags: Vec<String> = list
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        if !tags.is_empty() {
            s.spell_languages = Some(tags);
        }
    }
    if let Some(b) = v.get("start_hidden").and_then(Value::as_bool) {
        s.start_hidden = b;
    }
    s
}

/// Applies `f` to the stored settings and writes them to disk (best effort).
pub fn update(app: &AppHandle, f: impl FnOnce(&mut Settings)) -> Settings {
    let state = app.state::<SettingsState>();
    let snapshot = match state.0.lock() {
        Ok(mut s) => {
            f(&mut s);
            s.clone()
        }
        Err(_) => return Settings::default(),
    };
    if let Some(p) = path(app) {
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let body = json!({
            "icon": snapshot.icon,
            "zoom": snapshot.zoom,
            "title_bar": snapshot.title_bar,
            "spellcheck": snapshot.spellcheck,
            "spell_languages": snapshot.spell_languages,
            "start_hidden": snapshot.start_hidden,
        });
        if let Err(e) = fs::write(&p, body.to_string()) {
            eprintln!("failed to save settings: {e}");
        }
    }
    snapshot
}

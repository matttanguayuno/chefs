//! What survives a restart: theme, the notifications switch and the search history, as JSON
//! in the user's configuration folder (`LADLE_CONFIG_DIR` overrides it, for tests and shots).

use crate::theme::ThemeChoice;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub notifications: bool,
    pub history: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: ThemeChoice::System, notifications: true, history: Vec::new() }
    }
}

fn file() -> Option<PathBuf> {
    let dir = match std::env::var_os("LADLE_CONFIG_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => match std::env::var_os("XDG_CONFIG_HOME") {
            Some(dir) => PathBuf::from(dir).join("ladle"),
            None => {
                let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
                if cfg!(target_os = "macos") {
                    PathBuf::from(home).join("Library/Application Support/Ladle")
                } else if cfg!(windows) {
                    PathBuf::from(std::env::var_os("APPDATA").unwrap_or(home)).join("Ladle")
                } else {
                    PathBuf::from(home).join(".config/ladle")
                }
            }
        },
    };
    Some(dir.join("settings.json"))
}

/// The saved settings, or the defaults when there are none or they do not parse.
pub fn load() -> Settings {
    file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Saves the settings; a failure to write is reported and otherwise ignored.
pub fn save(settings: &Settings) {
    if cfg!(test) {
        return;
    }
    let Some(f) = file() else { return };
    if let Some(dir) = f.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = serde_json::to_string_pretty(settings).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&f, t).map_err(|e| e.to_string())) {
        eprintln!("could not save settings to {}: {e}", f.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_defaults() {
        let s: Settings = serde_json::from_str(r#"{"theme":"Dark"}"#).unwrap();
        assert_eq!(s.theme, ThemeChoice::Dark);
        assert!(s.notifications);
        assert!(s.history.is_empty());
    }

    #[test]
    fn round_trip() {
        let s = Settings { theme: ThemeChoice::Light, notifications: false, history: vec!["soup".into()] };
        let t = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&t).unwrap(), s);
    }
}

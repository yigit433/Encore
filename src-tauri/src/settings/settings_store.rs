use std::{fs, path::Path, sync::Mutex};

use serde::Deserialize;

/// User preferences. Missing fields fall back to their defaults.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub notifications: bool,
    pub discord_presence: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            notifications: true,
            discord_presence: true,
        }
    }
}

/// Holds the user preferences.
pub trait ISettingsStore: Send + Sync {
    fn get(&self) -> Settings;
}

/// Keeps the preferences in a JSON file.
pub struct SettingsStore {
    settings: Mutex<Settings>,
}

impl SettingsStore {
    /// Reads the file, starting from the defaults if it is missing or invalid.
    pub fn load(path: &Path) -> Self {
        let settings = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            settings: Mutex::new(settings),
        }
    }
}

impl ISettingsStore for SettingsStore {
    fn get(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }
}

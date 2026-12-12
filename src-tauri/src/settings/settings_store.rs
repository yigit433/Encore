use std::{fs, io, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};

/// User preferences. Missing fields fall back to their defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub notifications: bool,
    pub discord_presence: bool,
    /// Keep running in the tray when the main window is closed.
    pub close_to_tray: bool,
    pub launch_at_startup: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            notifications: true,
            discord_presence: true,
            close_to_tray: true,
            launch_at_startup: false,
        }
    }
}

/// Holds the user preferences.
pub trait ISettingsStore: Send + Sync {
    fn get(&self) -> Settings;
    fn set(&self, settings: Settings) -> io::Result<()>;
}

/// Keeps the preferences in a JSON file.
pub struct SettingsStore {
    path: PathBuf,
    settings: Mutex<Settings>,
}

impl SettingsStore {
    /// Reads the file, starting from the defaults if it is missing or invalid.
    pub fn load(path: PathBuf) -> Self {
        let settings = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            settings: Mutex::new(settings),
        }
    }
}

impl ISettingsStore for SettingsStore {
    fn get(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    fn set(&self, settings: Settings) -> io::Result<()> {
        let mut current = self.settings.lock().unwrap();
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(&self.path, serde_json::to_vec_pretty(&settings)?)?;
        *current = settings;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_reload() {
        let directory = std::env::temp_dir().join(format!("encore-test-{}", std::process::id()));
        let path = directory.join("settings.json");
        let settings = Settings {
            notifications: false,
            ..Settings::default()
        };

        let store = SettingsStore::load(path.clone());
        assert_eq!(store.get(), Settings::default());
        store.set(settings.clone()).unwrap();
        assert_eq!(SettingsStore::load(path).get(), settings);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn fills_missing_fields_with_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"notifications":false}"#).unwrap();
        assert!(!settings.notifications);
        assert!(settings.close_to_tray);
    }
}

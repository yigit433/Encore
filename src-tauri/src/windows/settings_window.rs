use tauri::AppHandle;

use super::page_window::PageWindow;

pub const SETTINGS_WINDOW_LABEL: &str = "settings";

/// The window where the user changes preferences.
pub trait ISettingsWindow {
    /// Opens the window, or focuses it if it is already open.
    fn open(&self);
}

pub struct SettingsWindow {
    app: AppHandle,
}

impl SettingsWindow {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl ISettingsWindow for SettingsWindow {
    fn open(&self) {
        PageWindow {
            label: SETTINGS_WINDOW_LABEL,
            title: "Encore Settings",
            size: (460.0, 430.0),
            title_visible: true,
        }
        .open(self.app.clone());
    }
}

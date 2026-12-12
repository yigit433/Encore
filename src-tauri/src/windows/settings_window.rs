use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, async_runtime};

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

    fn show(app: &AppHandle) -> tauri::Result<()> {
        if let Some(window) = app.get_webview_window(SETTINGS_WINDOW_LABEL) {
            window.unminimize()?;
            return window.set_focus();
        }
        WebviewWindowBuilder::new(app, SETTINGS_WINDOW_LABEL, WebviewUrl::default())
            .title("Encore Settings")
            .inner_size(460.0, 430.0)
            .resizable(false)
            .maximizable(false)
            .build()?;
        Ok(())
    }
}

impl ISettingsWindow for SettingsWindow {
    fn open(&self) {
        let app = self.app.clone();
        // Creating a window inside an event handler deadlocks on Windows.
        async_runtime::spawn(async move {
            if let Err(error) = Self::show(&app) {
                eprintln!("failed to open the settings window: {error}");
            }
        });
    }
}

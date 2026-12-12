use std::sync::Arc;

use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use super::{ISettingsStore, Settings};
use crate::media::IMediaController;

#[tauri::command]
pub fn get_settings(app: AppHandle, store: State<'_, Arc<dyn ISettingsStore>>) -> Settings {
    let mut settings = store.get();
    // The system has the final say, as the user can also change it there.
    if let Ok(enabled) = app.autolaunch().is_enabled() {
        settings.launch_at_startup = enabled;
    }
    settings
}

#[tauri::command]
pub fn update_settings(
    settings: Settings,
    app: AppHandle,
    store: State<'_, Arc<dyn ISettingsStore>>,
    media: State<'_, Arc<dyn IMediaController>>,
) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    let enabled = autolaunch.is_enabled().map_err(|e| e.to_string())?;
    if settings.launch_at_startup != enabled {
        if settings.launch_at_startup {
            autolaunch.enable()
        } else {
            autolaunch.disable()
        }
        .map_err(|e| e.to_string())?;
    }

    store.set(settings).map_err(|e| e.to_string())?;
    // Lets the listeners apply the new settings to the current track.
    media.refresh();
    Ok(())
}

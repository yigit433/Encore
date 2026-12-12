mod discord;
mod media;
#[cfg(target_os = "macos")]
mod menu;
mod notifications;
mod settings;
mod tray;
mod updates;
mod windows;

use std::sync::Arc;

use discord::DiscordPresence;
use media::{IMediaController, MediaController};
use notifications::{Notifier, TrackChangeListener};
use settings::{ISettingsStore, SettingsStore};
use tauri::{App, AppHandle, Manager, RunEvent};
use tray::{ITrayController, TrayController};
use updates::{IUpdateChecker, UpdateChecker};
use windows::{IMainWindow, IWindowState, MainWindow, WindowState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(WindowState.plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            // Its click handler would also run in the YouTube Music page.
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("Encore")
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            media::commands::report_playback,
            settings::commands::get_settings,
            settings::commands::update_settings,
        ])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(on_run_event);
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle();
    let media: Arc<dyn IMediaController> = Arc::new(MediaController::new(handle.clone()));
    app.manage(media.clone());

    let settings_path = app.path().app_config_dir()?.join("settings.json");
    let settings: Arc<dyn ISettingsStore> = Arc::new(SettingsStore::load(settings_path));
    app.manage(settings.clone());

    let notifier = Arc::new(Notifier::new(handle.clone()));
    media.subscribe(Arc::new(TrackChangeListener::new(
        notifier,
        settings.clone(),
    )));
    if let Some(discord) = DiscordPresence::new(settings) {
        media.subscribe(Arc::new(discord));
    }

    #[cfg(target_os = "macos")]
    menu::IAppMenu::create(&menu::AppMenu::new(handle.clone()))?;
    TrayController::new(handle.clone(), media).create()?;
    MainWindow::new(handle.clone()).create()?;

    if !tauri::is_dev() {
        UpdateChecker::new(handle.clone()).check();
    }
    Ok(())
}

#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn on_run_event(app: &AppHandle, event: RunEvent) {
    // Clicking the Dock icon brings a hidden window back.
    #[cfg(target_os = "macos")]
    if let RunEvent::Reopen { .. } = event
        && let Err(error) = MainWindow::new(app.clone()).show()
    {
        eprintln!("failed to show the main window: {error}");
    }
}

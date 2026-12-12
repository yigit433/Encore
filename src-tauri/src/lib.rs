mod media;
mod tray;
mod windows;

use std::sync::Arc;

use media::{IMediaController, MediaController};
use tauri::{App, AppHandle, Manager, RunEvent};
use tray::{ITrayController, TrayController};
use windows::{IMainWindow, IWindowState, MainWindow, WindowState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(WindowState.plugin())
        .invoke_handler(tauri::generate_handler![media::commands::report_playback])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(on_run_event);
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle();
    let media: Arc<dyn IMediaController> = Arc::new(MediaController::new(handle.clone()));
    app.manage(media.clone());

    TrayController::new(handle.clone(), media).create()?;
    MainWindow::new(handle.clone()).create()?;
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

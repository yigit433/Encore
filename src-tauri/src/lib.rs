mod media;
mod windows;

use std::sync::Arc;

use media::{IMediaController, MediaController};
use windows::{IMainWindow, IWindowState, MainWindow, WindowState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let media: Arc<dyn IMediaController> = Arc::new(MediaController::default());

    tauri::Builder::default()
        .plugin(WindowState.plugin())
        .manage(media)
        .invoke_handler(tauri::generate_handler![media::commands::report_playback])
        .setup(|app| {
            MainWindow::new(app.handle().clone()).create()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

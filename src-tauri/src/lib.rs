mod windows;

use windows::{IMainWindow, IWindowState, MainWindow, WindowState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(WindowState.plugin())
        .setup(|app| {
            MainWindow::new(app.handle().clone()).create()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

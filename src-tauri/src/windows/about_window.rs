use tauri::AppHandle;

use super::page_window::PageWindow;

pub const ABOUT_WINDOW_LABEL: &str = "about";

/// The window with the version, the author and the project's links.
pub trait IAboutWindow {
    /// Opens the window, or focuses it if it is already open.
    fn open(&self);
}

pub struct AboutWindow {
    app: AppHandle,
}

impl AboutWindow {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl IAboutWindow for AboutWindow {
    fn open(&self) {
        PageWindow {
            label: ABOUT_WINDOW_LABEL,
            title: "About Encore",
            size: (360.0, 376.0),
            title_visible: false,
        }
        .open(self.app.clone());
    }
}

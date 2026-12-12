use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, async_runtime};

/// A small fixed-size window that shows one of the app's own pages. The page
/// picks its content by the window's label.
#[derive(Clone, Copy)]
pub struct PageWindow {
    pub label: &'static str,
    pub title: &'static str,
    pub size: (f64, f64),
    /// Shows the title in the title bar (macOS only).
    pub title_visible: bool,
}

impl PageWindow {
    /// Opens the window, or focuses it if it is already open.
    pub fn open(self, app: AppHandle) {
        // Creating a window inside an event handler deadlocks on Windows.
        async_runtime::spawn(async move {
            if let Err(error) = self.show(&app) {
                eprintln!("failed to open the {} window: {error}", self.label);
            }
        });
    }

    fn show(self, app: &AppHandle) -> tauri::Result<()> {
        if let Some(window) = app.get_webview_window(self.label) {
            window.unminimize()?;
            return window.set_focus();
        }
        let builder = WebviewWindowBuilder::new(app, self.label, WebviewUrl::default())
            .title(self.title)
            .inner_size(self.size.0, self.size.1)
            .resizable(false)
            .maximizable(false);
        #[cfg(target_os = "macos")]
        let builder = builder.hidden_title(!self.title_visible);
        builder.build()?;
        Ok(())
    }
}

use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    utils::config::BackgroundThrottlingPolicy, window::Color,
};

use crate::{media::BRIDGE_SCRIPT, settings::ISettingsStore};
use std::sync::Arc;

pub const MAIN_WINDOW_LABEL: &str = "main";
/// Local page that shows the loading screen and moves on to YouTube Music.
const LOADING_PAGE: &str = "loading.html";
const SPLASH_SCRIPT: &str = include_str!("splash.js");
/// Background of the loading screen and YouTube Music, so the window never flashes white.
const BACKGROUND: Color = Color(0x03, 0x03, 0x03, 0xFF);

/// WKWebView's default user agent lacks the `Version/… Safari/…` suffix, which
/// makes Google reject sign-in and YouTube Music report an unsupported browser.
#[cfg(target_os = "macos")]
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";

/// The window that hosts YouTube Music.
pub trait IMainWindow {
    fn create(&self) -> tauri::Result<()>;
    /// Brings the window back from the tray.
    fn show(&self) -> tauri::Result<()>;
}

pub struct MainWindow {
    app: AppHandle,
}

impl MainWindow {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl IMainWindow for MainWindow {
    /// Cookies and site data live in the platform webview's default on-disk
    /// store, so the session survives restarts.
    fn create(&self) -> tauri::Result<()> {
        let url = WebviewUrl::App(LOADING_PAGE.into());
        let builder = WebviewWindowBuilder::new(&self.app, MAIN_WINDOW_LABEL, url)
            .title("Encore")
            .inner_size(1200.0, 800.0)
            .background_color(BACKGROUND)
            // Keeps music playing while the window is hidden in the tray.
            .background_throttling(BackgroundThrottlingPolicy::Disabled)
            .initialization_script(SPLASH_SCRIPT)
            .initialization_script(BRIDGE_SCRIPT);

        #[cfg(target_os = "macos")]
        let builder = builder.user_agent(USER_AGENT);

        let window = builder.build()?;
        let closing = window.clone();
        window.on_window_event(move |event| {
            let WindowEvent::CloseRequested { api, .. } = event else {
                return;
            };
            let settings = closing.state::<Arc<dyn ISettingsStore>>().get();
            if settings.close_to_tray && closing.hide().is_ok() {
                api.prevent_close();
            } else {
                // The settings window must not keep the app alive on its own.
                closing.app_handle().exit(0);
            }
        });
        Ok(())
    }

    fn show(&self) -> tauri::Result<()> {
        if let Some(window) = self.app.get_webview_window(MAIN_WINDOW_LABEL) {
            window.show()?;
            window.unminimize()?;
            window.set_focus()?;
        }
        Ok(())
    }
}

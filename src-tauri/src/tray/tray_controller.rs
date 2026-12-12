use std::sync::Arc;

use tauri::{
    AppHandle,
    menu::{MenuBuilder, MenuEvent, MenuItem},
    tray::TrayIconBuilder,
};

use crate::{
    media::{IMediaController, PlayerCommand},
    windows::{
        AboutWindow, IAboutWindow, IMainWindow, ISettingsWindow, MainWindow, SettingsWindow,
    },
};

const PLAY_PAUSE: &str = "play_pause";
const NEXT: &str = "next";
const PREVIOUS: &str = "previous";
const SHOW: &str = "show";
const SETTINGS: &str = "settings";
const ABOUT: &str = "about";
const QUIT: &str = "quit";

/// The system tray icon and its menu.
pub trait ITrayController {
    fn create(&self) -> tauri::Result<()>;
}

pub struct TrayController {
    app: AppHandle,
    media: Arc<dyn IMediaController>,
}

impl TrayController {
    pub fn new(app: AppHandle, media: Arc<dyn IMediaController>) -> Self {
        Self { app, media }
    }

    fn on_menu_event(app: &AppHandle, media: &dyn IMediaController, event: &MenuEvent) {
        let result = match event.id().as_ref() {
            PLAY_PAUSE => media.send(PlayerCommand::PlayPause),
            NEXT => media.send(PlayerCommand::Next),
            PREVIOUS => media.send(PlayerCommand::Previous),
            SHOW => MainWindow::new(app.clone()).show(),
            SETTINGS => {
                SettingsWindow::new(app.clone()).open();
                Ok(())
            }
            ABOUT => {
                AboutWindow::new(app.clone()).open();
                Ok(())
            }
            QUIT => {
                app.exit(0);
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(error) = result {
            eprintln!("tray action failed: {error}");
        }
    }
}

impl ITrayController for TrayController {
    fn create(&self) -> tauri::Result<()> {
        let item =
            |id: &str, text: &str| MenuItem::with_id(&self.app, id, text, true, None::<&str>);
        let menu = MenuBuilder::new(&self.app)
            .item(&item(PLAY_PAUSE, "Play/Pause")?)
            .item(&item(NEXT, "Next")?)
            .item(&item(PREVIOUS, "Previous")?)
            .separator()
            .item(&item(SHOW, "Show Encore")?)
            .item(&item(SETTINGS, "Settings…")?)
            .item(&item(ABOUT, "About Encore")?)
            .item(&item(QUIT, "Quit")?)
            .build()?;

        let media = self.media.clone();
        let mut tray = TrayIconBuilder::new()
            .tooltip("Encore")
            .menu(&menu)
            .on_menu_event(move |app, event| Self::on_menu_event(app, &*media, &event));
        // The macOS menu bar expects a monochrome icon that it can tint.
        #[cfg(target_os = "macos")]
        {
            tray = tray.icon_templated(tauri::include_image!("icons/tray.png"));
        }
        #[cfg(not(target_os = "macos"))]
        if let Some(icon) = self.app.default_window_icon() {
            tray = tray.icon(icon.clone());
        }
        tray.build(&self.app)?;
        Ok(())
    }
}

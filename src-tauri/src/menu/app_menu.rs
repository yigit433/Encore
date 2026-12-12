use tauri::{
    AppHandle,
    menu::{Menu, MenuItem, MenuItemKind, PredefinedMenuItem},
};

use crate::windows::{AboutWindow, IAboutWindow, ISettingsWindow, SettingsWindow};

// These differ from the tray's ids, because menu events reach every handler.
const ABOUT: &str = "app_about";
const SETTINGS: &str = "app_settings";

/// The macOS menu bar.
pub trait IAppMenu {
    fn create(&self) -> tauri::Result<()>;
}

pub struct AppMenu {
    app: AppHandle,
}

impl AppMenu {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl IAppMenu for AppMenu {
    /// Tauri's default menu, with our own About window and a Settings item.
    fn create(&self) -> tauri::Result<()> {
        let app = &self.app;
        let menu = Menu::default(app)?;
        if let Some(MenuItemKind::Submenu(encore)) = menu.items()?.first() {
            let about = MenuItem::with_id(app, ABOUT, "About Encore", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let settings =
                MenuItem::with_id(app, SETTINGS, "Settings…", true, Some("CmdOrCtrl+,"))?;
            // The first item is the default About.
            encore.remove_at(0)?;
            encore.insert_items(&[&about, &separator, &settings], 0)?;
        }
        app.set_menu(menu)?;
        app.on_menu_event(|app, event| match event.id().as_ref() {
            ABOUT => AboutWindow::new(app.clone()).open(),
            SETTINGS => SettingsWindow::new(app.clone()).open(),
            _ => {}
        });
        Ok(())
    }
}

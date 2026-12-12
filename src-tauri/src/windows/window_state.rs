use tauri::{Runtime, plugin::TauriPlugin};
use tauri_plugin_window_state::{Builder, StateFlags};

use super::{about_window::ABOUT_WINDOW_LABEL, settings_window::SETTINGS_WINDOW_LABEL};

/// Persists the main window's geometry between launches.
pub trait IWindowState {
    fn plugin<R: Runtime>(&self) -> TauriPlugin<R>;
}

pub struct WindowState;

impl WindowState {
    /// Visibility is left out so the window never starts hidden.
    fn flags() -> StateFlags {
        StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED
    }
}

impl IWindowState for WindowState {
    fn plugin<R: Runtime>(&self) -> TauriPlugin<R> {
        Builder::default()
            .with_state_flags(Self::flags())
            .with_denylist(&[SETTINGS_WINDOW_LABEL, ABOUT_WINDOW_LABEL])
            .build()
    }
}

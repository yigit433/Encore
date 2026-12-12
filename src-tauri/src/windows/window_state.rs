use tauri::{Runtime, plugin::TauriPlugin};
use tauri_plugin_window_state::{Builder, StateFlags};

/// Persists window geometry between launches.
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
        Builder::default().with_state_flags(Self::flags()).build()
    }
}

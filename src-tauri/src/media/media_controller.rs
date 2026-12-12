use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use super::{Playback, PlayerCommand};
use crate::windows::MAIN_WINDOW_LABEL;

/// Tracks and controls what the YouTube Music page is playing.
pub trait IMediaController: Send + Sync {
    fn playback(&self) -> Playback;
    fn update(&self, playback: Playback);
    fn send(&self, command: PlayerCommand) -> tauri::Result<()>;
}

pub struct MediaController {
    app: AppHandle,
    playback: Mutex<Playback>,
}

impl MediaController {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            playback: Mutex::default(),
        }
    }
}

impl IMediaController for MediaController {
    fn playback(&self) -> Playback {
        self.playback.lock().unwrap().clone()
    }

    fn update(&self, playback: Playback) {
        *self.playback.lock().unwrap() = playback;
    }

    fn send(&self, command: PlayerCommand) -> tauri::Result<()> {
        match self.app.get_webview_window(MAIN_WINDOW_LABEL) {
            Some(window) => window.eval(command.script()),
            None => Ok(()),
        }
    }
}

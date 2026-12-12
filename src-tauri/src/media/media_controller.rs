use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager};

use super::{Playback, PlayerCommand};
use crate::windows::MAIN_WINDOW_LABEL;

/// Reacts to playback changes. Runs on the main thread, so it must not block.
pub trait IPlaybackListener: Send + Sync {
    fn on_playback(&self, playback: &Playback);
}

/// Tracks and controls what the YouTube Music page is playing.
pub trait IMediaController: Send + Sync {
    fn playback(&self) -> Playback;
    fn update(&self, playback: Playback);
    fn subscribe(&self, listener: Arc<dyn IPlaybackListener>);
    fn send(&self, command: PlayerCommand) -> tauri::Result<()>;
}

pub struct MediaController {
    app: AppHandle,
    playback: Mutex<Playback>,
    listeners: Mutex<Vec<Arc<dyn IPlaybackListener>>>,
}

impl MediaController {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            playback: Mutex::default(),
            listeners: Mutex::default(),
        }
    }
}

impl IMediaController for MediaController {
    fn playback(&self) -> Playback {
        self.playback.lock().unwrap().clone()
    }

    fn update(&self, playback: Playback) {
        *self.playback.lock().unwrap() = playback.clone();
        for listener in self.listeners.lock().unwrap().iter() {
            listener.on_playback(&playback);
        }
    }

    fn subscribe(&self, listener: Arc<dyn IPlaybackListener>) {
        self.listeners.lock().unwrap().push(listener);
    }

    fn send(&self, command: PlayerCommand) -> tauri::Result<()> {
        match self.app.get_webview_window(MAIN_WINDOW_LABEL) {
            Some(window) => window.eval(command.script()),
            None => Ok(()),
        }
    }
}

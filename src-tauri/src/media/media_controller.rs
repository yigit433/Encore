use std::sync::Mutex;

use super::Playback;

/// Tracks what the YouTube Music page is playing.
pub trait IMediaController: Send + Sync {
    fn playback(&self) -> Playback;
    fn update(&self, playback: Playback);
}

#[derive(Default)]
pub struct MediaController {
    playback: Mutex<Playback>,
}

impl IMediaController for MediaController {
    fn playback(&self) -> Playback {
        self.playback.lock().unwrap().clone()
    }

    fn update(&self, playback: Playback) {
        *self.playback.lock().unwrap() = playback;
    }
}

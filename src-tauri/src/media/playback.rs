use std::time::SystemTime;

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Cover image URL.
    pub artwork: Option<String>,
    /// Length in seconds, once the player knows it.
    pub duration: Option<f64>,
}

impl Track {
    /// Whether both describe the same song, ignoring details that load late.
    pub fn is_same_song(&self, other: &Track) -> bool {
        self.title == other.title && self.artist == other.artist
    }
}

/// A snapshot of the player, as reported by the page.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Playback {
    /// `None` when nothing is loaded or an ad is playing.
    pub track: Option<Track>,
    pub playing: bool,
    /// Seconds into the track when the snapshot was taken.
    pub position: f64,
    /// When the snapshot was taken.
    #[serde(skip, default = "SystemTime::now")]
    pub reported_at: SystemTime,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            track: None,
            playing: false,
            position: 0.0,
            reported_at: SystemTime::now(),
        }
    }
}

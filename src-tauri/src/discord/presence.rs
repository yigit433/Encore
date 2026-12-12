use std::time::{Duration, SystemTime, UNIX_EPOCH};

use discord_rich_presence::activity::{
    Activity, ActivityType, Assets, StatusDisplayType, Timestamps,
};

use crate::media::{Playback, Track};

/// Limits that Discord puts on activity fields.
const MIN_TEXT_LENGTH: usize = 2;
const MAX_TEXT_LENGTH: usize = 128;
const MAX_IMAGE_URL_LENGTH: usize = 256;

/// What to show on the user's Discord profile.
#[derive(Clone, Debug, PartialEq)]
pub struct Presence {
    track: Track,
    /// When the track would have started had it played without pauses.
    started_at: Duration,
}

impl Presence {
    /// Returns `None` when nothing is playing.
    pub fn from_playback(playback: &Playback, now: SystemTime) -> Option<Self> {
        let track = playback.track.clone().filter(|_| playback.playing)?;
        let position = Duration::try_from_secs_f64(playback.position).unwrap_or_default();
        let started_at = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .saturating_sub(position);
        Some(Self { track, started_at })
    }

    pub fn activity(&self) -> Activity<'_> {
        let mut assets = Assets::new();
        if let Some(artwork) = &self.track.artwork
            && artwork.len() <= MAX_IMAGE_URL_LENGTH
        {
            assets = assets.large_image(artwork);
        }
        if !self.track.album.is_empty() {
            assets = assets.large_text(Self::fit(&self.track.album));
        }

        let started_at = self.started_at.as_millis() as i64;
        let mut timestamps = Timestamps::new().start(started_at);
        if let Some(duration) = self.track.duration {
            timestamps = timestamps.end(started_at + (duration * 1000.0) as i64);
        }

        let mut activity = Activity::new()
            .activity_type(ActivityType::Listening)
            .status_display_type(StatusDisplayType::Details)
            .details(Self::fit(&self.track.title))
            .assets(assets)
            .timestamps(timestamps);
        if !self.track.artist.is_empty() {
            activity = activity.state(Self::fit(&self.track.artist));
        }
        activity
    }

    /// Makes a text fit Discord's length limits.
    fn fit(text: &str) -> String {
        let mut text: String = text.chars().take(MAX_TEXT_LENGTH).collect();
        while text.chars().count() < MIN_TEXT_LENGTH {
            // Discord trims regular whitespace, but not this blank letter.
            text.push('\u{3164}');
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playback(title: &str, playing: bool) -> Playback {
        Playback {
            track: Some(Track {
                title: title.into(),
                artist: "Artist".into(),
                album: String::new(),
                artwork: None,
                duration: Some(200.0),
            }),
            playing,
            position: 30.0,
        }
    }

    #[test]
    fn is_empty_while_paused() {
        assert_eq!(
            Presence::from_playback(&playback("Song", false), UNIX_EPOCH),
            None
        );
    }

    #[test]
    fn spans_the_whole_track() {
        let now = UNIX_EPOCH + Duration::from_secs(1000);
        let presence = Presence::from_playback(&playback("Song", true), now).unwrap();
        let activity = serde_json::to_value(presence.activity()).unwrap();
        assert_eq!(activity["timestamps"]["start"], 970_000);
        assert_eq!(activity["timestamps"]["end"], 1_170_000);
    }

    #[test]
    fn fits_length_limits() {
        assert_eq!(Presence::fit("X").chars().count(), MIN_TEXT_LENGTH);
        assert_eq!(
            Presence::fit(&"ş".repeat(300)).chars().count(),
            MAX_TEXT_LENGTH
        );
    }
}

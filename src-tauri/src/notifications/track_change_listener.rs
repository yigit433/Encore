use std::sync::{Arc, Mutex};

use super::INotifier;
use crate::{
    media::{IPlaybackListener, Playback, Track},
    settings::ISettingsStore,
};

/// Announces each new track once it starts playing.
pub struct TrackChangeListener {
    notifier: Arc<dyn INotifier>,
    settings: Arc<dyn ISettingsStore>,
    last: Mutex<Option<Track>>,
}

impl TrackChangeListener {
    pub fn new(notifier: Arc<dyn INotifier>, settings: Arc<dyn ISettingsStore>) -> Self {
        Self {
            notifier,
            settings,
            last: Mutex::default(),
        }
    }
}

impl IPlaybackListener for TrackChangeListener {
    fn on_playback(&self, playback: &Playback) {
        let Some(track) = playback.track.as_ref().filter(|_| playback.playing) else {
            return;
        };
        let mut last = self.last.lock().unwrap();
        if last.as_ref().is_some_and(|last| last.is_same_song(track)) {
            return;
        }
        *last = Some(track.clone());

        if self.settings.get().notifications {
            self.notifier.announce(track.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[derive(Default)]
    struct FakeNotifier(Mutex<Vec<String>>);

    impl INotifier for FakeNotifier {
        fn announce(&self, track: Track) {
            self.0.lock().unwrap().push(track.title);
        }
    }

    struct FakeSettings(bool);

    impl ISettingsStore for FakeSettings {
        fn set(&self, _: Settings) -> std::io::Result<()> {
            unreachable!()
        }

        fn get(&self) -> Settings {
            Settings {
                notifications: self.0,
                ..Settings::default()
            }
        }
    }

    fn playing(title: &str, duration: Option<f64>) -> Playback {
        Playback {
            track: Some(Track {
                title: title.into(),
                artist: "Artist".into(),
                album: String::new(),
                artwork: None,
                duration,
            }),
            playing: true,
            ..Playback::default()
        }
    }

    fn announced(enabled: bool, playbacks: &[Playback]) -> Vec<String> {
        let notifier = Arc::new(FakeNotifier::default());
        let listener = TrackChangeListener::new(notifier.clone(), Arc::new(FakeSettings(enabled)));
        for playback in playbacks {
            listener.on_playback(playback);
        }
        notifier.0.lock().unwrap().clone()
    }

    #[test]
    fn announces_each_track_once() {
        let paused = Playback {
            playing: false,
            ..playing("A", Some(10.0))
        };
        let ad = Playback {
            playing: true,
            ..Playback::default()
        };
        let playbacks = [
            playing("A", None),
            playing("A", Some(10.0)),
            paused,
            ad,
            playing("A", Some(10.0)),
            playing("B", None),
        ];
        assert_eq!(announced(true, &playbacks), ["A", "B"]);
    }

    #[test]
    fn stays_silent_when_disabled() {
        assert!(announced(false, &[playing("A", None)]).is_empty());
    }
}

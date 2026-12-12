#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerCommand {
    PlayPause,
    Next,
    Previous,
}

impl PlayerCommand {
    /// Script that presses the matching button in YouTube Music's player bar.
    pub fn script(self) -> String {
        let button = match self {
            Self::PlayPause => "#play-pause-button",
            Self::Next => ".next-button",
            Self::Previous => ".previous-button",
        };
        format!("document.querySelector('ytmusic-player-bar {button}')?.click()")
    }
}

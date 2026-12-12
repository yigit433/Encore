use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, SystemTime},
};

use discord_rich_presence::{DiscordIpc, DiscordIpcClient, error::Error};

use super::presence::Presence;
use crate::{
    media::{IPlaybackListener, Playback},
    settings::ISettingsStore,
};

/// Application ID from <https://discord.com/developers/applications>, set at
/// build time. Rich Presence stays off without it.
const CLIENT_ID: Option<&str> = option_env!("ENCORE_DISCORD_CLIENT_ID");
const RETRY_INTERVAL: Duration = Duration::from_secs(15);

/// Shows the current track on the user's Discord profile.
pub struct DiscordPresence {
    settings: Arc<dyn ISettingsStore>,
    sender: Sender<Option<Presence>>,
}

impl DiscordPresence {
    /// Returns `None` if the app was built without a client ID.
    pub fn new(settings: Arc<dyn ISettingsStore>) -> Option<Self> {
        let client_id = CLIENT_ID.filter(|id| !id.is_empty())?;
        let (sender, receiver) = mpsc::channel();
        // Discord's IPC blocks, so it gets its own thread.
        thread::spawn(move || Worker::new(client_id).run(&receiver));
        Some(Self { settings, sender })
    }
}

impl IPlaybackListener for DiscordPresence {
    fn on_playback(&self, playback: &Playback) {
        let presence = Presence::from_playback(playback, SystemTime::now())
            .filter(|_| self.settings.get().discord_presence);
        // Sending only fails if the worker is gone, and then there is nobody to tell.
        let _ = self.sender.send(presence);
    }
}

struct Worker {
    client: DiscordIpcClient,
    connected: bool,
}

impl Worker {
    fn new(client_id: &str) -> Self {
        Self {
            client: DiscordIpcClient::new(client_id),
            connected: false,
        }
    }

    fn run(&mut self, receiver: &Receiver<Option<Presence>>) {
        let mut wanted = None;
        let mut shown = None;
        loop {
            match receiver.recv_timeout(RETRY_INTERVAL) {
                // Only the latest state matters if several piled up.
                Ok(presence) => wanted = receiver.try_iter().last().unwrap_or(presence),
                // Discord may have been started since the last attempt.
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if wanted == shown {
                continue;
            }
            match self.show(wanted.as_ref()) {
                Ok(()) => shown = wanted.clone(),
                Err(_) => {
                    // Discord drops the activity along with the connection.
                    self.connected = false;
                    shown = None;
                }
            }
        }
    }

    fn show(&mut self, presence: Option<&Presence>) -> Result<(), Error> {
        if !self.connected {
            self.client.connect()?;
            self.connected = true;
        }
        match presence {
            Some(presence) => self.client.set_activity(presence.activity())?,
            None => self.client.clear_activity()?,
        }
        // Replies have to be read, or they pile up in the socket.
        self.client.recv()?;
        Ok(())
    }
}

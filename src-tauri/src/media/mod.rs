pub mod commands;
mod media_controller;
mod playback;
mod player_command;

pub use media_controller::{IMediaController, MediaController};
pub use playback::Playback;
pub use player_command::PlayerCommand;

/// Script injected into the page to feed [`IMediaController::update`].
pub const BRIDGE_SCRIPT: &str = include_str!("bridge.js");

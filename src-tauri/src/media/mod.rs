pub mod commands;
mod media_controller;
mod playback;

pub use media_controller::{IMediaController, MediaController};
pub use playback::Playback;

/// Script injected into the page to feed [`IMediaController::update`].
pub const BRIDGE_SCRIPT: &str = include_str!("bridge.js");

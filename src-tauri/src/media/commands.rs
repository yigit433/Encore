use std::sync::Arc;

use tauri::State;

use super::{IMediaController, Playback};

#[tauri::command]
pub fn report_playback(playback: Playback, media: State<'_, Arc<dyn IMediaController>>) {
    media.update(playback);
}

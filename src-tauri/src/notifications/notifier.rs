use std::{error::Error, fs, path::PathBuf};

use notify_rust::Notification;
use tauri::{AppHandle, Manager, async_runtime};

use crate::media::Track;

/// Shows native notifications.
pub trait INotifier: Send + Sync {
    /// Announces a track without blocking the caller.
    fn announce(&self, track: Track);
}

#[derive(Clone)]
pub struct Notifier {
    app: AppHandle,
}

impl Notifier {
    pub fn new(app: AppHandle) -> Self {
        // macOS attributes notifications to a bundle identifier, and the app's
        // own one only exists once it is bundled.
        #[cfg(target_os = "macos")]
        {
            let identifier = if tauri::is_dev() {
                "com.apple.Terminal"
            } else {
                &app.config().identifier
            };
            if let Err(error) = notify_rust::set_application(identifier) {
                eprintln!("failed to set the notification sender: {error}");
            }
        }
        Self { app }
    }

    /// Saves the cover locally, since notifications only take image files.
    async fn download_cover(&self, url: &str) -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
        if !url.starts_with("https://") {
            return Err("cover URL is not HTTPS".into());
        }
        let bytes = reqwest::get(url).await?.error_for_status()?.bytes().await?;
        let directory = self.app.path().app_cache_dir()?;
        fs::create_dir_all(&directory)?;
        let path = directory.join("cover.jpg");
        fs::write(&path, bytes)?;
        Ok(path)
    }

    fn show(&self, track: &Track, cover: Option<PathBuf>) -> notify_rust::error::Result<()> {
        let mut notification = Notification::new();
        notification
            .appname("Encore")
            .summary(&track.title)
            .body(&track.artist);
        if let Some(cover) = cover {
            notification.image_path(&cover.to_string_lossy());
        }
        // Windows only accepts the identifier of an installed app.
        #[cfg(windows)]
        if !tauri::is_dev() {
            notification.app_id(&self.app.config().identifier);
        }
        notification.show()?;
        Ok(())
    }
}

impl INotifier for Notifier {
    fn announce(&self, track: Track) {
        let notifier = self.clone();
        async_runtime::spawn(async move {
            let cover = match &track.artwork {
                Some(url) => notifier
                    .download_cover(url)
                    .await
                    .inspect_err(|error| eprintln!("failed to download the cover: {error}"))
                    .ok(),
                None => None,
            };
            async_runtime::spawn_blocking(move || {
                if let Err(error) = notifier.show(&track, cover) {
                    eprintln!("failed to show a notification: {error}");
                }
            });
        });
    }
}

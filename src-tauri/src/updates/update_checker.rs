use tauri::{AppHandle, async_runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Keeps the app up to date with the releases on GitHub.
pub trait IUpdateChecker {
    /// Looks for a newer version in the background and offers to install it.
    fn check(&self);
}

pub struct UpdateChecker {
    app: AppHandle,
}

impl UpdateChecker {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    async fn run(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
        let Some(update) = app.updater()?.check().await? else {
            return Ok(());
        };
        if Self::confirm(app, &update).await {
            update.download_and_install(|_, _| {}, || {}).await?;
            app.restart();
        }
        Ok(())
    }

    async fn confirm(app: &AppHandle, update: &Update) -> bool {
        let dialog = app
            .dialog()
            .message(format!(
                "Encore {} is available. You have {}.\nInstall it and restart now?",
                update.version, update.current_version
            ))
            .title("Update available")
            .buttons(MessageDialogButtons::OkCancelCustom(
                "Install".into(),
                "Later".into(),
            ));
        async_runtime::spawn_blocking(move || dialog.blocking_show())
            .await
            .unwrap_or(false)
    }
}

impl IUpdateChecker for UpdateChecker {
    fn check(&self) {
        let app = self.app.clone();
        async_runtime::spawn(async move {
            if let Err(error) = Self::run(&app).await {
                eprintln!("update check failed: {error}");
            }
        });
    }
}

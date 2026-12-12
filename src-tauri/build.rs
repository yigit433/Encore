fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "report_playback",
        "get_settings",
        "update_settings",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}

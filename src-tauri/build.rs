fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&["report_playback"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}

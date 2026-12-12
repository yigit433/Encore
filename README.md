**English** | [Türkçe](README-tr.md)

![Encore: YouTube Music, out of the browser](assets/banner.png)

# Encore

Encore is a lightweight, cross-platform desktop client for YouTube Music.

## Features (planned)

- YouTube Music in its own window, with a persistent session
- Remembers window size and position
- Media keys and system media controls (macOS Now Playing, Windows SMTC, Linux MPRIS)
- System tray with playback controls
- Native notifications on track change
- Discord Rich Presence
- Settings window
- Automatic updates

## To-Do

- [x] Base files (readme files, license, gitignore)
- [x] Project scaffold (Tauri v2 + React + Vite + TypeScript)
- [x] YouTube Music webview with a persistent session
- [x] Persistent window size and position
- [x] Media keys and system media controls
- [x] System tray with playback controls
- [x] Track change notifications
- [x] Discord Rich Presence
- [x] Settings window
- [x] Auto updater
- [ ] CI/CD: cross-platform build and release

## Development

Requires [Bun](https://bun.sh), [Rust](https://rustup.rs) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
bun install
bun run tauri dev
```

Discord Rich Presence needs the ID of a [Discord application](https://discord.com/developers/applications) at build time, in the `ENCORE_DISCORD_CLIENT_ID` environment variable. Without it the feature stays off.

## License

Released under the [MIT License](LICENSE).

## Disclaimer

Encore is not affiliated with, or endorsed by, Google or YouTube.

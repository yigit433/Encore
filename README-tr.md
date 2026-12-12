[English](README.md) | **Türkçe**

![Encore: YouTube Music, tarayıcının dışında](assets/banner.png)

# Encore

Encore, YouTube Music için hafif, çapraz platform bir masaüstü istemcisidir.

## Özellikler (planlanan)

- Kalıcı oturumla kendi penceresinde YouTube Music
- Pencere boyutunu ve konumunu hatırlama
- Medya tuşları ve sistem medya kontrolleri (macOS Now Playing, Windows SMTC, Linux MPRIS)
- Oynatma kontrolleri olan sistem tepsisi
- Şarkı değişiminde native bildirim
- Discord Rich Presence
- Ayarlar penceresi
- Otomatik güncelleme

## To-Do

- [x] Temel dosyalar (readme dosyaları, lisans, gitignore)
- [x] Proje iskeleti (Tauri v2 + React + Vite + TypeScript)
- [x] Kalıcı oturumlu YouTube Music webview'i
- [x] Kalıcı pencere boyutu ve konumu
- [x] Medya tuşları ve sistem medya kontrolleri
- [x] Oynatma kontrolleri olan sistem tepsisi
- [x] Şarkı değişim bildirimi
- [x] Discord Rich Presence
- [x] Ayarlar penceresi
- [x] Otomatik güncelleme
- [ ] CI/CD: çapraz platform derleme ve yayınlama

## Geliştirme

[Bun](https://bun.sh), [Rust](https://rustup.rs) ve [Tauri ön gereksinimleri](https://tauri.app/start/prerequisites/) gerekir.

```sh
bun install
bun run tauri dev
```

Discord Rich Presence için derleme sırasında `ENCORE_DISCORD_CLIENT_ID` ortam değişkeninde bir [Discord uygulamasının](https://discord.com/developers/applications) ID'si bulunmalıdır. Değişken yoksa özellik kapalı kalır.

## Lisans

[MIT Lisansı](LICENSE) ile yayınlanmıştır.

## Feragatname

Encore, Google veya YouTube ile bağlantılı değildir ve onlar tarafından onaylanmamıştır.

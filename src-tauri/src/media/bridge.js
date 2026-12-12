// Runs inside YouTube Music and reports the player state to the Rust side.
// Media keys and the system media controls need nothing from here: the webview
// publishes the page's Media Session to the operating system by itself.
(() => {
  if (location.hostname !== "music.youtube.com") return;

  let lastReport = "";

  const readTrack = (video) => {
    const metadata = navigator.mediaSession?.metadata;
    const isAd = document
      .querySelector("#movie_player")
      ?.classList.contains("ad-showing");
    if (!metadata?.title || isAd) return null;
    return {
      title: metadata.title,
      artist: metadata.artist,
      album: metadata.album,
      artwork: metadata.artwork.at(-1)?.src ?? null,
      duration: Number.isFinite(video.duration) ? video.duration : null,
    };
  };

  const report = (event) => {
    const video = event.target;
    if (!(video instanceof HTMLVideoElement)) return;

    const state = { track: readTrack(video), playing: !video.paused };
    const key = JSON.stringify(state);
    // Position moves constantly, so only a seek makes it worth reporting.
    if (key === lastReport && event.type !== "seeked") return;
    lastReport = key;

    window.__TAURI_INTERNALS__
      .invoke("report_playback", {
        playback: { ...state, position: video.currentTime },
      })
      .catch(console.error);
  };

  // Media events do not bubble, but they can be captured. `timeupdate` catches
  // metadata that the page sets after playback has started.
  for (const type of ["play", "pause", "seeked", "timeupdate"]) {
    document.addEventListener(type, report, true);
  }
})();

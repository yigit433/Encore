// Covers the main window until YouTube Music has something to show. It runs in
// both the local loading page and YouTube Music, so the two look like one screen.
(() => {
  const isYouTubeMusic = location.hostname === "music.youtube.com";
  const isLoadingPage = location.pathname === "/loading.html";
  if (!isYouTubeMusic && !isLoadingPage) return;

  // Album and song entries: the first thing worth looking at.
  const CONTENT = "ytmusic-two-row-item-renderer, ytmusic-responsive-list-item-renderer";
  const SLOW_AFTER = 10_000;
  const FADE = 250;

  const style = document.createElement("style");
  style.textContent = `
    #encore-splash {
      position: fixed; inset: 0; z-index: 2147483647;
      display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 32px;
      background: #030303; color: #AAA; font: 14px/1.4 system-ui, sans-serif;
      transition: opacity ${FADE}ms;
    }
    /* The note swings like a metronome. */
    #encore-splash svg {
      height: 96px; transform-origin: 36% 100%;
      animation: encore-swing .6s ease-in-out infinite alternate;
    }
    #encore-splash div { height: 72px; text-align: center; visibility: hidden; }
    #encore-splash p { margin: 0 0 16px; }
    #encore-splash button {
      padding: 8px 16px; border: 0; border-radius: 18px;
      background: #FFF; color: #030303; font: inherit; font-weight: 500;
    }
    @keyframes encore-swing { from { transform: rotate(-9deg); } to { transform: rotate(9deg); } }
    @media (prefers-reduced-motion: reduce) { #encore-splash svg { animation: none; } }
  `;

  // Built node by node, because YouTube Music forbids setting HTML from strings.
  const element = (parent, name, attributes = {}) => {
    const node = document.createElementNS("http://www.w3.org/2000/svg", name);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    parent.append(node);
    return node;
  };

  const splash = document.createElement("div");
  splash.id = "encore-splash";

  // Same shapes as assets/logo.svg.
  const logo = element(splash, "svg", { viewBox: "285 230 426 541", "aria-label": "Loading" });
  element(logo, "path", {
    fill: "none",
    stroke: "#A9E5A0",
    "stroke-width": 62,
    d: "M564 616A124 124 0 1 0 528 704M330 616H590",
  });
  element(logo, "path", {
    fill: "#A9E5A0",
    d: "M533 230h62c0 110 136 130 112 290-12-76-62-104-112-112v239h-62z",
  });

  const slow = document.createElement("div");
  const message = document.createElement("p");
  message.textContent = "YouTube Music is taking a while. Check your connection.";
  const retry = document.createElement("button");
  retry.textContent = "Try again";
  retry.onclick = () => location.replace("https://music.youtube.com");
  slow.append(message, retry);
  splash.append(slow);

  const root = document.documentElement;
  root.append(style, splash);

  if (isLoadingPage) {
    setTimeout(() => (slow.style.visibility = "visible"), SLOW_AFTER);
    return;
  }

  const finish = () => {
    observer.disconnect();
    clearTimeout(timeout);
    splash.style.opacity = "0";
    splash.style.pointerEvents = "none";
    setTimeout(() => {
      splash.remove();
      style.remove();
    }, FADE);
  };
  const observer = new MutationObserver(() => {
    if (document.querySelector(CONTENT)) finish();
  });
  observer.observe(root, { childList: true, subtree: true });
  // Never hide the page for good if its markup changes.
  const timeout = setTimeout(finish, SLOW_AFTER);
})();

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
      display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 24px;
      background: linear-gradient(#3B1D5E, #1B0E33);
      color: #FFF3E0; font: 14px/1.4 system-ui, sans-serif;
      transition: opacity ${FADE}ms;
    }
    #encore-splash svg { width: 112px; height: 144px; }
    #encore-splash circle { animation: encore-beat 1.2s ease-in-out infinite; }
    #encore-splash circle + circle { animation-delay: .3s; }
    #encore-splash div { height: 60px; text-align: center; visibility: hidden; }
    #encore-splash p { margin: 0 0 12px; }
    #encore-splash button {
      padding: 6px 16px; border: 0; border-radius: 8px;
      background: #FFB238; color: #1B0E33; font: inherit; font-weight: 600;
    }
    @keyframes encore-beat { 50% { opacity: .25; } }
    @media (prefers-reduced-motion: reduce) { #encore-splash circle { animation: none; } }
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
  const logo = element(splash, "svg", { viewBox: "316 252 392 520", "aria-label": "Loading" });
  element(logo, "path", {
    fill: "#FFF3E0",
    d: "M338 252H686a22 22 0 0 1 22 22V322a22 22 0 0 1 -22 22H444V466H500a22 22 0 0 1 22 22V536a22 22 0 0 1 -22 22H444V680H686a22 22 0 0 1 22 22V750a22 22 0 0 1 -22 22H338a22 22 0 0 1 -22 -22V274a22 22 0 0 1 22 -22Z",
  });
  element(logo, "circle", { cx: 652, cy: 428, r: 56, fill: "#FFB238" });
  element(logo, "circle", { cx: 652, cy: 596, r: 56, fill: "#FFB238" });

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

import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { About } from "./components/About";
import { App } from "./components/App";
import { AppInfoService } from "./core/services/AppInfoService";
import { LinkService } from "./core/services/LinkService";
import { SettingsService } from "./core/services/SettingsService";
import { SettingsStore } from "./core/services/SettingsStore";
import "./styles.css";

const appInfo = new AppInfoService();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {getCurrentWindow().label === "about" ? (
      <About appInfo={appInfo} links={new LinkService()} />
    ) : (
      <App appInfo={appInfo} store={new SettingsStore(new SettingsService())} />
    )}
  </React.StrictMode>,
);

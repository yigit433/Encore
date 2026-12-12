import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./components/App";
import { AppInfoService } from "./core/services/AppInfoService";
import { SettingsService } from "./core/services/SettingsService";
import { SettingsStore } from "./core/services/SettingsStore";
import "./styles.css";

const appInfo = new AppInfoService();
const store = new SettingsStore(new SettingsService());

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App appInfo={appInfo} store={store} />
  </React.StrictMode>,
);

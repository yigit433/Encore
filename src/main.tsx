import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./components/App";
import { AppInfoService } from "./core/services/AppInfoService";

const appInfo = new AppInfoService();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App appInfo={appInfo} />
  </React.StrictMode>,
);

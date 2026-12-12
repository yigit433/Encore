import { useEffect, useState, useSyncExternalStore } from "react";
import type { IAppInfoService } from "../core/interfaces/IAppInfoService";
import type { Settings } from "../core/interfaces/ISettingsService";
import type { ISettingsStore } from "../core/interfaces/ISettingsStore";
import { SettingToggle } from "./SettingToggle";

const TOGGLES: { key: keyof Settings; label: string; description: string }[] = [
  {
    key: "notifications",
    label: "Notifications",
    description: "Show a notification when the track changes",
  },
  {
    key: "discordPresence",
    label: "Discord Rich Presence",
    description: "Show the current track on your Discord profile",
  },
  {
    key: "closeToTray",
    label: "Close to tray",
    description: "Keep playing in the tray when the window is closed",
  },
  {
    key: "launchAtStartup",
    label: "Launch at startup",
    description: "Start Encore when you log in",
  },
];

interface AppProps {
  appInfo: IAppInfoService;
  store: ISettingsStore;
}

export function App({ appInfo, store }: AppProps) {
  const { settings, error } = useSyncExternalStore(store.subscribe, store.getState);
  const [version, setVersion] = useState("");

  useEffect(() => {
    void store.load();
    appInfo.getVersion().then(setVersion, console.error);
  }, [store, appInfo]);

  return (
    <main>
      <h1>Settings</h1>
      {settings &&
        TOGGLES.map(({ key, label, description }) => (
          <SettingToggle
            key={key}
            label={label}
            description={description}
            checked={settings[key]}
            onChange={(checked) => void store.set({ [key]: checked })}
          />
        ))}
      {error && <p role="alert">{error}</p>}
      <footer>{version && `Encore ${version}`}</footer>
    </main>
  );
}

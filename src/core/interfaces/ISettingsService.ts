/** User preferences, mirroring `Settings` on the Rust side. */
export interface Settings {
  notifications: boolean;
  discordPresence: boolean;
  closeToTray: boolean;
  launchAtStartup: boolean;
}

/** Reads and writes the preferences kept by the Rust side. */
export interface ISettingsService {
  get(): Promise<Settings>;
  update(settings: Settings): Promise<void>;
}

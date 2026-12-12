import type { Settings } from "./ISettingsService";

export interface SettingsState {
  /** `null` until the settings have loaded. */
  settings: Settings | null;
  error: string | null;
}

/** Holds the settings shown in the UI. */
export interface ISettingsStore {
  getState(): SettingsState;
  /** Returns a function that removes the listener. */
  subscribe(listener: () => void): () => void;
  load(): Promise<void>;
  set(change: Partial<Settings>): Promise<void>;
}

import { invoke } from "@tauri-apps/api/core";
import type { ISettingsService, Settings } from "../interfaces/ISettingsService";

export class SettingsService implements ISettingsService {
  get(): Promise<Settings> {
    return invoke("get_settings");
  }

  update(settings: Settings): Promise<void> {
    return invoke("update_settings", { settings });
  }
}

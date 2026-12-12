import { getVersion } from "@tauri-apps/api/app";
import type { IAppInfoService } from "../interfaces/IAppInfoService";

export class AppInfoService implements IAppInfoService {
  getVersion(): Promise<string> {
    return getVersion();
  }
}

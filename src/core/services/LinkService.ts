import { openUrl } from "@tauri-apps/plugin-opener";
import type { ILinkService } from "../interfaces/ILinkService";

export class LinkService implements ILinkService {
  open(url: string): Promise<void> {
    return openUrl(url);
  }
}

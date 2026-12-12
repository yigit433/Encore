/** Opens web pages outside the app. */
export interface ILinkService {
  open(url: string): Promise<void>;
}

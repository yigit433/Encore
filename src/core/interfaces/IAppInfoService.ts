/** Provides static information about the running application. */
export interface IAppInfoService {
  getVersion(): Promise<string>;
}

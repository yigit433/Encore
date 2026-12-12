import type { ISettingsService, Settings } from "../interfaces/ISettingsService";
import type { ISettingsStore, SettingsState } from "../interfaces/ISettingsStore";

export class SettingsStore implements ISettingsStore {
  private state: SettingsState = { settings: null, error: null };
  private readonly listeners = new Set<() => void>();

  constructor(private readonly service: ISettingsService) {}

  getState = (): SettingsState => this.state;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  async load(): Promise<void> {
    try {
      this.setState({ settings: await this.service.get(), error: null });
    } catch (error) {
      this.setState({ ...this.state, error: String(error) });
    }
  }

  async set(change: Partial<Settings>): Promise<void> {
    const { settings } = this.state;
    if (!settings) return;

    const updated = { ...settings, ...change };
    this.setState({ settings: updated, error: null });
    try {
      await this.service.update(updated);
    } catch (error) {
      // Nothing was saved, so show what is really in effect.
      await this.load();
      this.setState({ ...this.state, error: String(error) });
    }
  }

  private setState(state: SettingsState): void {
    this.state = state;
    this.listeners.forEach((listener) => listener());
  }
}

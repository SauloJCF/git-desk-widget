import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  AppConfig,
  ConnectionTestResult,
  DashboardSnapshot,
  Provider,
  RemoteRepoSummary,
} from "./types";

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),

  saveConfig: (newConfig: AppConfig) =>
    invoke<DashboardSnapshot>("save_app_config", { newConfig }),

  getCachedSnapshot: () => invoke<DashboardSnapshot | null>("get_cached_snapshot"),

  refreshDashboard: () => invoke<DashboardSnapshot>("refresh_dashboard"),

  testConnection: (provider: Provider, token: string) =>
    invoke<ConnectionTestResult>("test_connection", { provider, token }),

  listRemoteRepos: (provider: Provider, token: string, query: string) =>
    invoke<RemoteRepoSummary[]>("list_remote_repos", { provider, token, query }),

  setPinnedMode: (pinned: boolean) => invoke<boolean>("set_pinned_mode", { pinned }),

  getPinnedMode: () => invoke<boolean>("get_pinned_mode"),

  saveWindowBounds: () => invoke<void>("save_window_bounds"),

  startDragging: () => getCurrentWindow().startDragging(),

  openExternalUrl: (url: string) => openUrl(url),

  onDashboardUpdated: (cb: (snapshot: DashboardSnapshot) => void): Promise<UnlistenFn> =>
    listen<DashboardSnapshot>("dashboard-updated", (event) => cb(event.payload)),

  onPinModeChanged: (cb: (pinned: boolean) => void): Promise<UnlistenFn> =>
    listen<boolean>("pin-mode-changed", (event) => cb(event.payload)),

  onOpenSettings: (cb: () => void): Promise<UnlistenFn> =>
    listen("open-settings", () => cb()),
};

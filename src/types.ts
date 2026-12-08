// Mirrors the Rust types in src-tauri/src/model.rs and lib.rs.

export type Status = "ok" | "stale" | "notInstalled" | "notConnected" | "noData" | "error";
export type WindowKind = "fiveHour" | "weekly" | "other";

export interface QuotaWindow {
  kind: WindowKind;
  windowMinutes: number | null;
  remainingPercent: number;
  resetsAt: number | null;
  resetPassed: boolean;
}

export interface QuotaGroup {
  label: string;
  windows: QuotaWindow[];
}

export interface ProviderReport {
  id: string;
  name: string;
  status: Status;
  source: string | null;
  groups: QuotaGroup[];
  observedAt: number | null;
  fetchedAt: number;
  detail: string | null;
}

export interface Settings {
  refreshMinutes: number;
  language: "auto" | "en" | "tr";
  notifications: boolean;
  lowThreshold: number;
  alwaysOnTop: boolean;
  opacity: number;
  solidOnHover: boolean;
}

export type BridgeState =
  | { state: "connected"; chained: boolean }
  | { state: "available" | "occupied" | "unavailable" };

export interface Snapshot {
  reports: ProviderReport[];
  settings: Settings;
  refreshing: boolean;
  autostart: boolean;
  bridge: BridgeState;
}

export type Language = "system" | "zh" | "en";
export type ResolvedLanguage = "zh" | "en";
export type UiStatus = "idle" | "guarding" | "paused";
export type WarningKind =
  | "screenLocked"
  | "lowBattery"
  | "nearLimit"
  | "updateAvailable"
  | "interrupted";
export type LeaseKind = "mcp" | "manual";
export type TaskLevel = "background" | "screen" | "interactive";
export type ReleaseReason =
  | "completed"
  | "sessionClosed"
  | "timeout"
  | "lowBattery"
  | "userRelease"
  | "screenLocked";

export interface Settings {
  language: Language;
  launchAtLogin: boolean;
  notifications: boolean;
  defaultTaskLevel: TaskLevel;
  releaseOnLock: boolean;
  maxDurationHours: number;
  lowBatteryProtection: boolean;
  lowBatteryThreshold: number;
  autoCheckUpdates: boolean;
  autoScreensaver: boolean;
  screensaverIdleMinutes: number;
}

export interface BatteryInfo {
  present: boolean;
  percent: number | null;
  charging: boolean;
  onBattery: boolean;
}

export interface LeaseView {
  id: string;
  kind: LeaseKind;
  label: string | null;
  clientName: string;
  clientVersion: string | null;
  level: TaskLevel;
  startedAt: string;
  expiresAt: string;
  remainingSeconds: number;
  maxDurationSeconds: number;
}

export interface SessionView {
  id: string;
  clientName: string;
  clientVersion: string | null;
  connectedAt: string;
  connectedSeconds: number;
  taskCount: number;
}

export interface ReleaseView {
  at: string;
  reason: ReleaseReason;
  tasks: LeaseView[];
}

export interface Interruption {
  at: string;
  taskCount: number;
}

export interface UpdateInfo {
  version: string;
  date: string | null;
  notes: string | null;
}

export interface RuntimeView {
  port: number;
  configPath: string;
  bridgePath: string;
  dataDir: string;
  version: string;
}

export interface Snapshot {
  version: string;
  status: UiStatus;
  warning: WarningKind | null;
  activeCount: number;
  mcpTaskCount: number;
  manual: LeaseView | null;
  tasks: LeaseView[];
  effectiveLevel: TaskLevel | null;
  sessions: SessionView[];
  guardingSince: string | null;
  nearestExpirySeconds: number | null;
  battery: BatteryInfo;
  screenLocked: boolean;
  lowBatteryBlocked: boolean;
  lowBatteryOverride: boolean;
  lastRelease: ReleaseView | null;
  lastInterruption: Interruption | null;
  settings: Settings;
  language: ResolvedLanguage;
  onboardingCompleted: boolean;
  runtime: RuntimeView;
  update: UpdateInfo | null;
  now: string;
}

export interface CommandError {
  code: string;
  message: string;
}

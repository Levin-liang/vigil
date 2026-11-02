use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MAX_LABEL_CHARS: usize = 64;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    System,
    Zh,
    En,
}

impl Default for Language {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "lowercase")]
pub enum TaskLevel {
    Background,
    Screen,
    #[default]
    Interactive,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: Language,
    pub launch_at_login: bool,
    pub notifications: bool,
    pub default_task_level: TaskLevel,
    pub release_on_lock: bool,
    pub max_duration_hours: u8,
    pub low_battery_protection: bool,
    pub low_battery_threshold: u8,
    pub auto_check_updates: bool,
    pub auto_screensaver: bool,
    pub screensaver_idle_minutes: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::System,
            launch_at_login: false,
            notifications: true,
            default_task_level: TaskLevel::Interactive,
            release_on_lock: true,
            max_duration_hours: 8,
            low_battery_protection: true,
            low_battery_threshold: 20,
            auto_check_updates: true,
            auto_screensaver: false,
            screensaver_idle_minutes: 5,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        self.max_duration_hours = self.max_duration_hours.clamp(1, 24);
        self.screensaver_idle_minutes = self.screensaver_idle_minutes.clamp(1, 60);
        let threshold = self.low_battery_threshold.clamp(5, 50);
        self.low_battery_threshold = (((threshold as f32) / 5.0).round() * 5.0) as u8;
        self
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    pub settings: Settings,
    pub onboarding_completed: bool,
    pub last_interruption: Option<Interruption>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Interruption {
    pub at: DateTime<Utc>,
    pub task_count: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LeaseKind {
    Mcp,
    Manual,
}

#[derive(Clone, Debug)]
pub struct Lease {
    pub id: String,
    pub kind: LeaseKind,
    pub session_id: Option<String>,
    pub label: Option<String>,
    pub client_name: String,
    pub client_version: Option<String>,
    pub level: TaskLevel,
    pub started_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub id: String,
    pub client_name: String,
    pub client_version: Option<String>,
    pub connected_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReleaseReason {
    Completed,
    SessionClosed,
    Timeout,
    LowBattery,
    UserRelease,
    ScreenLocked,
}

#[derive(Clone, Debug)]
pub struct ReleaseRecord {
    pub at: DateTime<Utc>,
    pub reason: ReleaseReason,
    pub tasks: Vec<Lease>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseView {
    pub id: String,
    pub kind: LeaseKind,
    pub label: Option<String>,
    pub client_name: String,
    pub client_version: Option<String>,
    pub level: TaskLevel,
    pub started_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub remaining_seconds: i64,
    pub max_duration_seconds: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub id: String,
    pub client_name: String,
    pub client_version: Option<String>,
    pub connected_at: DateTime<Utc>,
    pub connected_seconds: i64,
    pub task_count: usize,
}

#[derive(Clone, Debug, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub present: bool,
    pub percent: Option<u8>,
    pub charging: bool,
    pub on_battery: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WarningKind {
    ScreenLocked,
    LowBattery,
    NearLimit,
    UpdateAvailable,
    Interrupted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UiStatus {
    Idle,
    Guarding,
    Paused,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    pub at: DateTime<Utc>,
    pub reason: ReleaseReason,
    pub tasks: Vec<LeaseView>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub date: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeView {
    pub port: u16,
    pub config_path: String,
    pub bridge_path: String,
    pub data_dir: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub version: String,
    pub status: UiStatus,
    pub warning: Option<WarningKind>,
    pub active_count: usize,
    pub mcp_task_count: usize,
    pub manual: Option<LeaseView>,
    pub tasks: Vec<LeaseView>,
    pub effective_level: Option<TaskLevel>,
    pub sessions: Vec<SessionView>,
    pub guarding_since: Option<DateTime<Utc>>,
    pub nearest_expiry_seconds: Option<i64>,
    pub battery: BatteryInfo,
    pub screen_locked: bool,
    pub low_battery_blocked: bool,
    pub low_battery_override: bool,
    pub last_release: Option<ReleaseView>,
    pub last_interruption: Option<Interruption>,
    pub settings: Settings,
    pub language: Language,
    pub onboarding_completed: bool,
    pub runtime: RuntimeView,
    pub update: Option<UpdateInfo>,
    pub now: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskStarted {
    pub task: LeaseView,
    pub guarding: bool,
    pub screen_locked: bool,
    pub hint: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub guarding: bool,
    pub active_leases: usize,
    pub session_tasks: Vec<LeaseView>,
    pub manual_lamp: bool,
    pub effective_level: Option<TaskLevel>,
    pub battery: BatteryInfo,
    pub screen_locked: bool,
    pub max_duration_hours: u8,
    pub low_battery_blocked: bool,
    pub nearest_expiry_seconds: Option<i64>,
}

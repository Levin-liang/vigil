use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use chrono::{DateTime, Duration, Utc};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use uuid::Uuid;

use crate::guard::GuardEngine;
use crate::model::*;
use crate::platform;

pub const SESSION_TIMEOUT_SECS: i64 = 35;

pub struct Store {
    pub prefs: Preferences,
    pub sessions: Vec<Session>,
    pub tasks: Vec<Lease>,
    pub manual: Option<Lease>,
    pub guarding_since: Option<DateTime<Utc>>,
    pub battery: BatteryInfo,
    pub screen_locked: bool,
    pub low_battery_blocked: bool,
    pub low_battery_override: bool,
    pub last_release: Option<ReleaseRecord>,
    pub update: Option<UpdateInfo>,
    pub auto_screensaver_open: bool,
    pub screensaver_dismissed: bool,
}

pub struct Core {
    inner: Mutex<Store>,
    pub prefs_path: PathBuf,
    pub runtime_path: PathBuf,
    pub data_dir: PathBuf,
    pub port: u16,
    pub token: String,
    app: OnceLock<AppHandle>,
    guard: Mutex<GuardEngine>,
}

#[derive(Debug)]
pub enum CoreError {
    SessionNotFound,
    TaskNotFound,
    LowBattery { percent: Option<u8>, threshold: u8 },
    InvalidArgument(String),
}

impl CoreError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::SessionNotFound => "SESSION_NOT_FOUND",
            Self::TaskNotFound => "TASK_NOT_FOUND",
            Self::LowBattery { .. } => "LOW_BATTERY",
            Self::InvalidArgument(_) => "INVALID_ARGUMENT",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::SessionNotFound => {
                "Session not found. The bridge will register a new session on the next call.".into()
            }
            Self::TaskNotFound => "Task not found. Call begin_task again.".into(),
            Self::LowBattery { percent, threshold } => {
                let pct = percent
                    .map(|value| format!("{value}%"))
                    .unwrap_or_else(|| "unknown".into());
                format!(
                    "Battery {pct} is below the {threshold}% protection threshold. Connect power and retry."
                )
            }
            Self::InvalidArgument(message) => message.clone(),
        }
    }
}

#[derive(Debug)]
pub struct TimeoutOutcome {
    pub leases: Vec<Lease>,
    pub max_hours: u8,
}

#[derive(Debug, Default)]
pub struct BatteryOutcome {
    pub changed: bool,
    pub released: Vec<Lease>,
    pub threshold: u8,
    pub percent: Option<u8>,
}

impl Core {
    pub fn new(
        data_dir: PathBuf,
        port: u16,
        token: String,
        prefs: Preferences,
        battery: BatteryInfo,
    ) -> Self {
        let prefs_path = data_dir.join("settings.json");
        let runtime_path = data_dir.join("runtime.json");
        let store = Store {
            prefs,
            sessions: Vec::new(),
            tasks: Vec::new(),
            manual: None,
            guarding_since: None,
            battery,
            screen_locked: platform::screen_locked(),
            low_battery_blocked: false,
            low_battery_override: false,
            last_release: None,
            update: None,
            auto_screensaver_open: false,
            screensaver_dismissed: false,
        };
        Self {
            inner: Mutex::new(store),
            prefs_path,
            runtime_path,
            data_dir,
            port,
            token,
            app: OnceLock::new(),
            guard: Mutex::new(GuardEngine::default()),
        }
    }

    pub fn attach_app(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    pub fn app(&self) -> Option<&AppHandle> {
        self.app.get()
    }

    fn store(&self) -> MutexGuard<'_, Store> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn guard(&self) -> MutexGuard<'_, GuardEngine> {
        self.guard.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn language(&self) -> Language {
        let language = self.store().prefs.settings.language;
        resolve_language(language)
    }

    pub fn snapshot(&self) -> Snapshot {
        let now = Utc::now();
        let store = self.store();
        let settings = store.prefs.settings.clone();
        let active_count = store.tasks.len() + usize::from(store.manual.is_some());
        let mcp_task_count = store.tasks.len();
        let mut tasks: Vec<LeaseView> = store.tasks.iter().map(|lease| view(lease, now)).collect();
        tasks.sort_by_key(|lease| lease.started_at);
        let manual = store.manual.as_ref().map(|lease| view(lease, now));
        let effective_level = effective_level(&store);
        let nearest_expiry_seconds = store
            .tasks
            .iter()
            .chain(store.manual.iter())
            .map(|lease| (lease.expires_at - now).num_seconds().max(0))
            .min();

        let near_limit = store.tasks.iter().chain(store.manual.iter()).any(|lease| {
            let total = (lease.expires_at - lease.started_at).num_seconds();
            total > 0 && (lease.expires_at - now).num_seconds().max(0) * 10 <= total
        });

        let warning =
            if store.screen_locked && active_count > 0 && !store.prefs.settings.release_on_lock {
                Some(WarningKind::ScreenLocked)
            } else if store.low_battery_blocked {
                Some(WarningKind::LowBattery)
            } else if near_limit {
                Some(WarningKind::NearLimit)
            } else if store.update.is_some() {
                Some(WarningKind::UpdateAvailable)
            } else if store.prefs.last_interruption.is_some() {
                Some(WarningKind::Interrupted)
            } else {
                None
            };

        let sessions = {
            let mut list: Vec<SessionView> = store
                .sessions
                .iter()
                .map(|session| SessionView {
                    id: session.id.clone(),
                    client_name: session.client_name.clone(),
                    client_version: session.client_version.clone(),
                    connected_at: session.connected_at,
                    connected_seconds: (now - session.connected_at).num_seconds().max(0),
                    task_count: store
                        .tasks
                        .iter()
                        .filter(|task| task.session_id.as_deref() == Some(session.id.as_str()))
                        .count(),
                })
                .collect();
            list.sort_by_key(|session| session.connected_at);
            list
        };

        let last_release = store.last_release.as_ref().map(|record| ReleaseView {
            at: record.at,
            reason: record.reason,
            tasks: record.tasks.iter().map(|lease| view(lease, now)).collect(),
        });

        Snapshot {
            version: env!("CARGO_PKG_VERSION").to_string(),
            status: if active_count > 0 {
                UiStatus::Guarding
            } else if store.low_battery_blocked {
                UiStatus::Paused
            } else {
                UiStatus::Idle
            },
            warning,
            active_count,
            mcp_task_count,
            manual,
            tasks,
            effective_level,
            sessions,
            guarding_since: store.guarding_since,
            nearest_expiry_seconds,
            battery: store.battery.clone(),
            screen_locked: store.screen_locked,
            low_battery_blocked: store.low_battery_blocked,
            low_battery_override: store.low_battery_override,
            last_release,
            last_interruption: store.prefs.last_interruption.clone(),
            settings: settings.clone(),
            language: resolve_language(settings.language),
            onboarding_completed: store.prefs.onboarding_completed,
            runtime: RuntimeView {
                port: self.port,
                config_path: self.runtime_path.to_string_lossy().to_string(),
                bridge_path: bridge_path(),
                data_dir: self.data_dir.to_string_lossy().to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            update: store.update.clone(),
            now,
        }
    }

    pub fn after_change(&self) {
        self.sync_guard();
        self.persist_runtime(false);
        if let Some(app) = self.app.get() {
            let snapshot = self.snapshot();
            let _ = app.emit("state://changed", &snapshot);
            crate::tray::apply(app, &snapshot);
        }
    }

    pub fn sync_guard(&self) {
        let (active, level) = {
            let store = self.store();
            (
                !store.tasks.is_empty() || store.manual.is_some(),
                effective_level(&store).unwrap_or(TaskLevel::Background),
            )
        };
        self.guard().sync(active, level);
    }

    pub fn tick_activity(&self) {
        let (active, level) = {
            let store = self.store();
            (
                !store.tasks.is_empty() || store.manual.is_some(),
                effective_level(&store).unwrap_or(TaskLevel::Background),
            )
        };
        self.guard().tick_activity(active, level);
    }

    pub fn stop_guard(&self) {
        self.guard().stop();
    }

    pub fn persist_runtime(&self, clean: bool) {
        let active = {
            let store = self.store();
            store.tasks.len() + usize::from(store.manual.is_some())
        };
        let payload = json!({
            "port": self.port,
            "token": self.token,
            "pid": std::process::id(),
            "cleanShutdown": clean,
            "activeLeases": active,
            "updatedAt": Utc::now(),
        });
        let _ = write_private(&self.runtime_path, &payload);
    }

    fn persist_prefs(&self) {
        let prefs = self.store().prefs.clone();
        if let Ok(value) = serde_json::to_value(&prefs) {
            let _ = write_private(&self.prefs_path, &value);
        }
    }

    pub fn dismiss_interruption(&self) {
        {
            let mut store = self.store();
            store.prefs.last_interruption = None;
        }
        self.persist_prefs();
        self.after_change();
    }

    pub fn complete_onboarding(&self) {
        {
            let mut store = self.store();
            if !store.prefs.onboarding_completed {
                store.prefs.onboarding_completed = true;
            }
        }
        self.persist_prefs();
        self.after_change();
    }

    pub fn register_session(&self, client_name: &str, client_version: Option<&str>) -> String {
        let now = Utc::now();
        let id = Uuid::new_v4().to_string();
        let name = sanitize_client_name(client_name);
        let version = client_version
            .map(|value| value.trim().chars().take(40).collect::<String>())
            .filter(|value| !value.is_empty());
        {
            let mut store = self.store();
            store.sessions.push(Session {
                id: id.clone(),
                client_name: name,
                client_version: version,
                connected_at: now,
                last_seen: now,
            });
        }
        self.after_change();
        id
    }

    pub fn heartbeat(&self, session_id: &str) -> Result<(), CoreError> {
        let mut store = self.store();
        let session = store
            .sessions
            .iter_mut()
            .find(|session| session.id == session_id)
            .ok_or(CoreError::SessionNotFound)?;
        session.last_seen = Utc::now();
        Ok(())
    }

    pub fn close_session(&self, session_id: &str) -> Result<usize, CoreError> {
        let mut ended = Vec::new();
        {
            let mut store = self.store();
            if !store
                .sessions
                .iter()
                .any(|session| session.id == session_id)
            {
                return Err(CoreError::SessionNotFound);
            }
            store.sessions.retain(|session| session.id != session_id);
            store.tasks.retain(|task| {
                if task.session_id.as_deref() == Some(session_id) {
                    ended.push(task.clone());
                    false
                } else {
                    true
                }
            });
            if !ended.is_empty() {
                finish_if_idle(&mut store, ReleaseReason::SessionClosed, ended.clone());
            }
        }
        self.after_change();
        Ok(ended.len())
    }

    pub fn begin_task(
        &self,
        session_id: &str,
        label: Option<String>,
        level: Option<TaskLevel>,
    ) -> Result<TaskStarted, CoreError> {
        let label = validate_label(label)?;
        let now = Utc::now();
        let started = {
            let mut store = self.store();
            let session = store
                .sessions
                .iter()
                .find(|session| session.id == session_id)
                .ok_or(CoreError::SessionNotFound)?;
            if store.prefs.settings.low_battery_protection && store.low_battery_blocked {
                return Err(CoreError::LowBattery {
                    percent: store.battery.percent,
                    threshold: store.prefs.settings.low_battery_threshold,
                });
            }
            let level = level.unwrap_or(store.prefs.settings.default_task_level);
            let active_before = store.tasks.len() + usize::from(store.manual.is_some());
            let hours = i64::from(store.prefs.settings.max_duration_hours);
            let lease = Lease {
                id: Uuid::new_v4().to_string(),
                kind: LeaseKind::Mcp,
                session_id: Some(session.id.clone()),
                label,
                client_name: session.client_name.clone(),
                client_version: session.client_version.clone(),
                level,
                started_at: now,
                expires_at: now + Duration::hours(hours),
            };
            if active_before == 0 {
                store.guarding_since = Some(now);
            }
            store.last_release = None;
            store.screensaver_dismissed = false;
            store.tasks.push(lease.clone());
            let screen_locked = store.screen_locked;
            TaskStarted {
                task: view(&lease, now),
                guarding: true,
                screen_locked,
                hint: "Task started. You MUST call end_task when the task completes, fails, or is cancelled."
                    .into(),
            }
        };
        self.after_change();
        self.notify_task_started(&started.task);
        Ok(started)
    }

    pub fn end_task(&self, session_id: &str, task_id: &str) -> Result<usize, CoreError> {
        let (lease, active_after) = {
            let mut store = self.store();
            let index = store
                .tasks
                .iter()
                .position(|task| {
                    task.id == task_id && task.session_id.as_deref() == Some(session_id)
                })
                .ok_or(CoreError::TaskNotFound)?;
            let lease = store.tasks.remove(index);
            let active_after = store.tasks.len() + usize::from(store.manual.is_some());
            if active_after == 0 {
                store.guarding_since = None;
                store.last_release = Some(ReleaseRecord {
                    at: Utc::now(),
                    reason: ReleaseReason::Completed,
                    tasks: vec![lease.clone()],
                });
            }
            (lease, active_after)
        };
        self.after_change();
        self.notify_tasks_ended(std::slice::from_ref(&lease), active_after);
        Ok(active_after)
    }

    pub fn end_all_tasks(&self, session_id: &str) -> Result<usize, CoreError> {
        let (removed, active_after) = {
            let mut store = self.store();
            if !store
                .sessions
                .iter()
                .any(|session| session.id == session_id)
            {
                return Err(CoreError::SessionNotFound);
            }
            let mut removed = Vec::new();
            store.tasks.retain(|task| {
                if task.session_id.as_deref() == Some(session_id) {
                    removed.push(task.clone());
                    false
                } else {
                    true
                }
            });
            if !removed.is_empty() {
                finish_if_idle(&mut store, ReleaseReason::Completed, removed.clone());
            }
            let active_after = store.tasks.len() + usize::from(store.manual.is_some());
            (removed, active_after)
        };
        self.after_change();
        self.notify_tasks_ended(&removed, active_after);
        Ok(removed.len())
    }

    pub fn release_lease(&self, lease_id: &str) -> Result<(), CoreError> {
        {
            let mut store = self.store();
            let mut removed: Option<Lease> = None;
            if let Some(index) = store.tasks.iter().position(|task| task.id == lease_id) {
                removed = Some(store.tasks.remove(index));
            } else if store.manual.as_ref().map(|lease| lease.id.as_str()) == Some(lease_id) {
                removed = store.manual.take();
            }
            let lease = removed.ok_or(CoreError::TaskNotFound)?;
            if store.tasks.is_empty() && store.manual.is_none() {
                store.guarding_since = None;
                store.last_release = Some(ReleaseRecord {
                    at: Utc::now(),
                    reason: ReleaseReason::UserRelease,
                    tasks: vec![lease],
                });
            }
        }
        self.after_change();
        Ok(())
    }

    pub fn release_all_user(&self) -> usize {
        let leases = {
            let mut store = self.store();
            release_all_locked(&mut store, ReleaseReason::UserRelease)
        };
        self.after_change();
        leases.len()
    }

    pub fn set_manual_lamp(&self, on: bool, force: bool) -> Result<(), CoreError> {
        let now = Utc::now();
        {
            let mut store = self.store();
            if on {
                if store.manual.is_some() {
                    return Ok(());
                }
                let blocked =
                    store.prefs.settings.low_battery_protection && store.low_battery_blocked;
                if blocked && !force {
                    return Err(CoreError::LowBattery {
                        percent: store.battery.percent,
                        threshold: store.prefs.settings.low_battery_threshold,
                    });
                }
                if blocked && force {
                    store.low_battery_override = true;
                }
                let active_before = store.tasks.len();
                let hours = i64::from(store.prefs.settings.max_duration_hours);
                if active_before == 0 {
                    store.guarding_since = Some(now);
                }
                store.last_release = None;
                store.screensaver_dismissed = false;
                store.manual = Some(Lease {
                    id: Uuid::new_v4().to_string(),
                    kind: LeaseKind::Manual,
                    session_id: None,
                    label: None,
                    client_name: "Manual".into(),
                    client_version: None,
                    level: TaskLevel::Interactive,
                    started_at: now,
                    expires_at: now + Duration::hours(hours),
                });
            } else {
                let removed = store.manual.take();
                if let Some(lease) = removed {
                    if store.tasks.is_empty() {
                        store.guarding_since = None;
                        store.last_release = Some(ReleaseRecord {
                            at: Utc::now(),
                            reason: ReleaseReason::UserRelease,
                            tasks: vec![lease],
                        });
                    }
                    store.low_battery_override = false;
                }
            }
        }
        self.after_change();
        Ok(())
    }

    pub fn update_settings(&self, settings: Settings) {
        let settings = settings.sanitized();
        let mut released = Vec::new();
        let mut should_notify_battery = false;
        {
            let mut store = self.store();
            store.prefs.settings = settings.clone();
            if !settings.low_battery_protection {
                store.low_battery_blocked = false;
                store.low_battery_override = false;
            }
            let battery = store.battery.clone();
            let breaching = settings.low_battery_protection
                && battery.on_battery
                && battery
                    .percent
                    .map(|pct| pct <= settings.low_battery_threshold)
                    == Some(true);
            if breaching {
                let active = !store.tasks.is_empty() || store.manual.is_some();
                if active {
                    released = release_low_battery_locked(&mut store);
                    store.low_battery_blocked = true;
                    should_notify_battery = !released.is_empty();
                } else {
                    store.low_battery_blocked = true;
                }
            } else if !battery.on_battery
                || battery
                    .percent
                    .map(|pct| pct >= settings.low_battery_threshold.saturating_add(5))
                    .unwrap_or(true)
            {
                store.low_battery_blocked = false;
                store.low_battery_override = false;
            }
        }
        self.persist_prefs();
        self.after_change();
        if should_notify_battery {
            self.notify_low_battery(released.len());
        }
    }

    pub fn reset_settings(&self) -> Settings {
        let defaults = Settings::default();
        self.update_settings(defaults.clone());
        defaults
    }

    pub fn set_update(&self, update: Option<UpdateInfo>) {
        {
            let mut store = self.store();
            store.update = update;
        }
        self.after_change();
    }

    pub fn timeout_check(&self) -> TimeoutOutcome {
        let now = Utc::now();
        let mut expired: Vec<Lease> = Vec::new();
        let settings;
        {
            let mut store = self.store();
            store.tasks.retain(|task| {
                if task.expires_at <= now {
                    expired.push(task.clone());
                    false
                } else {
                    true
                }
            });
            if let Some(manual) = store.manual.as_ref() {
                if manual.expires_at <= now {
                    expired.push(manual.clone());
                    store.manual = None;
                }
            }
            if !expired.is_empty() {
                expired.sort_by_key(|lease| lease.started_at);
                if store.tasks.is_empty() && store.manual.is_none() {
                    store.guarding_since = None;
                    store.last_release = Some(ReleaseRecord {
                        at: now,
                        reason: ReleaseReason::Timeout,
                        tasks: expired.clone(),
                    });
                }
            }
            settings = store.prefs.settings.clone();
        }
        if !expired.is_empty() {
            self.after_change();
        }
        TimeoutOutcome {
            leases: expired,
            max_hours: settings.max_duration_hours,
        }
    }

    pub fn screen_lock_check(&self) -> bool {
        let locked = platform::screen_locked();
        {
            let mut store = self.store();
            if locked == store.screen_locked {
                return false;
            }
            store.screen_locked = locked;
            if locked
                && store.prefs.settings.release_on_lock
                && (!store.tasks.is_empty() || store.manual.is_some())
            {
                release_interactive_locked(&mut store);
            }
        }
        self.after_change();
        true
    }

    pub fn poll_battery(&self) -> BatteryOutcome {
        let info = platform::read_battery();
        let mut outcome = BatteryOutcome {
            threshold: 0,
            percent: info.percent,
            ..Default::default()
        };
        {
            let mut store = self.store();
            let settings = store.prefs.settings.clone();
            outcome.threshold = settings.low_battery_threshold;
            if info != store.battery {
                outcome.changed = true;
                store.battery = info.clone();
            }
            let breaching = settings.low_battery_protection
                && info.on_battery
                && info
                    .percent
                    .map(|pct| pct <= settings.low_battery_threshold)
                    .unwrap_or(false);
            if breaching {
                if !store.low_battery_blocked {
                    store.low_battery_blocked = true;
                    outcome.changed = true;
                }
                let active = !store.tasks.is_empty() || store.manual.is_some();
                if active {
                    let released = release_low_battery_locked(&mut store);
                    if !released.is_empty() {
                        outcome.changed = true;
                        outcome.released = released;
                    }
                }
            } else {
                let recovered = !info.on_battery
                    || info
                        .percent
                        .map(|pct| pct >= settings.low_battery_threshold.saturating_add(5))
                        .unwrap_or(true)
                    || !settings.low_battery_protection;
                if recovered && (store.low_battery_blocked || store.low_battery_override) {
                    store.low_battery_blocked = false;
                    store.low_battery_override = false;
                    outcome.changed = true;
                }
            }
            outcome.percent = info.percent;
        }
        if outcome.changed {
            self.after_change();
        }
        outcome
    }

    pub fn refresh_battery(&self) {
        let info = platform::read_battery();
        let changed = {
            let mut store = self.store();
            if store.battery == info {
                false
            } else {
                store.battery = info;
                true
            }
        };
        if changed {
            self.after_change();
        }
    }

    pub fn expire_sessions(&self) -> bool {
        let now = Utc::now();
        let mut expired_ids = Vec::new();
        let mut removed = Vec::new();
        let changed;
        {
            let mut store = self.store();
            for session in &store.sessions {
                if (now - session.last_seen).num_seconds() > SESSION_TIMEOUT_SECS {
                    expired_ids.push(session.id.clone());
                }
            }
            if expired_ids.is_empty() {
                return false;
            }
            store
                .sessions
                .retain(|session| !expired_ids.contains(&session.id));
            store.tasks.retain(|task| {
                if task
                    .session_id
                    .as_ref()
                    .map(|id| expired_ids.contains(id))
                    .unwrap_or(false)
                {
                    removed.push(task.clone());
                    false
                } else {
                    true
                }
            });
            if !removed.is_empty() {
                finish_if_idle(&mut store, ReleaseReason::SessionClosed, removed.clone());
            }
            changed = true;
        }
        if changed {
            self.after_change();
        }
        true
    }

    pub fn agent_status(&self, session_id: &str) -> Result<AgentStatus, CoreError> {
        let now = Utc::now();
        let store = self.store();
        if !store
            .sessions
            .iter()
            .any(|session| session.id == session_id)
        {
            return Err(CoreError::SessionNotFound);
        }
        let session_tasks: Vec<LeaseView> = store
            .tasks
            .iter()
            .filter(|task| task.session_id.as_deref() == Some(session_id))
            .map(|task| view(task, now))
            .collect();
        Ok(AgentStatus {
            guarding: !store.tasks.is_empty() || store.manual.is_some(),
            active_leases: store.tasks.len() + usize::from(store.manual.is_some()),
            session_tasks,
            manual_lamp: store.manual.is_some(),
            effective_level: effective_level(&store),
            battery: store.battery.clone(),
            screen_locked: store.screen_locked,
            max_duration_hours: store.prefs.settings.max_duration_hours,
            low_battery_blocked: store.low_battery_blocked,
            nearest_expiry_seconds: store
                .tasks
                .iter()
                .chain(store.manual.iter())
                .map(|lease| (lease.expires_at - now).num_seconds().max(0))
                .min(),
        })
    }

    pub fn notify_low_battery(&self, released: usize) {
        let language = self.language();
        let (threshold, percent) = {
            let store = self.store();
            (
                store.prefs.settings.low_battery_threshold,
                store.battery.percent.unwrap_or(0),
            )
        };
        let body = if language == Language::Zh {
            format!(
                "电量 {percent}% 低于 {threshold}% 保护阈值，已释放 {released} 个任务。接通电源后可重新开始任务。"
            )
        } else {
            format!(
                "Battery {percent}% is below the {threshold}% protection threshold. {released} task(s) were released. Connect power to start new tasks."
            )
        };
        self.notify(
            if language == Language::Zh {
                "守烛 · 低电量保护"
            } else {
                "Vigil · Low battery"
            },
            &body,
        );
    }

    pub fn notify_timeout(&self, outcome: &TimeoutOutcome) {
        if outcome.leases.is_empty() {
            return;
        }
        let language = self.language();
        let count = outcome.leases.len();
        let label = outcome
            .leases
            .first()
            .and_then(|lease| lease.label.clone())
            .unwrap_or_else(|| {
                if language == Language::Zh {
                    "任务".into()
                } else {
                    "Task".into()
                }
            });
        let body = if language == Language::Zh {
            if count == 1 {
                format!(
                    "「{label}」已超过 {} 小时，守烛已自动释放。",
                    outcome.max_hours
                )
            } else {
                format!(
                    "{count} 个任务已超过 {} 小时，守烛已自动释放。",
                    outcome.max_hours
                )
            }
        } else if count == 1 {
            format!(
                "“{label}” exceeded the {} hour limit and was released.",
                outcome.max_hours
            )
        } else {
            format!(
                "{count} tasks exceeded the {} hour limit and were released.",
                outcome.max_hours
            )
        };
        self.notify(
            if language == Language::Zh {
                "守烛 · 任务超时"
            } else {
                "Vigil · Task timeout"
            },
            &body,
        );
    }

    pub fn notify_task_started(&self, task: &LeaseView) {
        let language = self.language();
        let label = task.label.clone().unwrap_or_else(|| {
            if language == Language::Zh {
                "任务".into()
            } else {
                "Task".into()
            }
        });
        let (title, body) = if language == Language::Zh {
            (
                "守烛 · 任务已开始",
                format!(
                    "「{label}」· {} 已开始，正在{}。",
                    task.client_name,
                    level_text(language, task.level)
                ),
            )
        } else {
            (
                "Vigil · Task started",
                format!(
                    "“{label}” · {} started. {}.",
                    task.client_name,
                    level_text(language, task.level)
                ),
            )
        };
        self.notify(title, &body);
    }

    pub fn notify_tasks_ended(&self, leases: &[Lease], active_after: usize) {
        if leases.is_empty() {
            return;
        }
        let language = self.language();
        let count = leases.len();
        let title = if language == Language::Zh {
            "守烛 · 任务已结束"
        } else {
            "Vigil · Task ended"
        };
        let body = if count == 1 {
            let label = display_label(&leases[0], language);
            match (language, active_after) {
                (Language::Zh, 0) => {
                    format!("「{label}」已结束，守烛已熄灭，系统可按设置休眠。")
                }
                (Language::Zh, remaining) => {
                    format!("「{label}」已结束，还有 {remaining} 个任务在持灯。")
                }
                (_, 0) => {
                    format!(
                        "“{label}” finished. The lamp is out; the system may sleep as configured."
                    )
                }
                (_, remaining) => {
                    format!("“{label}” finished. {remaining} task(s) still holding the lamp.")
                }
            }
        } else if language == Language::Zh {
            if active_after == 0 {
                format!("{count} 个任务已结束，守烛已熄灭。")
            } else {
                format!("{count} 个任务已结束，还有 {active_after} 个任务在持灯。")
            }
        } else if active_after == 0 {
            format!("{count} tasks ended. The lamp is out.")
        } else {
            format!("{count} tasks ended. {active_after} task(s) still holding the lamp.")
        };
        self.notify(title, &body);
    }

    fn notify(&self, title: &str, body: &str) {
        let enabled = self.store().prefs.settings.notifications;
        if !enabled {
            return;
        }
        if let Some(app) = self.app.get() {
            let _ = app
                .notification()
                .builder()
                .title(title.to_string())
                .body(body.to_string())
                .show();
        }
    }

    pub fn mark_clean_exit(&self) {
        self.stop_guard();
        self.persist_runtime(true);
    }

    pub fn prefs(&self) -> Preferences {
        self.store().prefs.clone()
    }

    pub fn active_count(&self) -> usize {
        let store = self.store();
        store.tasks.len() + usize::from(store.manual.is_some())
    }

    pub fn auto_screensaver_open(&self) -> bool {
        self.store().auto_screensaver_open
    }

    pub fn set_auto_screensaver_open(&self, open: bool) {
        let mut store = self.store();
        store.auto_screensaver_open = open;
    }

    /// 用户主动退出屏保：本轮任务期间不再自动进入。
    pub fn dismiss_screensaver(&self) {
        let mut store = self.store();
        store.auto_screensaver_open = false;
        store.screensaver_dismissed = true;
    }

    pub fn auto_screensaver_tick(&self) {
        let (open, dismissed, eligible) = {
            let mut store = self.store();
            if store.tasks.is_empty() && store.manual.is_none() {
                // 本轮持灯结束，下一次任务可以重新启用自动屏保。
                store.screensaver_dismissed = false;
            }
            (
                store.auto_screensaver_open,
                store.screensaver_dismissed,
                screensaver_eligible(&store),
            )
        };

        let main_open = self
            .app()
            .map(|app| {
                app.get_webview_window(crate::windows::SCREENSAVER_MAIN)
                    .is_some()
            })
            .unwrap_or(false);

        if open {
            if !main_open {
                self.set_auto_screensaver_open(false);
                return;
            }
            if !eligible {
                self.set_auto_screensaver_open(false);
                if let Some(app) = self.app().cloned() {
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        crate::windows::close_screensaver_auto(&handle);
                    });
                }
            }
            return;
        }

        // 手动打开的屏保不归自动逻辑管理，避免被任务结束意外关闭。
        if dismissed || !eligible || main_open {
            return;
        }

        let idle_minutes = self.store().prefs.settings.screensaver_idle_minutes;
        if platform::idle_seconds() < f64::from(idle_minutes) * 60.0 {
            return;
        }

        if let Some(app) = self.app().cloned() {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                crate::windows::open_screensaver_auto(&handle);
            });
        }
    }
}

fn finish_if_idle(store: &mut Store, reason: ReleaseReason, tasks: Vec<Lease>) {
    if store.tasks.is_empty() && store.manual.is_none() {
        store.guarding_since = None;
        if !tasks.is_empty() {
            store.last_release = Some(ReleaseRecord {
                at: Utc::now(),
                reason,
                tasks,
            });
        }
    }
}

fn release_all_locked(store: &mut Store, reason: ReleaseReason) -> Vec<Lease> {
    let mut leases: Vec<Lease> = store.tasks.drain(..).collect();
    if let Some(manual) = store.manual.take() {
        leases.push(manual);
    }
    if !leases.is_empty() {
        store.guarding_since = None;
        store.low_battery_override = false;
        store.last_release = Some(ReleaseRecord {
            at: Utc::now(),
            reason,
            tasks: leases.clone(),
        });
    }
    leases
}

/// 锁屏只释放需要解锁的任务；后台与亮屏任务不受影响。
fn release_interactive_locked(store: &mut Store) -> Vec<Lease> {
    let mut leases = Vec::new();
    store.tasks.retain(|task| {
        if task.level == TaskLevel::Interactive {
            leases.push(task.clone());
            false
        } else {
            true
        }
    });
    if let Some(manual) = store.manual.take() {
        leases.push(manual);
        store.low_battery_override = false;
    }
    if !leases.is_empty() {
        if store.tasks.is_empty() && store.manual.is_none() {
            store.guarding_since = None;
        }
        store.last_release = Some(ReleaseRecord {
            at: Utc::now(),
            reason: ReleaseReason::ScreenLocked,
            tasks: leases.clone(),
        });
    }
    leases
}

fn release_low_battery_locked(store: &mut Store) -> Vec<Lease> {
    let mut leases: Vec<Lease> = store.tasks.drain(..).collect();
    if !store.low_battery_override {
        if let Some(manual) = store.manual.take() {
            leases.push(manual);
        }
    }
    if !leases.is_empty() {
        if store.tasks.is_empty() && store.manual.is_none() {
            store.guarding_since = None;
            store.low_battery_override = false;
        }
        store.last_release = Some(ReleaseRecord {
            at: Utc::now(),
            reason: ReleaseReason::LowBattery,
            tasks: leases.clone(),
        });
    }
    leases
}

fn effective_level(store: &Store) -> Option<TaskLevel> {
    store
        .tasks
        .iter()
        .map(|lease| lease.level)
        .chain(store.manual.iter().map(|lease| lease.level))
        .max()
}

/// 自动屏保只对需要亮屏的任务生效，并且只在接电源时启用。
fn screensaver_eligible(store: &Store) -> bool {
    let level = effective_level(store);
    store.prefs.settings.auto_screensaver
        && !store.screen_locked
        && !store.battery.on_battery
        && !store.low_battery_blocked
        && level
            .map(|value| value >= TaskLevel::Screen)
            .unwrap_or(false)
}

fn display_label(lease: &Lease, language: Language) -> String {
    lease.label.clone().unwrap_or_else(|| {
        if language == Language::Zh {
            "任务".into()
        } else {
            "Task".into()
        }
    })
}

fn level_text(language: Language, level: TaskLevel) -> &'static str {
    match (language, level) {
        (Language::Zh, TaskLevel::Background) => "保持系统唤醒",
        (Language::Zh, TaskLevel::Screen) => "保持屏幕点亮",
        (Language::Zh, TaskLevel::Interactive) => "保持屏幕点亮与解锁",
        (_, TaskLevel::Background) => "Keeping the system awake",
        (_, TaskLevel::Screen) => "Keeping the screen on",
        (_, TaskLevel::Interactive) => "Keeping the screen on and unlocked",
    }
}

fn view(lease: &Lease, now: DateTime<Utc>) -> LeaseView {
    LeaseView {
        id: lease.id.clone(),
        kind: lease.kind,
        label: lease.label.clone(),
        client_name: lease.client_name.clone(),
        client_version: lease.client_version.clone(),
        level: lease.level,
        started_at: lease.started_at,
        expires_at: lease.expires_at,
        remaining_seconds: (lease.expires_at - now).num_seconds().max(0),
        max_duration_seconds: (lease.expires_at - lease.started_at).num_seconds().max(0),
    }
}

fn validate_label(label: Option<String>) -> Result<Option<String>, CoreError> {
    let Some(value) = label else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_LABEL_CHARS {
        return Err(CoreError::InvalidArgument(format!(
            "label must be {MAX_LABEL_CHARS} characters or fewer."
        )));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(CoreError::InvalidArgument(
            "label must not contain control characters.".into(),
        ));
    }
    Ok(Some(trimmed.to_string()))
}

fn sanitize_client_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "MCP Client".into();
    }
    trimmed.chars().take(64).collect()
}

pub fn resolve_language(language: Language) -> Language {
    match language {
        Language::System => {
            let locale = sys_locale::get_locale().unwrap_or_default();
            if locale.to_lowercase().starts_with("zh") {
                Language::Zh
            } else {
                Language::En
            }
        }
        other => other,
    }
}

#[cfg(target_os = "windows")]
const BRIDGE_NAME: &str = "vigil-mcp.exe";
#[cfg(not(target_os = "windows"))]
const BRIDGE_NAME: &str = "vigil-mcp";

pub fn bridge_path() -> String {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidate = parent.join(BRIDGE_NAME);
            if candidate.exists() {
                return candidate.to_string_lossy().to_string();
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        PathBuf::from(local)
            .join("Vigil")
            .join(BRIDGE_NAME)
            .to_string_lossy()
            .to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        "/Applications/Vigil.app/Contents/MacOS/vigil-mcp".into()
    }
}

pub fn write_private(path: &Path, value: &serde_json::Value) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&tmp)?;
    let text = serde_json::to_vec_pretty(value)?;
    file.write_all(&text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    drop(file);
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn load_preferences(path: &Path) -> Preferences {
    let Ok(text) = fs::read_to_string(path) else {
        return Preferences::default();
    };
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Preferences::default();
    };
    if let Some(settings) = value
        .get_mut("settings")
        .and_then(|value| value.as_object_mut())
    {
        if !settings.contains_key("defaultTaskLevel") {
            if let Some(display_only) = settings
                .get("displayOnly")
                .and_then(|value| value.as_bool())
            {
                settings.insert(
                    "defaultTaskLevel".to_string(),
                    json!(if display_only {
                        "background"
                    } else {
                        "interactive"
                    }),
                );
            }
        }
        settings.remove("displayOnly");
    }
    let Ok(mut prefs) = serde_json::from_value::<Preferences>(value) else {
        return Preferences::default();
    };
    prefs.settings = prefs.settings.sanitized();
    prefs
}

pub fn read_interruption(runtime_path: &Path) -> Option<Interruption> {
    let text = fs::read_to_string(runtime_path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let clean = value
        .get("cleanShutdown")
        .and_then(|value| value.as_bool())
        .unwrap_or(true);
    let leases = value
        .get("activeLeases")
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    if clean || leases == 0 {
        return None;
    }
    let at = value
        .get("updatedAt")
        .and_then(|value| value.as_str())
        .and_then(|value| value.parse::<DateTime<Utc>>().ok())
        .unwrap_or_else(Utc::now);
    Some(Interruption {
        at,
        task_count: leases as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store {
            prefs: Preferences::default(),
            sessions: Vec::new(),
            tasks: Vec::new(),
            manual: None,
            guarding_since: None,
            battery: BatteryInfo::default(),
            screen_locked: false,
            low_battery_blocked: false,
            low_battery_override: false,
            last_release: None,
            update: None,
            auto_screensaver_open: false,
            screensaver_dismissed: false,
        }
    }

    #[test]
    fn labels_are_validated() {
        assert_eq!(validate_label(None).unwrap(), None);
        assert_eq!(validate_label(Some("  ".into())).unwrap(), None);
        assert_eq!(
            validate_label(Some("  refactor  ".into())).unwrap(),
            Some("refactor".into())
        );
        assert!(validate_label(Some("a".repeat(65))).is_err());
        assert!(validate_label(Some("bad\nlabel".into())).is_err());
    }

    #[test]
    fn release_all_clears_leases_and_records() {
        let now = Utc::now();
        let mut state = store();
        state.tasks.push(Lease {
            id: "t1".into(),
            kind: LeaseKind::Mcp,
            session_id: Some("s1".into()),
            label: Some("work".into()),
            client_name: "Claude".into(),
            client_version: None,
            level: TaskLevel::Background,
            started_at: now,
            expires_at: now + Duration::hours(8),
        });
        state.guarding_since = Some(now);
        let released = release_all_locked(&mut state, ReleaseReason::UserRelease);
        assert_eq!(released.len(), 1);
        assert!(state.tasks.is_empty());
        assert!(state.guarding_since.is_none());
        assert_eq!(
            state.last_release.unwrap().reason,
            ReleaseReason::UserRelease
        );
    }

    #[test]
    fn low_battery_override_keeps_manual_lamp() {
        let now = Utc::now();
        let mut state = store();
        state.tasks.push(Lease {
            id: "t1".into(),
            kind: LeaseKind::Mcp,
            session_id: Some("s1".into()),
            label: Some("work".into()),
            client_name: "Claude".into(),
            client_version: None,
            level: TaskLevel::Background,
            started_at: now,
            expires_at: now + Duration::hours(8),
        });
        state.manual = Some(Lease {
            id: "m1".into(),
            kind: LeaseKind::Manual,
            session_id: None,
            label: None,
            client_name: "Manual".into(),
            client_version: None,
            level: TaskLevel::Interactive,
            started_at: now,
            expires_at: now + Duration::hours(8),
        });
        state.guarding_since = Some(now);
        state.low_battery_override = true;

        let released = release_low_battery_locked(&mut state);
        assert_eq!(released.len(), 1);
        assert!(state.tasks.is_empty());
        assert!(state.manual.is_some());
        assert!(state.guarding_since.is_some());
        assert_eq!(
            state.last_release.as_ref().unwrap().reason,
            ReleaseReason::LowBattery
        );
    }

    #[test]
    fn effective_level_tracks_the_highest_lease() {
        let now = Utc::now();
        let lease = |id: &str, level: TaskLevel| Lease {
            id: id.into(),
            kind: LeaseKind::Mcp,
            session_id: Some("s1".into()),
            label: None,
            client_name: "Claude".into(),
            client_version: None,
            level,
            started_at: now,
            expires_at: now + Duration::hours(8),
        };
        let mut state = store();
        state.tasks.push(lease("bg", TaskLevel::Background));
        state.tasks.push(lease("ui", TaskLevel::Interactive));
        assert_eq!(effective_level(&state), Some(TaskLevel::Interactive));
        state.tasks.retain(|task| task.id != "ui");
        assert_eq!(effective_level(&state), Some(TaskLevel::Background));
        state.tasks.clear();
        assert_eq!(effective_level(&state), None);
    }

    #[test]
    fn screen_lock_releases_only_unlock_dependent_leases() {
        let now = Utc::now();
        let lease = |id: &str, level: TaskLevel| Lease {
            id: id.into(),
            kind: LeaseKind::Mcp,
            session_id: Some("s1".into()),
            label: None,
            client_name: "Claude".into(),
            client_version: None,
            level,
            started_at: now,
            expires_at: now + Duration::hours(8),
        };
        let mut state = store();
        state.tasks.push(lease("bg", TaskLevel::Background));
        state.tasks.push(lease("screen", TaskLevel::Screen));
        state.tasks.push(lease("ui", TaskLevel::Interactive));
        state.manual = Some(Lease {
            id: "m1".into(),
            kind: LeaseKind::Manual,
            session_id: None,
            label: None,
            client_name: "Manual".into(),
            client_version: None,
            level: TaskLevel::Interactive,
            started_at: now,
            expires_at: now + Duration::hours(8),
        });
        state.guarding_since = Some(now);

        let released = release_interactive_locked(&mut state);
        assert_eq!(released.len(), 2);
        assert_eq!(state.tasks.len(), 2);
        assert!(state.manual.is_none());
        assert!(state.guarding_since.is_some());
        assert_eq!(
            state.last_release.as_ref().unwrap().reason,
            ReleaseReason::ScreenLocked
        );

        state.tasks.pop();
        state.tasks.pop();

        let mut only_ui = store();
        only_ui.tasks.push(lease("ui", TaskLevel::Interactive));
        only_ui.guarding_since = Some(now);
        let released = release_interactive_locked(&mut only_ui);
        assert_eq!(released.len(), 1);
        assert!(only_ui.guarding_since.is_none());
    }

    #[test]
    fn auto_screensaver_requires_a_screen_task_and_ac_power() {
        let now = Utc::now();
        let mut state = store();
        state.prefs.settings.auto_screensaver = true;
        state.battery = BatteryInfo {
            present: true,
            percent: Some(80),
            charging: false,
            on_battery: false,
        };
        state.tasks.push(Lease {
            id: "t1".into(),
            kind: LeaseKind::Mcp,
            session_id: Some("s1".into()),
            label: None,
            client_name: "Claude".into(),
            client_version: None,
            level: TaskLevel::Screen,
            started_at: now,
            expires_at: now + Duration::hours(8),
        });

        assert!(screensaver_eligible(&state));
        state.tasks[0].level = TaskLevel::Background;
        assert!(!screensaver_eligible(&state));
        state.tasks[0].level = TaskLevel::Screen;
        state.battery.on_battery = true;
        assert!(!screensaver_eligible(&state));
        state.battery.on_battery = false;
        state.prefs.settings.auto_screensaver = false;
        assert!(!screensaver_eligible(&state));
    }

    #[test]
    fn screensaver_idle_minutes_are_clamped() {
        let settings = Settings {
            screensaver_idle_minutes: 0,
            ..Settings::default()
        };
        assert_eq!(settings.sanitized().screensaver_idle_minutes, 1);

        let settings = Settings {
            screensaver_idle_minutes: 90,
            ..Settings::default()
        };
        assert_eq!(settings.sanitized().screensaver_idle_minutes, 60);
    }
}

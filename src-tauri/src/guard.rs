use std::time::{Duration, Instant};

use crate::model::TaskLevel;

const ACTIVITY_INTERVAL: Duration = Duration::from_secs(60);

/// 跨平台电力断言后端：macOS 用 caffeinate 子进程，
/// Windows 用 SetThreadExecutionState 专用线程。
#[cfg(target_os = "macos")]
mod backend {
    use std::process::{Child, Command};

    use super::*;

    const CAFFEINATE: &str = "/usr/bin/caffeinate";

    #[derive(Default)]
    pub struct Backend {
        child: Option<Child>,
    }

    impl Backend {
        pub fn ensure(&mut self, level: TaskLevel) {
            let exited = self
                .child
                .as_mut()
                .map(|child| child.try_wait().ok().flatten().is_some())
                .unwrap_or(false);
            if exited {
                self.child = None;
            }
            if self.child.is_none() {
                let pid = std::process::id().to_string();
                let result = Command::new(CAFFEINATE)
                    .args(assertion_flags(level))
                    .args(["-w", &pid])
                    .spawn();
                match result {
                    Ok(child) => self.child = Some(child),
                    Err(error) => eprintln!("vigil: failed to start power assertion: {error}"),
                }
            }
        }

        pub fn stop(&mut self) {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }

        pub fn touch_activity(&self) {
            // caffeinate -u 重置用户活跃计时器，避免屏幕因空闲而变暗。
            let _ = Command::new(CAFFEINATE).args(["-u", "-t", "1"]).spawn();
        }
    }

    /// background 只阻止系统睡眠；screen 与 interactive 都保持屏幕点亮。
    fn assertion_flags(level: TaskLevel) -> &'static [&'static str] {
        match level {
            TaskLevel::Background => &["-i"],
            TaskLevel::Screen | TaskLevel::Interactive => &["-d", "-i"],
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn level_maps_to_the_expected_assertions() {
            assert_eq!(assertion_flags(TaskLevel::Background), ["-i"]);
            assert_eq!(assertion_flags(TaskLevel::Screen), ["-d", "-i"]);
            assert_eq!(assertion_flags(TaskLevel::Interactive), ["-d", "-i"]);
        }
    }
}

#[cfg(target_os = "windows")]
mod backend {
    use std::sync::mpsc::{self, RecvTimeoutError, Sender};
    use std::thread::JoinHandle;

    use super::*;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }

    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
    const ES_CONTINUOUS: u32 = 0x8000_0000;
    // 周期性地重新断言，避免被其它电源策略覆盖。
    const REASSERT_INTERVAL: Duration = Duration::from_secs(30);

    enum Command {
        Assert(TaskLevel),
        Stop,
    }

    #[derive(Default)]
    pub struct Backend {
        worker: Option<(Sender<Command>, JoinHandle<()>)>,
    }

    impl Backend {
        pub fn ensure(&mut self, level: TaskLevel) {
            if let Some((sender, _)) = &self.worker {
                let _ = sender.send(Command::Assert(level));
                return;
            }
            let (sender, receiver) = mpsc::channel();
            let handle = std::thread::spawn(move || {
                let mut current = level;
                apply(current);
                loop {
                    match receiver.recv_timeout(REASSERT_INTERVAL) {
                        Ok(Command::Assert(next)) => {
                            current = next;
                            apply(current);
                        }
                        Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => apply(current),
                    }
                }
                clear();
            });
            self.worker = Some((sender, handle));
        }

        pub fn stop(&mut self) {
            if let Some((sender, handle)) = self.worker.take() {
                let _ = sender.send(Command::Stop);
                let _ = handle.join();
            }
        }

        /// SetThreadExecutionState 已经持续生效，不需要额外的活跃唤醒。
        pub fn touch_activity(&self) {}

        fn apply(level: TaskLevel) {
            let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
            if matches!(level, TaskLevel::Screen | TaskLevel::Interactive) {
                flags |= ES_DISPLAY_REQUIRED;
            }
            unsafe {
                SetThreadExecutionState(flags);
            }
        }

        fn clear() {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod backend {
    use super::*;

    #[derive(Default)]
    pub struct Backend;

    impl Backend {
        pub fn ensure(&mut self, _level: TaskLevel) {}
        pub fn stop(&mut self) {}
        pub fn touch_activity(&self) {}
    }
}

pub struct GuardEngine {
    backend: backend::Backend,
    level: TaskLevel,
    last_activity: Option<Instant>,
    guard_transitioned: bool,
}

impl Default for GuardEngine {
    fn default() -> Self {
        Self {
            backend: backend::Backend::default(),
            level: TaskLevel::Interactive,
            last_activity: None,
            guard_transitioned: true,
        }
    }
}

impl GuardEngine {
    pub fn sync(&mut self, active: bool, level: TaskLevel) {
        if !active {
            self.stop();
            self.last_activity = None;
            self.guard_transitioned = true;
            return;
        }
        if self.level != level {
            self.level = level;
            self.last_activity = None;
            // 断言参数变了，重建底层断言让新参数立即生效。
            self.backend.stop();
        }
        self.backend.ensure(self.level);
        if self.guard_transitioned {
            self.guard_transitioned = false;
            self.last_activity = None;
        }
    }

    pub fn tick_activity(&mut self, active: bool, level: TaskLevel) {
        if !active || level != TaskLevel::Interactive {
            return;
        }
        let due = self
            .last_activity
            .map(|at| at.elapsed() >= ACTIVITY_INTERVAL)
            .unwrap_or(true);
        if due {
            self.backend.touch_activity();
            self.last_activity = Some(Instant::now());
        }
    }

    pub fn stop(&mut self) {
        self.backend.stop();
    }
}

impl Drop for GuardEngine {
    fn drop(&mut self) {
        self.stop();
    }
}

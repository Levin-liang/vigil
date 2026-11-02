export type Lang = "zh" | "en";

const zh = {
  brand: "守烛",
  brandEn: "VIGIL",
  guarding: "守护中",
  idle: "未守护",
  paused: "守护已暂停",
  holdingCode: "HOLDING",
  idleCode: "IDLE",
  pausedCode: "PAUSED",
  pillPaused: "低电量保护",
  close: "关闭",

  settingsTitle: "守烛 · 设置",
  settingsNavGeneral: "常规",
  settingsNavGuard: "守护",
  settingsNavConnect: "接入",
  settingsNavAbout: "关于",

  agentsCount: "{count} 个智能体",
  manualCount: "{count} 盏手动灯",
  holdingFor: "已持续 {duration}",
  systemMaySleep: "系统将按设置休眠",
  releasedCount: "已释放 {count} 个任务",
  nearestExpiry: "最近到期",
  lastRelease: "最近释放",
  releasedAt: "释放于",
  dash: "—",

  sectionHolding: "持灯中",
  sectionReleased: "已释放",
  sectionSessions: "待命会话",
  tagMcp: "MCP",
  tagManual: "手动",
  tagReleased: "已释放",
  manualTitle: "手动持灯",
  manualSubtitle: "无任务，保持屏幕常亮",
  sessionTitle: "{name} 会话",
  sessionSubIdle: "已连接 · 尚未领取任务",
  sessionSubTasks: "已连接 · {count} 个任务",
  sessionWaiting: "待命",

  endAction: "结束",
  releaseAll: "全部释放",
  settingsAction: "设置",
  extinguish: "吹灭",
  manualLamp: "手动点灯",
  guideLink: "查看接入指南",
  emptyTitle: "灯火未点",
  emptyText:
    "当智能体通过 MCP 开始任务时，会自动为你持灯。也可以手动点灯，让屏幕一直亮着。",

  powerBattery:
    "电池 {percent}% · 不会休眠 · {screen} · 低电量阈值 {threshold}%",
  powerCharging: "电源已连接 · 不会休眠 · {screen}",
  powerNoBattery: "无电池 · 不会休眠 · {screen}",
  powerUnknown: "电池状态未知 · 不会休眠 · {screen}",
  screenOn: "屏幕保持点亮",
  screenRest: "允许屏幕熄灭",
  screenUnlocked: "屏幕保持点亮 · 保持解锁",
  overrideNote: "已按你的确认覆盖低电量保护；电量恢复后将自动解除。",

  screensaverTitle: "任务屏保",
  screensaverTasks: "持灯中的任务",
  screensaverRemaining: "剩余",
  screensaverStarted: "始于 {time}",
  screensaverElapsed: "已运行 {duration}",
  screensaverIdleTitle: "灯火未点",
  screensaverIdleText: "当前没有持灯的任务。按 Esc 返回桌面。",
  screensaverExit: "退出屏保",
  screensaverPowerCharging: "电源已连接 · 系统不会休眠",
  screensaverPowerBattery: "电池 {percent}% · 系统不会休眠",
  screensaverPowerUnknown: "电池状态未知 · 系统不会休眠",
  screensaverPowerNone: "无电池 · 系统不会休眠",
  screensaverDimTasks: "{count} 个任务正在持灯",
  screensaverDimIdle: "系统将按设置休眠",

  lowBatteryTitle: "电量 {percent}%，低于 {threshold}% 保护阈值",
  lowBatteryUnknownTitle: "电量低于 {threshold}% 保护阈值",
  lowBatteryText:
    "守烛已释放全部租约，系统可以正常休眠。连接电源后，新的任务会自动恢复持灯。",
  adjustThreshold: "调整低电量保护",
  screenLockedTitle: "屏幕已锁定，守护仍在继续",
  screenLockedText: "设置中关闭了“锁屏时释放”，因此任务仍保持持灯。",
  nearLimitTitle: "有灯即将到达时长上限",
  nearLimitText: "最近一盏灯将在 {time} 后自动熄灭，可在设置中延长单任务上限。",
  interruptedTitle: "上次守烛意外中断",
  interruptedText:
    "检测到 App 上次未正常退出，{count} 个任务已失效。若仍需常亮，请重新点灯。",
  dismiss: "知道了",
  updateTitle: "新版本 {version} 可用",
  updateText: "可在设置中安装更新，不会影响当前任务。",
  updateAction: "查看更新",

  lowBatteryConfirmTitle: "电量较低，仍要点灯？",
  lowBatteryConfirmText:
    "当前电量低于 {threshold}% 保护阈值。继续持灯可能加快耗电。",
  cancel: "取消",
  forceLight: "仍然点灯",

  releaseTitle: "释放全部灯？",
  releaseText:
    "将结束 {count} 个正在持灯的租约。智能体可以再次发起新任务。",
  quitTitle: "退出守烛？",
  quitText:
    "还有 {count} 个任务正在持灯。退出后会立即释放全部租约，并允许系统按设置休眠。",
  summaryHolding: "持灯中的任务",
  summaryManual: "其中手动灯",
  summaryAfterRelease: "释放后系统",
  summaryAfterQuit: "退出后系统",
  summaryCanSleep: "可以休眠",
  summaryUnitTasks: "{count} 个",
  summaryUnitManual: "{count} 盏",
  releaseConfirmAction: "释放并关闭",
  quitConfirmAction: "退出并释放",

  settingsGeneralTitle: "常规",
  settingsGeneralDesc: "语言、登录启动与通知偏好。",
  settingsGroupGeneral: "语言与启动",
  settingsLanguageTitle: "界面语言",
  settingsLanguageDesc: "默认跟随系统的首选语言。",
  languageSystem: "跟随系统",
  languageZh: "中文",
  languageEn: "English",
  settingsLaunchTitle: "登录时启动",
  settingsLaunchDesc: "开机后自动驻留菜单栏 / 系统托盘，不打开任何窗口。",
  settingsNotificationsTitle: "任务通知",
  settingsNotificationsDesc:
    "任务开始与结束时各提示一次；超时与低电量释放仍会提醒。",
  settingsAutoUpdateTitle: "自动检查更新",
  settingsAutoUpdateDesc: "通过 GitHub Releases 获取新版本，不上传任何使用数据。",
  settingsGuardTitle: "守护",
  settingsGuardDesc:
    "决定守烛如何替任务保持系统、屏幕和解锁状态，以及电源不足时如何退让。",
  settingsDurationTitle: "最大单任务时长",
  settingsDurationDesc: "到时自动释放，避免忘记关灯。可设置 1–24 小时。",
  settingsGroupDuration: "时长与休眠",
  settingsLevelTitle: "默认睡眠级别",
  settingsLevelDesc:
    "智能体未声明级别时使用。任务可通过 MCP 自行声明 background、screen 或 interactive。",
  levelBackground: "后台运行",
  levelBackgroundDesc:
    "仅阻止系统休眠，屏幕可熄灭、可锁定。适合编译、下载等无需界面的任务。",
  levelScreen: "屏幕常亮",
  levelScreenDesc: "同时阻止屏幕休眠，但系统锁屏策略仍可能生效。",
  levelInteractive: "保持解锁",
  levelInteractiveDesc:
    "阻止系统休眠、屏幕休眠和自动锁屏。适合浏览器与 GUI 自动化。",
  settingsLockReleaseTitle: "锁屏时释放需要解锁的任务",
  settingsLockReleaseDesc:
    "只结束 interactive 级任务与手动灯；后台和亮屏任务继续持灯。",
  settingsBatteryTitle: "低电量自动释放",
  settingsBatteryDesc: "低于阈值时释放全部任务，并拒绝新任务。",
  settingsGroupBattery: "电源保护",
  settingsThresholdTitle: "低电量阈值",
  settingsThresholdDesc: "建议不低于 20%，给保存和收尾留出余量。",
  settingsGroupScreensaver: "任务屏保",
  settingsAutoScreensaverTitle: "空闲时自动进入",
  settingsAutoScreensaverDesc:
    "接电源且有亮屏任务时，空闲超过设定时长后自动显示任务看板；低电量、锁屏或任务结束时退出。",
  settingsScreensaverIdleTitle: "空闲时长",
  settingsScreensaverIdleDesc: "无键鼠输入达到该时长后自动进入。",
  settingsConnectTitle: "接入",
  settingsConnectDesc: "把守烛加入智能体的 MCP 配置。",
  settingsPortLabel: "本地端口",
  settingsConfigLabel: "运行时配置",
  settingsBridgeLabel: "桥接进程",
  settingsDataLabel: "数据目录",
  settingsMcpConfig: "MCP 配置",
  settingsOpenGuide: "打开接入指南",
  settingsAboutTitle: "关于",
  settingsAboutDesc: "守烛是一个开源、无账号、无云同步的小工具。",
  settingsVersionLabel: "版本",
  settingsCheckUpdate: "检查更新",
  settingsChecking: "正在检查…",
  settingsInstallUpdate: "安装更新",
  settingsInstalling: "正在安装…",
  settingsUpToDate: "已是最新版本",
  settingsReset: "恢复默认",
  settingsDone: "完成",
  settingsFooterNote: "设置保存在本机 · 不参与云同步",
  settingsQuit: "退出守烛",

  copy: "复制",
  copied: "已复制",
  hoursValue: "{hours} 小时",
  minutesValue: "{minutes} 分钟",
  percentValue: "{percent}%",

  onboardingEyebrow: "CONNECT · MCP",
  onboardingTitle: "接入智能体",
  onboardingDesc: "三步完成。之后每个任务会自动持灯，无需再打开设置。",
  step1Title: "添加 MCP 服务器",
  step1Text:
    "在 Claude Code、Codex、Cursor 或 Trae 的 MCP 配置中加入守烛。桥接进程会在 App 未运行时自动拉起它。",
  step2Title: "确认连接",
  step2Text: "守烛已经在本机监听，不需要账号或云端密钥。",
  bridgeReady: "已检测到 Bridge 会话 · 127.0.0.1:{port}",
  bridgeWaiting: "等待 Bridge 连接 · 127.0.0.1:{port}",
  refresh: "重新检测",
  step3Title: "开始第一次任务",
  step3Text:
    "智能体调用 begin_task 时自动持灯，任务结束或异常退出时释放。也可以在菜单栏或系统托盘手动点灯。",
  later: "稍后再说",
  startGuarding: "开始守护",
  tagline: "替你持一盏灯，\n等任务跑完。",
  onboardingMeta: "菜单栏 / 系统托盘\nOPEN SOURCE · MIT",

  errorGeneric: "操作失败，请重试。",
  errorUpdate: "更新失败：{message}",
  errorLowBattery: "电量低于保护阈值，无法点灯。",
  loading: "正在读取状态…",

  releaseCompleted: "已完成",
  releaseSessionClosed: "会话已断开",
  releaseTimeout: "到达上限",
  releaseLowBattery: "低电量保护",
  releaseUserRelease: "手动释放",
  releaseScreenLocked: "锁屏释放",
} as const;

export type Dict = Record<keyof typeof zh, string>;

const en: Dict = {
  brand: "Vigil",
  brandEn: "VIGIL",
  guarding: "Guarding",
  idle: "Not guarding",
  paused: "Guard paused",
  holdingCode: "HOLDING",
  idleCode: "IDLE",
  pausedCode: "PAUSED",
  pillPaused: "Low battery",
  close: "Close",

  settingsTitle: "Vigil · Settings",
  settingsNavGeneral: "General",
  settingsNavGuard: "Guarding",
  settingsNavConnect: "Connect",
  settingsNavAbout: "About",

  agentsCount: "{count} agents",
  manualCount: "{count} manual",
  holdingFor: "Holding for {duration}",
  systemMaySleep: "System may sleep",
  releasedCount: "Released {count} tasks",
  nearestExpiry: "Nearest expiry",
  lastRelease: "Last release",
  releasedAt: "Released at",
  dash: "—",

  sectionHolding: "Holding",
  sectionReleased: "Released",
  sectionSessions: "Waiting sessions",
  tagMcp: "MCP",
  tagManual: "Manual",
  tagReleased: "Released",
  manualTitle: "Manual lamp",
  manualSubtitle: "No task, keep the screen awake",
  sessionTitle: "{name} session",
  sessionSubIdle: "Connected · no task yet",
  sessionSubTasks: "Connected · {count} tasks",
  sessionWaiting: "Waiting",

  endAction: "End",
  releaseAll: "Release all",
  settingsAction: "Settings",
  extinguish: "Blow out",
  manualLamp: "Light the lamp",
  guideLink: "View setup guide",
  emptyTitle: "The lamp is unlit",
  emptyText:
    "When an agent starts a task through MCP, Vigil holds the lamp for you. You can also light it manually to keep the screen awake.",

  powerBattery:
    "Battery {percent}% · No sleep · {screen} · Low battery at {threshold}%",
  powerCharging: "Power connected · No sleep · {screen}",
  powerNoBattery: "No battery · No sleep · {screen}",
  powerUnknown: "Battery unknown · No sleep · {screen}",
  screenOn: "Screen stays on",
  screenRest: "Screen may turn off",
  screenUnlocked: "Screen on · unlocked",
  overrideNote: "Low battery protection is overridden as you confirmed; it clears once power recovers.",

  screensaverTitle: "Task screen",
  screensaverTasks: "Tasks holding the lamp",
  screensaverRemaining: "left",
  screensaverStarted: "Started {time}",
  screensaverElapsed: "Running {duration}",
  screensaverIdleTitle: "The lamp is unlit",
  screensaverIdleText:
    "No tasks are holding the lamp. Press Esc to return to the desktop.",
  screensaverExit: "Exit task screen",
  screensaverPowerCharging: "Power connected · System stays awake",
  screensaverPowerBattery: "Battery {percent}% · System stays awake",
  screensaverPowerUnknown: "Battery unknown · System stays awake",
  screensaverPowerNone: "No battery · System stays awake",
  screensaverDimTasks: "{count} tasks holding the lamp",
  screensaverDimIdle: "System may sleep as configured",

  lowBatteryTitle: "Battery {percent}% is below the {threshold}% threshold",
  lowBatteryUnknownTitle: "Battery is below the {threshold}% threshold",
  lowBatteryText:
    "Vigil released every lease so the system can sleep. New tasks will hold the lamp again once power is connected.",
  adjustThreshold: "Adjust protection",
  screenLockedTitle: "Screen locked, still guarding",
  screenLockedText:
    "Release on lock is off, so active tasks keep holding the lamp.",
  nearLimitTitle: "A task is nearing its limit",
  nearLimitText:
    "The nearest lamp turns off in {time}. You can extend the task limit in Settings.",
  interruptedTitle: "Vigil stopped unexpectedly last time",
  interruptedText:
    "{count} tasks were lost when the app did not exit cleanly. Light the lamp again if you still need it.",
  dismiss: "Got it",
  updateTitle: "Version {version} is available",
  updateText:
    "Install it from Settings; current tasks are not affected.",
  updateAction: "View update",

  lowBatteryConfirmTitle: "Light the lamp anyway?",
  lowBatteryConfirmText:
    "Battery is below the {threshold}% protection threshold. Keeping the screen awake may drain it faster.",
  cancel: "Cancel",
  forceLight: "Light anyway",

  releaseTitle: "Release every lamp?",
  releaseText:
    "This ends {count} active leases. Agents can start new tasks afterwards.",
  quitTitle: "Quit Vigil?",
  quitText:
    "{count} tasks are still holding the lamp. Quitting releases every lease immediately and lets the system sleep as configured.",
  summaryHolding: "Active tasks",
  summaryManual: "Manual lamps",
  summaryAfterRelease: "After release",
  summaryAfterQuit: "After quit",
  summaryCanSleep: "System may sleep",
  summaryUnitTasks: "{count}",
  summaryUnitManual: "{count}",
  releaseConfirmAction: "Release and close",
  quitConfirmAction: "Quit and release",

  settingsGeneralTitle: "General",
  settingsGeneralDesc: "Language, launch at login and notification preferences.",
  settingsGroupGeneral: "Language & startup",
  settingsLanguageTitle: "Interface language",
  settingsLanguageDesc: "Follows the system language by default.",
  languageSystem: "System",
  languageZh: "中文",
  languageEn: "English",
  settingsLaunchTitle: "Launch at login",
  settingsLaunchDesc:
    "Stay in the menu bar or system tray after login without opening any window.",
  settingsNotificationsTitle: "Task notifications",
  settingsNotificationsDesc:
    "Notify once when a task starts and when it ends; timeouts and low-battery releases still alert.",
  settingsAutoUpdateTitle: "Check for updates automatically",
  settingsAutoUpdateDesc:
    "Fetch releases from GitHub. No usage data is uploaded.",
  settingsGuardTitle: "Guarding",
  settingsGuardDesc:
    "Decide how Vigil holds the system, display and lock state for a task, and how it yields on low power.",
  settingsDurationTitle: "Maximum task duration",
  settingsDurationDesc:
    "Releases automatically when time is up, so a lamp is never forgotten. 1–24 hours.",
  settingsGroupDuration: "Duration & sleep",
  settingsLevelTitle: "Default sleep level",
  settingsLevelDesc:
    "Used when an agent does not declare a level. Tasks can request background, screen or interactive through MCP.",
  levelBackground: "Background",
  levelBackgroundDesc:
    "Only prevent system sleep; the screen may turn off and lock. Best for builds, downloads and other headless tasks.",
  levelScreen: "Screen stays on",
  levelScreenDesc:
    "Also prevent display sleep, though the system lock policy may still apply.",
  levelInteractive: "Stay unlocked",
  levelInteractiveDesc:
    "Prevent system sleep, display sleep and automatic lock. Required for browser and GUI automation.",
  settingsLockReleaseTitle: "Release unlock-dependent tasks on lock",
  settingsLockReleaseDesc:
    "Ends interactive tasks and the manual lamp only; background and screen tasks keep holding.",
  settingsBatteryTitle: "Release on low battery",
  settingsBatteryDesc:
    "Release every task below the threshold and refuse new ones.",
  settingsGroupBattery: "Power protection",
  settingsThresholdTitle: "Low battery threshold",
  settingsThresholdDesc:
    "20% or higher is recommended to leave room for saving work.",
  settingsGroupScreensaver: "Task screen",
  settingsAutoScreensaverTitle: "Enter automatically when idle",
  settingsAutoScreensaverDesc:
    "On AC power with a screen-awake task, show the task board after the configured idle time. Exits on low battery, lock, or when the task ends.",
  settingsScreensaverIdleTitle: "Idle time",
  settingsScreensaverIdleDesc:
    "Time without keyboard or pointer input before entering.",
  settingsConnectTitle: "Connect",
  settingsConnectDesc: "Add Vigil to your agents' MCP configuration.",
  settingsPortLabel: "Local port",
  settingsConfigLabel: "Runtime config",
  settingsBridgeLabel: "Bridge",
  settingsDataLabel: "Data directory",
  settingsMcpConfig: "MCP configuration",
  settingsOpenGuide: "Open setup guide",
  settingsAboutTitle: "About",
  settingsAboutDesc:
    "Vigil is open source, needs no account and never syncs to a cloud.",
  settingsVersionLabel: "Version",
  settingsCheckUpdate: "Check for updates",
  settingsChecking: "Checking…",
  settingsInstallUpdate: "Install update",
  settingsInstalling: "Installing…",
  settingsUpToDate: "You're up to date",
  settingsReset: "Restore defaults",
  settingsDone: "Done",
  settingsFooterNote: "Settings stay on this device · No cloud sync",
  settingsQuit: "Quit Vigil",

  copy: "Copy",
  copied: "Copied",
  hoursValue: "{hours} h",
  minutesValue: "{minutes} min",
  percentValue: "{percent}%",

  onboardingEyebrow: "CONNECT · MCP",
  onboardingTitle: "Connect an agent",
  onboardingDesc:
    "Three steps. After this, every task holds the lamp automatically.",
  step1Title: "Add the MCP server",
  step1Text:
    "Add Vigil to the MCP configuration of Claude Code, Codex, Cursor or Trae. The bridge launches the app when it is not running.",
  step2Title: "Confirm the connection",
  step2Text:
    "Vigil listens on this device. No account or cloud key required.",
  bridgeReady: "Bridge session detected · 127.0.0.1:{port}",
  bridgeWaiting: "Waiting for a bridge connection · 127.0.0.1:{port}",
  refresh: "Check again",
  step3Title: "Start the first task",
  step3Text:
    "The lamp lights when an agent calls begin_task and releases on completion or exit. You can also light it from the menu bar or system tray.",
  later: "Later",
  startGuarding: "Start guarding",
  tagline: "Holds a lamp for you,\nuntil the task is done.",
  onboardingMeta: "MENU BAR / SYSTEM TRAY\nOPEN SOURCE · MIT",

  errorGeneric: "Something went wrong. Please try again.",
  errorUpdate: "Update failed: {message}",
  errorLowBattery: "Battery is below the protection threshold.",
  loading: "Reading state…",

  releaseCompleted: "Completed",
  releaseSessionClosed: "Session closed",
  releaseTimeout: "Time limit",
  releaseLowBattery: "Low battery",
  releaseUserRelease: "Released by you",
  releaseScreenLocked: "Screen locked",
};

export function dict(lang: Lang): Dict {
  return lang === "zh" ? zh : en;
}

export function fill(
  template: string,
  vars: Record<string, string | number>,
): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) => {
    const value = vars[key];
    return value === undefined ? match : String(value);
  });
}

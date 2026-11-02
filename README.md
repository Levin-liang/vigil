<p align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="Vigil app icon" />
</p>

<h1 align="center">Vigil</h1>

<p align="center">
  <strong>Holds a lamp for you, until the task is done.</strong><br />
  A menu bar and system tray app that keeps macOS and Windows awake while AI agents work — over MCP.
</p>

<p align="center">
  <a href="https://github.com/Levin-liang/vigil/releases/latest"><img src="https://img.shields.io/github/v/release/Levin-liang/vigil?style=flat-square" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2013%2B%20%7C%20Windows%2010%2B-blue?style=flat-square" alt="Platforms" />
  <img src="https://img.shields.io/badge/protocol-MCP-black?style=flat-square" alt="MCP" />
  <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square" alt="MIT" />
</p>

<p align="center">English · <a href="README.zh-CN.md">简体中文</a></p>

## Why Vigil

Long-running builds, downloads, browser automation and coding agents share one failure mode: the machine goes to sleep, the screen locks, and the work stops.

Vigil is not another caffeine toggle. It is a small contract between an agent and the operating system:

1. The agent declares that work has begun.
2. Vigil holds a power lease at the requested level.
3. The lease ends explicitly, or automatically when it becomes unsafe to keep it.

Agents get a reliable way to finish their work. You get a visible lamp in the menu bar and a guarantee that your Mac or PC will not be held awake forever.

## Features

- **MCP-native.** `vigil-mcp` is a stdio MCP server exposing `begin_task`, `end_task`, `end_all_tasks` and `get_status`.
- **Three guard levels.** Keep the system awake, keep the display on, or keep the session unlocked for browser and GUI automation.
- **Automatic release.** Leases end when the agent finishes, the MCP session disconnects, the duration limit is reached, the battery gets low, or you release them manually.
- **Safety rails.** Configurable maximum duration, low-battery threshold and lock-screen behavior. When the battery is too low, new tasks are refused.
- **Native and quiet.** Lives in the macOS menu bar or the Windows system tray. No main window, no dock icon on macOS, no account.
- **Local-first.** Settings and task state stay on your machine. No cloud sync, no telemetry, no analytics.
- **Bilingual UI.** English and Simplified Chinese, following the system language.
- **Built-in updates.** Signed with minisign and verified before installation.

## Screenshots

<p align="center">
  <img src="assets/screenshots/popover-active.png" width="360" alt="Vigil menu bar panel guarding two agent tasks" /><br />
  <sub>Menu bar panel</sub>
</p>

<p align="center">
  <img src="assets/screenshots/settings-connect.png" width="680" alt="Vigil Connect settings with an MCP configuration" /><br />
  <sub>MCP connection settings</sub>
</p>

<p align="center">
  <img src="assets/screenshots/settings-guard.png" width="680" alt="Vigil guard settings" /><br />
  <sub>Guard settings</sub>
</p>

## Install

### Download

Grab the latest package from the [Releases](https://github.com/Levin-liang/vigil/releases/latest) page.

- **macOS:** open the DMG and drag `Vigil.app` into `Applications`.
- **Windows:** run the NSIS installer. The default per-user install avoids an UAC prompt.

The builds do not have Apple notarization or Windows code signing yet:

- On macOS, the first launch must be approved with right-click → **Open**.
- On Windows, SmartScreen may show a warning. Choose **More info → Run anyway**.

After the first install, updates are downloaded and verified automatically.

If no build exists for your platform yet, build from source using the steps below.

### Build from source

Prerequisites:

- Node.js 20+
- pnpm 9+
- Rust 1.77+
- Tauri 2 system prerequisites
  - macOS: Xcode Command Line Tools
  - Windows: MSVC build tools and WebView2

```bash
git clone https://github.com/Levin-liang/vigil.git
cd vigil
pnpm install
pnpm tauri dev
```

To produce a release build:

```bash
pnpm tauri build
```

Bundles are written to `src-tauri/target/release/bundle/`.

macOS bundles must be built on macOS and Windows bundles on Windows. The included release workflow builds both.

## Connect your agent

Open **Vigil → Settings → Connect** and copy the generated configuration. This is the safest option because it uses the exact path of the installed bridge.

Or add the server manually.

macOS:

```json
{
  "mcpServers": {
    "vigil": {
      "command": "/Applications/Vigil.app/Contents/MacOS/vigil-mcp"
    }
  }
}
```

Windows:

```json
{
  "mcpServers": {
    "vigil": {
      "command": "C:\\Users\\you\\AppData\\Local\\Vigil\\vigil-mcp.exe"
    }
  }
}
```

If you installed Vigil somewhere else, use the path shown in **Settings → Connect** instead.

Restart your MCP client after changing the configuration. The bridge attempts to launch Vigil automatically if it is not already running.

### What your agent should do

Add a short instruction to your agent or `AGENTS.md`:

```text
Before long-running work, call vigil.begin_task with a label and the least
intrusive level that still lets the work succeed.

When the work completes, fails or is cancelled, call vigil.end_task.
```

Agents see a detailed tool description and the same instruction in the MCP server metadata, so most clients can discover this without extra prompting.

## MCP tools

| Tool | Arguments | Purpose |
| --- | --- | --- |
| `begin_task` | `label?`, `level?` | Start a guarded task and hold a power lease. |
| `end_task` | `taskId?` | Release a task. Omitting `taskId` ends the latest task in this session. |
| `end_all_tasks` | none | Release every task owned by this MCP session. |
| `get_status` | none | Read guard state, active leases, battery, lock state and remaining time. |

### Guard levels

| Level | System sleep | Display sleep | Auto lock | Best for |
| --- | --- | --- | --- | --- |
| `background` | blocked | may happen | may happen | Builds, downloads, headless jobs |
| `screen` | blocked | blocked | may happen | Tasks you want to watch |
| `interactive` | blocked | blocked | blocked where the OS allows | Browser and GUI automation |

On macOS, `background` uses `caffeinate -i`; `screen` and `interactive` add display assertions. `interactive` also resets the user-idle timer every minute so the screen stays unlocked. On Windows, `SetThreadExecutionState` is used, and organizational lock policy may still apply.

If an agent omits `level`, Vigil uses the default level from Settings. The default is `interactive`.

## When a lease ends

Vigil releases a lease when any of the following happens:

- The agent calls `end_task` or `end_all_tasks`.
- The MCP session disconnects and stops sending heartbeats.
- The per-task duration limit is reached. The default is 8 hours, configurable from 1 to 24.
- The battery drops below the threshold. The default is 20%, configurable from 5% to 50%.
- The screen locks, for `interactive` tasks and the manual lamp, when this protection is enabled.
- You release the task from the menu bar, or quit Vigil.

When low-battery protection blocks new work, existing leases are also released so the machine can save power.

## Manual use

You do not need an agent to use Vigil. Open the menu bar or tray panel and light a lamp manually, then choose the guard level. This is useful for presentations, renders, downloads or any job that must not be interrupted.

## How it works

```mermaid
flowchart LR
    A[Agent / MCP client] -->|stdio| B[vigil-mcp]
    B -->|loopback HTTP + bearer token| C[Vigil app]
    C -->|power assertion| D[macOS / Windows]
    C --> E[Menu bar / tray UI]
```

- `vigil-mcp` is a small Rust stdio server bundled next to the app.
- It reads `runtime.json`, connects to the app on `127.0.0.1` using a per-launch bearer token, and registers a session.
- The Tauri app owns all leases, applies the platform power assertion, and releases everything when the safety rules trigger.
- The local API is never exposed outside the loopback interface.

## Development

```bash
pnpm install
pnpm tauri dev
```

Useful checks:

```bash
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml --all-targets
```

Project layout:

| Path | Contents |
| --- | --- |
| `src/` | React 19 + TypeScript UI |
| `src-tauri/src/` | Tauri app, guard engine, HTTP bridge, platform code |
| `src-tauri/src/bin/vigil-mcp.rs` | MCP stdio bridge |
| `scripts/` | Sidecar preparation and icon generation |
| `.github/workflows/` | macOS and Windows release pipeline |

## Privacy

Vigil has no account system, no cloud sync and no telemetry. Task labels, settings and lease state are stored locally:

- macOS: `~/Library/Application Support/com.vigil.desktop`
- Windows: `%APPDATA%\com.vigil.desktop`

The only network request the app makes is the update check against the configured GitHub Releases endpoint.

## Status

Vigil is early-stage software. The core behavior is stable, but interfaces and settings may still change before 1.0.

## Contributing

Issues and pull requests are welcome. For larger changes, open an issue first so the approach can be discussed.

## License

[MIT](LICENSE).

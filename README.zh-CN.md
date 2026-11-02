<p align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="Vigil 应用图标" />
</p>

<h1 align="center">Vigil · 守烛</h1>

<p align="center">
  <strong>替你持一盏灯，等任务跑完。</strong><br />
  为 macOS 与 Windows 打造的菜单栏 / 系统托盘应用，通过 MCP 在智能体工作期间保持系统唤醒。
</p>

<p align="center">
  <a href="https://github.com/Levin-liang/vigil/releases/latest"><img src="https://img.shields.io/github/v/release/Levin-liang/vigil?style=flat-square" alt="最新版本" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2013%2B%20%7C%20Windows%2010%2B-blue?style=flat-square" alt="支持平台" />
  <img src="https://img.shields.io/badge/protocol-MCP-black?style=flat-square" alt="MCP" />
  <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square" alt="MIT" />
</p>

<p align="center"><a href="README.md">English</a> · 简体中文</p>

## 为什么需要守烛

长时间编译、下载、浏览器自动化、编码智能体，都会遇到同一个问题：机器进入睡眠、屏幕锁定，任务随之中断。

守烛不是又一个简单的「防休眠开关」。它更像智能体与操作系统之间的一份小契约：

1. 智能体声明任务开始。
2. 守烛按任务需要的级别持有一份唤醒租约。
3. 任务显式结束，或在继续持灯变得不安全时自动释放。

智能体因此可以可靠地把任务跑完；你则能在菜单栏看到当前持灯的任务，并且不必担心系统被永久占用。

## 功能

- **原生 MCP 支持。** `vigil-mcp` 是一个 stdio MCP 服务，提供 `begin_task`、`end_task`、`end_all_tasks` 与 `get_status`。
- **三档持灯级别。** 只保持系统唤醒、同时保持屏幕点亮，或进一步保持会话解锁，适配浏览器与 GUI 自动化。
- **自动释放。** 任务结束、MCP 会话断开、到达时长上限、电量过低或手动释放时，租约都会结束。
- **安全保护。** 可配置最长时长、低电量阈值与锁屏行为；电量过低时会拒绝新任务。
- **原生且安静。** 常驻 macOS 菜单栏或 Windows 系统托盘，macOS 下不显示 Dock 图标，也不需要账号。
- **本地优先。** 设置与任务状态只保存在本机，没有云同步、遥测或统计。
- **中英双语界面。** 跟随系统语言切换。
- **内置自动更新。** 使用 minisign 签名，安装前校验。

## 界面预览

<p align="center">
  <img src="assets/screenshots/popover-active.png" width="360" alt="守烛菜单栏面板，正在守护两个智能体任务" /><br />
  <sub>菜单栏面板</sub>
</p>

<p align="center">
  <img src="assets/screenshots/settings-connect.png" width="680" alt="守烛的 MCP 接入设置" /><br />
  <sub>MCP 接入设置</sub>
</p>

<p align="center">
  <img src="assets/screenshots/settings-guard.png" width="680" alt="守烛的持灯设置" /><br />
  <sub>持灯设置</sub>
</p>

## 安装

### 下载安装包

从 [Releases](https://github.com/Levin-liang/vigil/releases/latest) 页面下载最新版本。

- **macOS：** 打开 DMG，将 `Vigil.app` 拖入 `Applications`。
- **Windows：** 运行 NSIS 安装包。默认按用户安装，不会触发 UAC。

目前构建产物尚未做 Apple 公证或 Windows 代码签名：

- macOS 首次打开需要右键 →「打开」。
- Windows 可能触发 SmartScreen，选择「更多信息 → 仍要运行」。

完成首次安装后，后续更新会自动下载并在安装前验签。

如果 Releases 中还没有对应平台的安装包，可以按下面的步骤从源码构建。

### 从源码构建

前置依赖：

- Node.js 20+
- pnpm 9+
- Rust 1.77+
- Tauri 2 所需系统依赖
  - macOS：Xcode Command Line Tools
  - Windows：MSVC 构建工具与 WebView2

```bash
git clone https://github.com/Levin-liang/vigil.git
cd vigil
pnpm install
pnpm tauri dev
```

构建正式产物：

```bash
pnpm tauri build
```

安装包输出在 `src-tauri/target/release/bundle/`。

macOS 安装包需要在 macOS 上构建，Windows 安装包需要在 Windows 上构建。仓库内置的发布流水线会分别完成两者。

## 接入智能体

打开 **守烛 → 设置 → 接入**，直接复制生成的配置。这里显示的是实际安装路径，最不容易出错。

也可以手动添加。

macOS：

```json
{
  "mcpServers": {
    "vigil": {
      "command": "/Applications/Vigil.app/Contents/MacOS/vigil-mcp"
    }
  }
}
```

Windows：

```json
{
  "mcpServers": {
    "vigil": {
      "command": "C:\\Users\\you\\AppData\\Local\\Vigil\\vigil-mcp.exe"
    }
  }
}
```

如果安装到了其他目录，请以 **设置 → 接入** 中显示的路径为准。

修改配置后重启 MCP 客户端。如果守烛尚未运行，bridge 会尝试自动拉起主程序。

### 给智能体的指令

可以在智能体或 `AGENTS.md` 中加入一段简短约定：

```text
在开始长时间任务前，调用 vigil.begin_task，传入任务名称，
并选择能完成任务的最低持灯级别。

任务完成、失败或取消时，必须调用 vigil.end_task。
```

MCP 服务本身也会向客户端提供详细的工具说明和同样的使用约定，多数智能体无需额外提示即可正确调用。

## MCP 工具

| 工具 | 参数 | 作用 |
| --- | --- | --- |
| `begin_task` | `label?`、`level?` | 开始受保护的任务，并持有一份唤醒租约。 |
| `end_task` | `taskId?` | 释放任务；省略 `taskId` 时结束当前会话最近开始的任务。 |
| `end_all_tasks` | 无 | 释放当前 MCP 会话拥有的全部任务。 |
| `get_status` | 无 | 读取持灯状态、活动租约、电量、锁屏状态与最近到期时间。 |

### 持灯级别

| 级别 | 系统休眠 | 屏幕休眠 | 自动锁屏 | 适用场景 |
| --- | --- | --- | --- | --- |
| `background` | 阻止 | 允许 | 允许 | 编译、下载、无界面任务 |
| `screen` | 阻止 | 阻止 | 仍可能发生 | 需要观察进度的任务 |
| `interactive` | 阻止 | 阻止 | 系统允许时阻止 | 浏览器与 GUI 自动化 |

macOS 下，`background` 使用 `caffeinate -i`；`screen` 与 `interactive` 会增加屏幕断言。`interactive` 还会每分钟重置用户空闲计时器，避免屏幕自动锁定。Windows 使用 `SetThreadExecutionState`，企业策略仍可能强制锁屏。

如果智能体没有指定 `level`，守烛会使用设置中的默认级别。默认是 `interactive`。

## 租约何时结束

出现以下任一情况时，守烛会释放租约：

- 智能体调用 `end_task` 或 `end_all_tasks`。
- MCP 会话断开，不再发送心跳。
- 到达单任务时长上限。默认 8 小时，可配置为 1 至 24 小时。
- 电量低于阈值。默认 20%，可配置为 5% 至 50%。
- 屏幕锁定，且开启「锁屏时释放需要解锁的任务」。此规则作用于 `interactive` 任务与手动灯。
- 你在菜单栏手动释放，或退出守烛。

低电量保护触发时，已有租约也会一并释放，让系统优先保存电量。

## 手动使用

不接入智能体也可以使用。打开菜单栏或系统托盘面板，手动点灯并选择持灯级别即可。演示、渲染、下载或任何不能中断的任务都适用。

## 实现方式

```mermaid
flowchart LR
    A[智能体 / MCP 客户端] -->|stdio| B[vigil-mcp]
    B -->|回环 HTTP + Bearer Token| C[守烛主程序]
    C -->|电源断言| D[macOS / Windows]
    C --> E[菜单栏 / 系统托盘]
```

- `vigil-mcp` 是一个随应用分发的小型 Rust stdio 服务。
- 它读取 `runtime.json`，通过 `127.0.0.1` 与主程序建立连接，并使用每次启动生成的 Bearer Token 注册会话。
- 所有租约都由 Tauri 主程序持有；主程序负责施加平台电源断言，并在安全规则触发时统一释放。
- 本地 API 只监听回环地址，不对外暴露。

## 开发

```bash
pnpm install
pnpm tauri dev
```

常用检查：

```bash
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml --all-targets
```

项目结构：

| 路径 | 内容 |
| --- | --- |
| `src/` | React 19 + TypeScript 界面 |
| `src-tauri/src/` | Tauri 主程序、持灯引擎、HTTP bridge、平台相关代码 |
| `src-tauri/src/bin/vigil-mcp.rs` | MCP stdio bridge |
| `scripts/` | sidecar 准备与图标生成 |
| `.github/workflows/` | macOS 与 Windows 发布流水线 |

## 隐私

守烛没有账号系统、云同步或遥测。任务名称、设置与租约状态只保存在本机：

- macOS：`~/Library/Application Support/com.vigil.desktop`
- Windows：`%APPDATA%\com.vigil.desktop`

应用唯一的网络请求是向配置的 GitHub Releases 地址检查更新。

## 项目状态

守烛仍处于早期阶段。核心行为已经稳定，但在 1.0 之前，接口与设置仍可能调整。

## 参与贡献

欢迎提交 Issue 和 Pull Request。较大的改动请先开 Issue 讨论方案。

## 许可证

[MIT](LICENSE)。

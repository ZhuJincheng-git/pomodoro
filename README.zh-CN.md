# Orbit

[English](README.md) | **简体中文**

> 一个安静、专注、完全离线的番茄钟桌面应用。

[![CI](https://github.com/ZhuJincheng-git/pomodoro/actions/workflows/ci.yml/badge.svg)](https://github.com/ZhuJincheng-git/pomodoro/actions/workflows/ci.yml)
[![GitHub release](https://img.shields.io/github/v/release/ZhuJincheng-git/pomodoro)](https://github.com/ZhuJincheng-git/pomodoro/releases)
[![Tauri](https://img.shields.io/badge/Tauri-2.13-24C8DB)](https://tauri.app)
[![React](https://img.shields.io/badge/React-19.3-61DAFB)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-6.0-3178C6)](https://www.typescriptlang.org/)
[![Rust](https://img.shields.io/badge/Rust-1.100-000000)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-GPL--3.0-6D9B72)](LICENSE)

Orbit 是一个用 **Tauri 2 + React 19** 构建的 Windows / macOS 桌面番茄钟。它不追求
“功能大而全”，而是把一件事做好：按你规划的总时长，跟随番茄节奏专注与休息。计时器
运行在 Rust 后台线程里，窗口隐藏到托盘或电脑休眠都不会影响计时精度；界面是
860×680 的无边框卡片，提供始终置顶的 220×88 迷你视图、三套主题、中英双语，以及
一套插件系统：插件既可以是**纯声明式**的 `plugin.json`（不执行代码），也可以声明
可选的 `code` 块，在**用户显式信任后**运行 JavaScript（沙箱 Web Worker）或本地脚本
（Rust 派生的短生命周期进程）。应用完全离线、没有账号、没有遥测、没有网络请求，
设置、历史与插件数据只保存在本机。

|            |                                                                                              |
| ---------- | -------------------------------------------------------------------------------------------- |
| **平台**   | Windows 10/11（x64）、macOS（Apple Silicon / arm64，未签名构建）                             |
| **体积**   | 可执行文件约 4.3 MB，安装包约 1.6 MiB，不打包 Chromium                                       |
| **数据**   | 全部本地：`settings.json` + `sessions.json` + 插件目录与数据；数据目录可自定义或随便携版移动 |
| **隐私**   | 无网络请求、无遥测、无账号                                                                   |
| **可执行** | 第三方插件代码默认不运行，需先通过安全警告显式信任                                           |

<!-- 截图文件由维护者放入 docs/assets/，说明见 docs/assets/README.md -->

![Orbit 计时器界面（浅色主题）](docs/assets/screenshot-timer.png)

## 目录

- [功能特性](#功能特性)
- [截图](#截图)
- [快速开始](#快速开始)
- [下载与发布](#下载与发布)
- [键盘快捷键](#键盘快捷键)
- [配置](#配置)
- [插件](#插件)
- [隐私与数据](#隐私与数据)
- [项目结构](#项目结构)
- [性能](#性能)
- [技术栈](#技术栈)
- [路线图](#路线图)
- [文档](#文档)
- [贡献与许可](#贡献与许可)

## 功能特性

- **按总时长规划**：在设置里选择 30 / 45 / 60 / 90 / 120 / 150 分钟的总时长，
  应用自动切分专注与休息时段，精确填满总时长，结尾余量并入最后一个专注块，不会
  出现几秒钟的残段。
- **三种节奏**：标准 25+5、深度 45+10、轻量 15+3，在设置里用下拉框选择。
- **插件系统**：内置白噪音插件（可选白 / 粉红 / 棕音色与 0–100 音量，默认 40）；
  支持从 `<数据目录>/plugins/` 安装第三方插件，1.0 提供 `ambient`（环境音）与
  `dial`（拨盘配色）两种类型。插件可以只是声明式 `plugin.json`，也可以在 `code`
  块里声明可执行部分：JavaScript 在沙箱 Web Worker 中运行，`executable` 脚本由
  Rust 派生短生命周期进程；第三方的可执行插件必须先通过**安全警告显式信任**，插件
  行会显示 **`CODE`** 徽标。插件可声明七种设置项（`select` / `dropdown` /
  `number` / `toggle` / `text` / `color` / `image`），可在 `locales` 中提供
  `zh` / `en` 的插件名、描述、设置标签与选项（可只提供一种语言，顶层文字作为回退），
  可订阅 `app.started`、
  `timer.*`、`focus.*`、`break.*`、`session.completed` 与 `heartbeat` 事件，并可
  使用基于周期或正态分布的心跳；每个插件拥有按 id 隔离的私有存储
  （`<数据目录>/plugin-data/<id>/`）。详见 [`docs/PLUGINS.md`](docs/PLUGINS.md)。
- **三种提醒方式**：系统通知（Windows 会自动注册应用标识和开始菜单快捷方式，便携版同样有效）/ 普通提醒（默认，应用内 toast）/ 增强提醒（全屏 +
  番茄钟页面）；窗口隐藏或最小化时，普通提醒会先把窗口带回来，增强提醒还会进入全屏。
- **庆祝动画**：插件可在完成整个计划后请求庆祝——应用会在当前显示器上显示一个
  透明、点击穿透的悬浮层，播放 canvas-confetti 彩带（14 种效果，默认每次随机），
  结束后隐藏悬浮层；主窗口保持原来的大小、位置和视图。在插件设置中切换效果时也会
  使用同一个悬浮层预览，彩带可以飘出主窗口直到消失。示例见
  [`examples/plugins/celebration`](examples/plugins/celebration)。
- **可互动番茄**：内置「番茄」插件保留计时拨盘与进度环，只把中央倒计时数字换成
  `tomato.html` 风格的低多边形番茄；固定为最小尺寸、不可调节大小，可拖动压扁、
  双击或双击触摸换一个番茄，计时仍照常运行。
- **可靠的计时**：Rust 后台线程 + 绝对截止时间，隐藏窗口、系统休眠都不漂移；
  开始 / 暂停 / 重置、上一 / 下一时段、点击时段安排直接跳转。
- **自动衔接**：可分别设置自动开始休息、自动开始专注，时段结束后约 2 秒自动进入
  下一段。
- **托盘常驻**：关闭窗口只会隐藏到托盘，计时继续；托盘菜单可显示/隐藏窗口、开始/
  暂停、下一时段、重置、迷你视图与退出。
- **迷你视图**：一键收缩为 220×88 的小窗并始终置顶，专注时随时查看剩余时间。
- **三套主题**：浅色 `sunrise`、冷灰 `graphite`、深色 `midnight`，在设置里用下拉框选择。
- **中英双语**：简体中文 / English，首次启动按系统语言与深浅色偏好初始化。
- **真实统计**：累计专注时长、完成段数、连续天数、平均时长、最近 7 天图表、最近
  记录；可用“数据统计”开关暂停记录，支持导出 RFC 4180 CSV。
- **键盘快捷键**：空格开始/暂停、`R` 重置、`N`/`P` 切换时段、`M` 迷你视图等；
  所有全局快捷键都可在 设置 → 行为 → 快捷键 中重新绑定。
- **全屏与窗口记忆**：标题栏一键进入全屏——窗口用约 300ms 平滑放大到当前显示器后
  才切换原生全屏，`Esc` 退出时再缩回原来的位置与大小（全屏尺寸不会写盘）；无边框
  透明窗口、自定义标题栏、拖拽任意边缘或边角调整大小，记住窗口位置/大小并恢复
  上次打开的视图。
- **扁平视觉**：主按钮（拨盘播放/暂停、迷你视图控制）不做投影、不做悬停抬升，
  悬停只改变填充色，开始计时用一次短促的缩放脉冲；窗口卡片本身也是纯扁平、无投影的，只靠 1px 边框与背景区分。
- **低占用**：空闲时没有 `requestAnimationFrame` 循环，只有一个 200ms 的 Rust tick。
- **便携与自定义数据目录**：免安装版可把设置、历史、插件、插件数据与日志放在程序旁的
  `data/` 目录；安装版可在 设置 → 数据 → 数据目录 中改到任意位置，复制完成后自动重启。
- **完全离线**：无网络请求、无遥测、无账号、无后台服务。

## 截图

| 计时器（浅色 `sunrise`）                        | 设置（浅色 `sunrise`）                           |
| ----------------------------------------------- | ------------------------------------------------ |
| ![计时器界面](docs/assets/screenshot-timer.png) | ![设置界面](docs/assets/screenshot-settings.png) |

| 历史（浅色 `sunrise`）                          | 插件（浅色 `sunrise`）                          |
| ----------------------------------------------- | ----------------------------------------------- |
| ![历史界面](docs/assets/screenshot-history.png) | ![插件界面](docs/assets/screenshot-plugins.png) |

| 迷你视图（置顶小窗）                         |
| -------------------------------------------- |
| ![迷你视图](docs/assets/screenshot-mini.png) |

| 番茄视图（内置番茄插件）                         |
| ------------------------------------------------ |
| ![可互动番茄](docs/assets/screenshot-tomato.png) |

| 庆祝动画（桌面悬浮层，插件示例）                    |
| --------------------------------------------------- |
| ![庆祝动画](docs/assets/screenshot-celebration.png) |

| 插件设置（可执行示例 Focus quote）                            | 可执行插件信任警告                                         |
| ------------------------------------------------------------- | ---------------------------------------------------------- |
| ![插件设置对话框](docs/assets/screenshot-plugin-settings.png) | ![信任警告对话框](docs/assets/screenshot-trust-dialog.png) |

> 截图文件由维护者在发布前放入 `docs/assets/`，命名、生成脚本与规格见
> [`docs/assets/README.md`](docs/assets/README.md)。当前提交的截图均以浅色
> `sunrise` 主题截取，深色 / 冷灰主题的截图规范见该文档。

## 快速开始

### 环境要求

| 工具                           | 版本                                 | 说明                                                      |
| ------------------------------ | ------------------------------------ | --------------------------------------------------------- |
| Node.js                        | 22.17.1（`engines` 要求 >= 22.12.0） | 前端构建与 Tauri CLI                                      |
| pnpm                           | 12.16.1                              | 由 `packageManager` 字段锁定，建议 `corepack enable pnpm` |
| Rust                           | 1.100.1（MSVC；MSRV 1.92）           | Tauri 后端                                                |
| Visual Studio 2022 Build Tools | 17.14.8                              | 勾选“使用 C++ 的桌面开发”工作负载                         |
| WebView2 Runtime               | 系统自带或单独安装                   | Windows 10 需要；Windows 11 自带                          |
| Tauri CLI                      | 2.13.0                               | 由 `@tauri-apps/cli` 提供，无需全局安装                   |

macOS 需要 Xcode Command Line Tools（`xcode-select --install`）。

### 安装与运行

```powershell
# 安装依赖
pnpm install

# 启动开发模式（Vite + Tauri 窗口，前端热更新）
pnpm tauri:dev

# 构建 Windows 发布产物（pomodoro.exe + NSIS 安装包）
pnpm app:build

# 提交前运行完整质量门禁（Prettier / tsc / ESLint / Vitest / Vite build /
# cargo fmt / clippy / test）
pnpm gate
```

当前测试基数为 **145** 个前端测试（23 个测试文件）与 **157** 个 Rust 单测，
`pnpm gate` 会全部运行。

详细的 Windows 环境安装、macOS 构建说明、图标与截图生成、质量门禁与故障排查见
[`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md)。

## 下载与发布

- **Windows**：`Orbit_1.1.0_x64-setup.exe`（当前用户安装，无需管理员权限）、
  免安装的 `pomodoro.exe`（数据默认仍在系统用户目录），或真正便携的
  `Orbit-1.1.0-portable.zip`（解压后运行 `pomodoro.exe`，数据保存在同目录
  `data/`，整个文件夹可移动）；
- **macOS（Apple Silicon / arm64）**：打开 `.dmg`，把 `Orbit.app` 拖入“应用程序”；
- 产物未做代码签名：Windows 首次运行会出现 SmartScreen 提示，macOS 需要右键
  “打开”或在“隐私与安全性”中允许。只从本仓库的 GitHub Releases 下载；
- 版本变更记录见 [`CHANGELOG.md`](CHANGELOG.md)。

## 键盘快捷键

| 快捷键                | 功能                                        |
| --------------------- | ------------------------------------------- |
| `Space`               | 开始 / 暂停（焦点在按钮上时由按钮自己响应） |
| `R`                   | 重置当前时段                                |
| `N`                   | 下一时段                                    |
| `P`                   | 上一时段                                    |
| `1` / `2` / `3` / `4` | 切换到 计时 / 插件 / 历史 / 设置            |
| `M`                   | 切换迷你视图                                |
| `Esc`                 | 先退出全屏，再退出迷你视图                  |

快捷键在输入框、文本域等可编辑控件获得焦点时不生效；带 `Ctrl` / `Cmd` / `Alt` 的
组合键不会被拦截。可在 设置 → 行为 → **快捷键** 中重新绑定九个全局动作；对话框会
拒绝无效或冲突的按键，`Esc` 固定用于退出全屏 / 迷你视图。全屏没有单独的快捷键，
进入全屏请使用标题栏按钮。

## 配置

设置、历史、插件、插件数据与日志保存在同一个**数据目录**。安装版默认是
`%APPDATA%\com.orbit.pomodoro`（macOS 为
`~/Library/Application Support/com.orbit.pomodoro`），可在 设置 → 数据 → 数据目录
中改到任意位置；便携版默认是程序旁的 `data/`。所有文件由 Rust 侧校验并裁剪。
默认值：

| 设置         | 默认值         | 说明                                                               |
| ------------ | -------------- | ------------------------------------------------------------------ |
| 主题         | 浅色 `sunrise` | 下拉框选择：浅色 / 冷灰 / 深色                                     |
| 语言         | 简体中文 `zh`  | 下拉框选择：简体中文 / English；首次启动跟随系统                   |
| 总时长       | 60 分钟        | 下拉框选择常用预设 30 / 45 / 60 / 90 / 120 / 150；修改会重建排程   |
| 节奏         | 标准 25+5      | 下拉框选择：标准 / 深度 / 轻量                                     |
| 自动开始休息 | 开             | 专注结束后约 2 秒自动开始休息                                      |
| 自动开始专注 | 开             | 休息结束后约 2 秒自动开始专注                                      |
| 提醒方式     | 普通提醒       | 下拉框选择：系统通知 / 普通提醒 / 增强提醒（全屏 + 番茄钟）        |
| 提示音       | 开             | 时段完成时播放合成提示音                                           |
| 开机自启     | 关             | 通过系统登录项启动                                                 |
| 数据统计     | 开             | 关闭后完成的时段不再写入历史（已有历史保留）                       |
| 插件启用状态 | 空             | `插件 id → true/false`，由插件页维护                               |
| 插件设置值   | 空             | `插件 id → 设置 key → string/number/boolean`，由插件设置对话框维护 |
| 插件信任状态 | 空             | `插件 id → 是否信任其可执行代码`，由信任警告写入                   |

仅持久化、不在设置界面展示的字段：`customRhythm`（自定义节奏，保留字段，当前
UI 不提供编辑）、`lastView`（上次打开的视图）、`windowBounds`（窗口位置/大小，由
窗口事件自动保存）。完整说明见 [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md)。

## 插件

1.0 的插件分两类，安装方式相同（把包含 `plugin.json` 的文件夹放入插件目录并重启）。
全新安装时**所有内置与第三方插件默认关闭**，需要在插件页手动开启后才会运行或
影响界面：

- **纯声明式插件**：只有 `plugin.json`，不执行任何代码，也不需要信任；
- **可执行插件**：额外声明 `code` 块。第三方可执行插件首次启用时会弹出安全警告，
  只有点击「仍要启用」后才会运行；确认后按插件 id 记录到 `trustedPlugins`，插件行
  显示 **`CODE`** 徽标。

具体能力：

- **内置**：白噪音（`orbit.white-noise`，可选白 / 粉红 / 棕音色，音量 0–100，默认
  白噪音 40）与可互动番茄（`orbit.tomato`）。番茄是前端视觉开关，不运行插件代码，
  也不需要信任；启用后保留进度环，只把中央倒计时换成番茄，计时照常运行；
- **两种类型**：`ambient`（白 / 粉红 / 棕噪音 + 可选音量）与 `dial`（拨盘配色）；
  每种类型同一时间只能启用一个；
- **插件设置**：清单可以声明 `select` / `dropdown` / `number` / `toggle` / `text` /
  `color` / `image` 七种设置项，统一用应用的共享控件渲染；声明了设置项的插件在
  开关左侧显示齿轮按钮，值保存在 `settings.json` 的 `pluginSettings` 中；
- **可执行部分**：`runtime: "javascript"` 的入口在沙箱 Web Worker 中运行，只能使用
  `orbit` API（事件、Toast、私有存储、读取设置），可订阅 `app.started`、
  `timer.started` / `timer.paused` / `timer.resumed`、`focus.started` /
  `focus.completed`、`break.started` / `break.completed`、`session.completed` 与
  `heartbeat`；`runtime: "executable"` 的入口由 Rust 在事件到达时派生短生命周期
  进程（最长 15 秒），通过环境变量与标准输入接收 JSON 载荷；
- **心跳**：插件可声明 `periodic`（固定间隔）或 `normal`（以均值为中心、截断到
  `[minSec, maxSec]` 的正态分布）心跳，间隔最小 10 秒、最大 24 小时；
- **私有数据**：每个插件按 id 隔离在 `<数据目录>/plugin-data/<id>/`，JS 插件通过
  `orbit.storage` 读写 `storage.json`，脚本插件通过 `ORBIT_PLUGIN_DATA` 拿到同一
  目录；
- **安全模型**：Rust 只读取一级子目录中的 `plugin.json`、清单声明的代码入口与
  `image` 图片，不跟随符号链接，限制 64 KiB / 64 个插件，并严格校验 id、文本、
  设置 schema、枚举与十六进制颜色；可执行代码只有在**已启用 + 已信任 + 有 `code`
  块**时才运行，手工编辑 `settings.json` 也无法绕过信任。JS 沙箱没有 DOM 与 Tauri
  IPC，但**不是**安全边界；`executable` 脚本以你的用户权限运行。只安装你信任的
  插件。

清单字段、设置 schema、校验规则、事件与心跳、数据存储与安全边界见
[`docs/PLUGINS.md`](docs/PLUGINS.md)，可直接复制的示例见
[`examples/plugins/`](examples/plugins/README.md)（纯声明式的 `rain-noise` /
`neon-dial`，以及可执行的 `focus-quote`、`camera-snapshot`（间隔可调）、`celebration`）。

## 隐私与数据

- **完全离线**：CSP 为 `default-src 'self'`，`connect-src` 只允许本地 Tauri IPC，
  `worker-src` 只允许 `'self'` 与 `blob:`（供 JS 插件沙箱使用）；代码中没有网络
  请求，也没有遥测/崩溃上报；
- **本地存储**：设置与历史是两个 JSON 文件，原子写入；损坏的文件会被隔离为
  `<文件名>.corrupt-<时间戳>` 并回退到默认值；
- **历史容量**：最多保留最近 5000 条已完成的时段；关闭“数据统计”后不再新增记录；
- **插件**：插件目录只保存声明式 `plugin.json`（可执行插件另有清单声明的代码入口
  与图片）；纯声明式插件不执行代码，可执行插件只有在用户明确信任后才会运行，代码
  由插件作者提供、风险自负。插件设置值写在 `settings.json` 的 `pluginSettings`，
  信任状态写在 `trustedPlugins`；私有数据按插件 id 隔离在 `plugin-data/<id>/`；
- **备份**：退出应用后复制整个数据目录即可，至少复制 `settings.json` 与
  `sessions.json`；如需保留第三方插件再复制 `plugins/` 与 `plugin-data/`；
- **安全**：Tauri 能力文件只开放应用实际使用的 API，Rust 侧重新校验所有设置，禁止
  `unsafe` 代码。JS 插件运行在没有 DOM / Tauri IPC 的沙箱 Web Worker 中，但沙箱
  不是安全边界；`executable` 脚本以当前用户权限运行。漏洞报告流程见
  [`SECURITY.md`](SECURITY.md)。

## 项目结构

```text
pomodoro/
├── src/                     React 前端（api / components / hooks / i18n / lib /
│                            plugins / store / styles / types / views）
├── src-tauri/               Rust 后端
│   ├── src/engine/          计时状态机与会话排程（纯 Rust，含单测）
│   ├── src/                 commands / events / history / notify / plugins /
│   │                        plugin_runtime / plugin_storage / settings / state /
│   │                        storage_location / store / tray / lib / main
│   ├── capabilities/        Tauri 权限配置
│   ├── icons/               各平台应用图标（由 tauri icon 生成）
│   └── tauri.conf.json      窗口、CSP、打包配置
├── examples/plugins/        可复制的示例插件（rain-noise、neon-dial、focus-quote、camera-snapshot、celebration）
├── scripts/                 Windows 构建辅助脚本、质量门禁、图标生成、截图脚本
├── docs/                    架构、设计、开发、用户指南、FAQ、插件、截图
├── .github/                 CI、Release、issue/PR 模板
├── pomodoro.html            最初的设计参考稿（不参与构建）
└── package.json / vite.config.ts / tsconfig.json / eslint.config.js / ...
```

架构细节与模块职责见 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)。

## 性能

设计目标与实测值（详见 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) 第 9 节）：

| 指标       | 实测 / 目标                                                 |
| ---------- | ----------------------------------------------------------- |
| 空闲 CPU   | 实测 ~0%（无 rAF、无 JS 轮询，只有 200ms 的 Rust tick）     |
| 运行中 CPU | 目标 < 1%                                                   |
| 内存       | 实测约 10 MB 私有内存 / 27 MB 常驻（WebView2 + React）      |
| 可执行文件 | 约 4.3 MB 单文件 `pomodoro.exe`                             |
| 安装包     | 约 1.6 MiB（NSIS，不打包 Chromium）                         |
| 启动       | 冷启动约 0.8–1.4 秒显示首帧（窗口在首帧后再显示，避免白屏） |

## 技术栈

| 层         | 技术                                                                   | 版本                                            |
| ---------- | ---------------------------------------------------------------------- | ----------------------------------------------- |
| 桌面框架   | Tauri                                                                  | 2.13.0                                          |
| 前端框架   | React / React DOM                                                      | 19.3.1                                          |
| 语言       | TypeScript（前端）/ Rust 2024 edition（后端）                          | 6.0.3 / 1.100.1                                 |
| 构建       | Vite                                                                   | 8.4.2                                           |
| 测试       | Vitest + Testing Library（前端）/ `cargo test`（后端）                 | 5.1.2                                           |
| 代码质量   | ESLint（typescript-eslint）/ Prettier / rustfmt / clippy / `pnpm gate` | 10.16.0 / 3.10.2                                |
| Tauri 插件 | api / autostart / dialog / log / notification / single-instance        | 2.13.0 / 2.7.0 / 2.9.0 / 2.10.2 / 2.8.1 / 2.5.5 |
| 后端依赖   | chrono / serde / serde_json / log                                      | 0.4.45 / 1.0.229 / 1.0.157 / 0.4.35             |
| 样式       | 原生 CSS + CSS 变量（无 UI 框架、无 Tailwind）                         | —                                               |
| 音频       | Web Audio API 运行时合成                                               | —                                               |
| 插件       | 声明式 `plugin.json` + 可选 `code`（沙箱 JS / 派生脚本）+ 七种设置类型 | 1.0 清单格式见 PLUGINS.md                       |

## 路线图

1.x 的目标是把当前这套“安静、离线、单机”的体验打磨好。以下方向**明确不在计划内**：

| 不计划                  | 原因                                             |
| ----------------------- | ------------------------------------------------ |
| 云同步 / 账号体系       | 需要联网与后端，违背本地优先与无账号的定位       |
| 遥测 / 使用分析         | 隐私优先，不收集任何数据                         |
| 内置自动更新            | 自动更新需要联网与签名基础设施，与完全离线冲突   |
| 插件市场 / 远程安装插件 | 插件只从本地插件目录读取，避免网络与代码分发风险 |
| Linux 官方构建          | 各发行版的托盘/透明窗口差异大，维护成本高        |
| 移动端                  | 与桌面专注场景差异较大                           |
| 社交 / 游戏化           | 与“安静、不打扰”的产品目标冲突                   |

可能的 1.x 改进（未承诺）：更多内置插件（环境音与拨盘配色预设）、插件热重载、
插件清单校验工具、历史分页与更细的统计筛选。功能建议请使用 issue 模板。

## 文档

| 文档                                             | 内容                                                                  |
| ------------------------------------------------ | --------------------------------------------------------------------- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)   | 运行时拓扑、职责划分、IPC 契约、计时模型、安全设计                    |
| [`docs/PLUGINS.md`](docs/PLUGINS.md)             | 插件目录、`plugin.json` 参考、校验规则、代码/事件/心跳/数据与安全模型 |
| [`docs/DESIGN.md`](docs/DESIGN.md)               | 设计变量、主题、布局尺寸、拨盘缩放公式、动效与无障碍                  |
| [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md)     | 工具链版本、Windows/macOS 环境、命令、发布与排错                      |
| [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md)       | 安装、规划会话、托盘、迷你视图、插件、历史与设置参考                  |
| [`docs/FAQ.md`](docs/FAQ.md)                     | 常见问题：体积、离线、计时精度、通知、插件、Gatekeeper 等             |
| [`docs/assets/README.md`](docs/assets/README.md) | 截图文件名、生成脚本、规格与展示宽度                                  |
| [`README.md`](README.md)                         | 英文项目说明（GitHub 默认入口）                                       |
| [`CONTRIBUTING.md`](CONTRIBUTING.md)             | 贡献流程、仓库约定与检查清单                                          |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)       | 社区行为准则                                                          |
| [`SECURITY.md`](SECURITY.md)                     | 安全策略与漏洞报告流程                                                |
| [`CHANGELOG.md`](CHANGELOG.md)                   | 版本变更记录                                                          |

## 贡献与许可

欢迎提交 issue、修复 bug、完善文档。开始之前请阅读
[`CONTRIBUTING.md`](CONTRIBUTING.md) 与 [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)；
安全问题请通过 [`SECURITY.md`](SECURITY.md) 中的私密渠道报告。

本项目以 [GNU 通用公共许可证第 3 版](LICENSE)（GPL-3.0-only）发布，Copyright (c)
2026 Orbit Contributors。

Orbit 是自由软件：你可以依据自由软件基金会发布的 GNU 通用公共许可证第 3 版的条款
重新分发和/或修改它；本软件按“现状”提供，不附带任何明示或暗示的担保。完整条款见
[LICENSE](LICENSE)。

---

[English](README.md) | **简体中文**

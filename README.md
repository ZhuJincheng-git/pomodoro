# Orbit

English | [简体中文](README.zh-CN.md)

> A quiet, focused, fully offline Pomodoro timer for the desktop.

[![CI](https://github.com/ZhuJincheng-git/pomodoro/actions/workflows/ci.yml/badge.svg)](https://github.com/ZhuJincheng-git/pomodoro/actions/workflows/ci.yml)
[![GitHub release](https://img.shields.io/github/v/release/ZhuJincheng-git/pomodoro)](https://github.com/ZhuJincheng-git/pomodoro/releases)
[![Tauri](https://img.shields.io/badge/Tauri-2.13-24C8DB)](https://tauri.app)
[![React](https://img.shields.io/badge/React-19.3-61DAFB)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-6.0-3178C6)](https://www.typescriptlang.org/)
[![Rust](https://img.shields.io/badge/Rust-1.100-000000)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-GPL--3.0-6D9B72)](LICENSE)

Orbit is a Windows / macOS desktop Pomodoro timer built with **Tauri 2** and
**React 19**. It does not try to do everything: it plans a focus/break schedule
from the total session length you choose and then stays out of your way. The
timer runs on a Rust background thread derived from absolute deadlines, so
hiding the window to the tray or suspending the machine never causes drift. The
UI is an 860×680 frameless card with an always-on-top 220×88 mini player, three
themes, Chinese/English UI and an extensible plugin system: plugins can be
**purely declarative** (`plugin.json`, no code), or declare an optional `code`
block that runs JavaScript in a sandboxed Web Worker or a local script (a
short-lived Rust-spawned process) only after the user explicitly trusts it. The
app is fully offline: no accounts, telemetry or network requests, and settings,
history and plugin data stay on the local machine.

|                |                                                                                                                      |
| -------------- | -------------------------------------------------------------------------------------------------------------------- |
| **Platforms**  | Windows 10/11 (x64), macOS (Apple Silicon / arm64, unsigned build)                                                   |
| **Size**       | ~4.3 MB executable, ~1.6 MiB NSIS installer, Chromium is not bundled                                                 |
| **Data**       | All local: `settings.json`, `sessions.json`, plugin folders and plugin data; the folder is portable and configurable |
| **Privacy**    | No network requests, no telemetry, no accounts                                                                       |
| **Executable** | Third-party plugin code is off by default and runs only after an explicit trust prompt                               |

<!-- Screenshots are maintained in docs/assets/; see docs/assets/README.md. -->

![Orbit timer view (light theme)](docs/assets/screenshot-timer.png)

## Table of contents

- [Features](#features)
- [Screenshots](#screenshots)
- [Quick start](#quick-start)
- [Download & release](#download--release)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Configuration](#configuration)
- [Plugins](#plugins)
- [Privacy & data](#privacy--data)
- [Project structure](#project-structure)
- [Performance](#performance)
- [Tech stack](#tech-stack)
- [Roadmap](#roadmap)
- [Documentation](#documentation)
- [Contributing & license](#contributing--license)

## Features

- **Plan by total duration** — pick 30 / 45 / 60 / 90 / 120 / 150 minutes in
  Settings; Orbit divides the plan into focus and break blocks, fills the total
  duration exactly and folds any remainder into the final focus block so no
  stub segment is left over.
- **Three rhythms** — Standard 25+5, Deep 45+10 and Light 15+3, selected with a
  dropdown in Settings.
- **Plugin system** — a built-in white-noise plugin (white/pink/brown, volume
  0–100, default 40) and third-party plugins installed from
  `<data folder>/plugins/`. 1.0 supports `ambient` (background noise) and `dial`
  (timer-dial palettes). A manifest can stay declarative or declare a `code`
  block: JavaScript runs in a sandboxed Web Worker, while `executable` entries
  are short-lived processes spawned by Rust. Third-party executable plugins
  require an explicit trust confirmation and show a **`CODE`** badge. Plugins
  declare seven setting types (`select` / `dropdown` / `number` / `toggle` /
  `text` / `color` / `image`), subscribe to `app.started`, `timer.*`, `focus.*`,
  `break.*`, `session.completed` and `heartbeat`, and can use periodic or
  normally distributed heartbeats. A manifest can also provide translated plugin
  names, descriptions and setting labels/options in an optional `locales` block (`zh` / `en`; one
  language is enough, the top-level text is the fallback). Each plugin has a
  private, isolated data folder at `<data folder>/plugin-data/<id>/`. See
  [`docs/PLUGINS.md`](docs/PLUGINS.md).
- **Three reminder modes** — system notification (Windows registers Orbit's app
  identity and a Start-menu shortcut, including for the portable build) /
  in-app toast (default) / enhanced reminder (fullscreen timer view). If the
  window is hidden or
  minimised, a toast reminder brings it back first; the enhanced mode also
  enters fullscreen.
- **Celebrations** — a plugin can request a celebration after the whole plan
  completes. Orbit shows a transparent, click-through overlay across the current
  monitor, plays one of 14 canvas-confetti effects (random by default) and then
  hides the overlay; the main window keeps its normal size and position. The
  celebration plugin previews effects in the same overlay when you change the
  setting; see
  [`examples/plugins/celebration`](examples/plugins/celebration).
- **Interactive tomato** — the built-in **Tomato** plugin keeps the timer dial
  and progress ring, replacing only the countdown readout with a low-poly tomato
  based on `tomato.html`. It is shown at its smallest fixed size and cannot be
  resized; drag to deform it and double-click or double-tap for a new tomato.
  The timer keeps running normally.
- **Accurate timing** — the Rust engine derives time from an absolute deadline;
  hidden windows and system sleep never cause drift. Start / pause / reset,
  previous / next segment and click-to-jump are available.
- **Auto-advance** — independently auto-start breaks and auto-start focus;
  the next segment begins about 2 seconds after the previous one completes.
- **Tray-first** — closing the window hides it to the tray while the timer keeps
  running. The tray menu can show/hide the window, start/pause, skip to the next
  segment, reset, toggle the mini view and quit.
- **Mini view** — a 220×88 always-on-top window for checking the remaining time
  while focusing.
- **Themes & language** — light `sunrise`, cool-grey `graphite` and dark
  `midnight`; Simplified Chinese / English, initialised from the system
  language and colour preference on first launch.
- **Real statistics** — focused hours, completed segments, streaks, average
  length, a last-7-days chart and recent records; statistics recording can be
  paused, and history exports as RFC 4180 CSV.
- **Keyboard shortcuts** — Space start/pause, `R` reset, `N`/`P` segment
  navigation, `M` mini view and more; all global actions can be rebound from
  Settings → Behaviour → Keyboard shortcuts.
- **Fullscreen & window memory** — the title bar zooms the window to the current
  monitor over ~300 ms before enabling native fullscreen, and restores the
  previous position and size when leaving fullscreen with `Esc` (fullscreen
  dimensions are never persisted). The frameless transparent window supports
  dragging, native resizing from any edge or corner, and remembers its geometry
  and last view.
- **Flat visual language** — primary controls (dial play/pause, mini controls)
  have no shadows or hover lift; hover only changes the fill, and starting the
  timer plays a single short scale pulse. The window card is flat too, separated
  only by a 1 px border and background.
- **Low footprint** — no `requestAnimationFrame` loop while idle; a single
  200 ms Rust tick is enough.
- **Portable & custom data folder** — the portable build keeps settings,
  history, plugins, plugin data and logs in a `data/` folder next to the
  executable. Installed builds can move them to any absolute folder from
  Settings → Data → Data folder and restart automatically after copying.
- **Fully offline** — no network requests, telemetry, accounts or background
  service.

## Screenshots

| Timer (light `sunrise`)                         | Settings (light `sunrise`)                            |
| ----------------------------------------------- | ----------------------------------------------------- |
| ![Timer view](docs/assets/screenshot-timer.png) | ![Settings view](docs/assets/screenshot-settings.png) |

| History (light `sunrise`)                           | Plugins (light `sunrise`)                           |
| --------------------------------------------------- | --------------------------------------------------- |
| ![History view](docs/assets/screenshot-history.png) | ![Plugins view](docs/assets/screenshot-plugins.png) |

| Mini view (always on top)                     |
| --------------------------------------------- |
| ![Mini view](docs/assets/screenshot-mini.png) |

| Tomato view (built-in Tomato plugin)                     |
| -------------------------------------------------------- |
| ![Interactive tomato](docs/assets/screenshot-tomato.png) |

| Celebration overlay (example plugin)                          |
| ------------------------------------------------------------- |
| ![Celebration effect](docs/assets/screenshot-celebration.png) |

| Plugin settings (Focus quote executable example)                      | Executable-plugin trust prompt                                   |
| --------------------------------------------------------------------- | ---------------------------------------------------------------- |
| ![Plugin settings dialog](docs/assets/screenshot-plugin-settings.png) | ![Trust warning dialog](docs/assets/screenshot-trust-dialog.png) |

> Screenshots are maintained in [`docs/assets/`](docs/assets/README.md); the
> naming, generation scripts and size rules live in that folder's README. The
> committed screenshots use the light `sunrise` theme.

## Quick start

### Requirements

| Tool                           | Version                         | Notes                                                   |
| ------------------------------ | ------------------------------- | ------------------------------------------------------- |
| Node.js                        | 22.17.1 (`engines`: >= 22.12.0) | Frontend build and Tauri CLI                            |
| pnpm                           | 12.16.1                         | Pinned by `packageManager`; `corepack enable pnpm`      |
| Rust                           | 1.100.1 (MSVC; MSRV 1.92)       | Tauri backend                                           |
| Visual Studio 2022 Build Tools | 17.14.8                         | Install the “Desktop development with C++” workload     |
| WebView2 Runtime               | bundled or separately installed | Required on Windows 10; included on Windows 11          |
| Tauri CLI                      | 2.13.0                          | Provided by `@tauri-apps/cli`; no global install needed |

macOS needs the Xcode Command Line Tools (`xcode-select --install`).

### Build & run

```powershell
# Install dependencies
pnpm install

# Development mode (Vite + Tauri window, frontend hot reload)
pnpm tauri:dev

# Windows production build (pomodoro.exe + NSIS installer)
pnpm app:build

# Full quality gate before committing (Prettier / tsc / ESLint / Vitest /
# Vite build / cargo fmt / clippy / test)
pnpm gate
```

The suite currently has **145 frontend tests** (23 test files) and **157 Rust
unit tests**, all run by `pnpm gate`.

For detailed Windows/macOS setup, icon and screenshot generation, quality gates
and troubleshooting, see [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

## Download & release

- **Windows** — `Orbit_1.1.0_x64-setup.exe` (per-user install, no administrator
  rights), the portable `pomodoro.exe` (data remains in the default system user
  folder), or the fully portable `Orbit-1.1.0-portable.zip`: extract it and run
  `pomodoro.exe`; data lives in the sibling `data/` folder and the whole folder
  can be moved.
- **macOS (Apple Silicon / arm64)** — open the `.dmg` and drag `Orbit.app` into
  Applications.
- Builds are not code-signed: Windows may show SmartScreen on first launch, and
  macOS may require right-click → Open or allowing the app in “Privacy &
  Security”. Download only from this repository's GitHub Releases.
- See [`CHANGELOG.md`](CHANGELOG.md) for release notes.

## Keyboard shortcuts

| Shortcut              | Action                                             |
| --------------------- | -------------------------------------------------- |
| `Space`               | Start / pause (a focused button handles it itself) |
| `R`                   | Reset the current segment                          |
| `N`                   | Next segment                                       |
| `P`                   | Previous segment                                   |
| `1` / `2` / `3` / `4` | Switch to Timer / Plugins / History / Settings     |
| `M`                   | Toggle mini view                                   |
| `Esc`                 | Leave fullscreen first, then leave mini view       |

Shortcuts are ignored while an editable control (input, textarea, etc.) has
focus, and combinations with `Ctrl` / `Cmd` / `Alt` are not intercepted. Open
Settings → Behaviour → **Keyboard shortcuts** to rebind any of the nine global
actions; the dialog rejects invalid or conflicting keys. `Esc` remains a fixed
shortcut for leaving fullscreen or the mini view. There is no separate
fullscreen shortcut; use the title-bar button.

## Configuration

Settings, history, plugins, plugin data and logs live in one **data folder**.
The installed build defaults to `%APPDATA%\com.orbit.pomodoro` on Windows and
`~/Library/Application Support/com.orbit.pomodoro` on macOS. Change it from
Settings → Data → Data folder; the portable build defaults to the `data/` folder
next to the executable. Every file is validated and clamped by Rust.

| Setting               | Default            | Notes                                                                  |
| --------------------- | ------------------ | ---------------------------------------------------------------------- |
| Theme                 | Light `sunrise`    | Dropdown: Light / Graphite / Dark                                      |
| Language              | Simplified Chinese | Dropdown: Chinese / English; follows the system on first launch        |
| Total duration        | 60 min             | Dropdown: 30 / 45 / 60 / 90 / 120 / 150; changing it rebuilds the plan |
| Rhythm                | Standard 25+5      | Dropdown: Standard / Deep / Light                                      |
| Auto-start breaks     | On                 | Starts a break about 2 s after focus completes                         |
| Auto-start focus      | On                 | Starts focus about 2 s after a break completes                         |
| Reminder mode         | In-app toast       | Dropdown: System notification / In-app toast / Fullscreen reminder     |
| Completion chime      | On                 | Play a synthesized chime when a segment completes                      |
| Launch at login       | Off                | Registered as a system login item                                      |
| Data statistics       | On                 | When off, completed segments are no longer appended to history         |
| Plugin enabled state  | Empty              | `plugin id → true/false`, managed on the Plugins page                  |
| Plugin setting values | Empty              | `plugin id → setting key → string/number/boolean`                      |
| Plugin trust state    | Empty              | `plugin id → whether executable code is trusted`                       |

Persisted but not shown in the settings UI: `customRhythm` (reserved custom
rhythm data; no editor in 1.0), `lastView` (last opened view) and
`windowBounds` (window position/size saved by window events). See
[`docs/USER-GUIDE.md`](docs/USER-GUIDE.md) for the full reference.

## Plugins

1.0 has two plugin kinds that share the same installation flow (put a folder
containing `plugin.json` into the plugin directory and restart):

All built-in and installed plugins start **disabled** on a fresh install; enable
one explicitly on the Plugins page before it can run or affect the UI.

- **Declarative plugins** — only `plugin.json`; they execute no code and need no
  trust.
- **Executable plugins** — additionally declare a `code` block. The first time
  a third-party executable plugin is enabled, Orbit shows a security warning;
  code runs only after “Enable anyway” is confirmed. Trust is recorded per
  plugin id in `trustedPlugins`, and the plugin row shows a **`CODE`** badge.

Capabilities:

- **Built-in** — white noise (`orbit.white-noise`: white / pink / brown, volume
  0–100, default white at 40) and the interactive **Tomato** face
  (`orbit.tomato`). Tomato is a visual toggle: it does not run plugin code and
  needs no trust. When enabled the countdown readout becomes the low-poly
  tomato while the progress ring and segment label stay; the timer keeps
  running.
- **Kinds** — `ambient` (white/pink/brown noise with optional volume) and `dial`
  (timer-dial palette). At most one plugin of each kind can be enabled.
- **Plugin settings** — manifests can declare `select` / `dropdown` / `number` /
  `toggle` / `text` / `color` / `image` settings rendered with the shared
  controls. Plugins with settings show a gear button; values are stored under
  `pluginSettings` in `settings.json`.
- **Executable code** — a `runtime: "javascript"` entry runs in a sandboxed Web
  Worker with only the `orbit` API (events, toasts, private storage, settings)
  and can subscribe to `app.started`, `timer.started` / `timer.paused` /
  `timer.resumed`, `focus.started` / `focus.completed`, `break.started` /
  `break.completed`, `session.completed` and `heartbeat`. A
  `runtime: "executable"` entry is spawned by Rust per event as a short-lived
  process (15 s maximum) that receives a JSON payload through environment
  variables and stdin.
- **Heartbeats** — `periodic` (fixed interval) or `normal` (a mean-centred
  distribution clipped to `[minSec, maxSec]`), between 10 seconds and 24 hours.
- **Private data** — each plugin gets an isolated folder at
  `<data folder>/plugin-data/<id>/`. JS plugins use `orbit.storage` to read and
  write `storage.json`; script plugins receive the same folder through
  `ORBIT_PLUGIN_DATA`.
- **Security model** — Rust reads only top-level `plugin.json` files, declared
  code entries and declared `image` files, follows no symlinks, caps manifests
  at 64 KiB and plugins at 64, and validates ids, text, settings schemas, enums
  and hex colours. Executable code runs only when enabled + trusted + declaring
  a `code` block; editing `settings.json` cannot bypass trust. The JS sandbox
  has no DOM or Tauri IPC but is **not** a security boundary; executable scripts
  run with your user permissions. Only install plugins you trust.

Manifest fields, setting schemas, validation rules, hooks, heartbeats, data
storage and the security model are documented in
[`docs/PLUGINS.md`](docs/PLUGINS.md). Copy-ready examples live in
[`examples/plugins/`](examples/plugins/README.md): declarative `rain-noise` /
`neon-dial`, and executable `focus-quote`, `camera-snapshot` (configurable
interval) and `celebration`.

## Privacy & data

- **Fully offline** — the CSP is `default-src 'self'`; `connect-src` allows only
  local Tauri IPC and `worker-src` allows only `'self'` and `blob:` for the JS
  plugin sandbox. The code makes no network requests and performs no telemetry or
  crash reporting.
- **Local storage** — settings and history are JSON files written atomically.
  Corrupt files are quarantined as `<name>.corrupt-<timestamp>` and defaults are
  used instead.
- **History capacity** — the last 5000 completed segments are kept; turning off
  “Data statistics” stops new records while preserving existing ones.
- **Plugins** — the plugin folder stores declarative `plugin.json` manifests
  (plus declared code entries and images for executable plugins). Declarative
  plugins execute no code; executable plugins run only after explicit trust, and
  their code is supplied by the plugin author. Plugin setting values live in
  `settings.json` under `pluginSettings`, trust lives in `trustedPlugins`, and
  private data is isolated under `plugin-data/<id>/`.
- **Backup** — quit Orbit and copy the whole data folder; at minimum copy
  `settings.json` and `sessions.json`, and add `plugins/` and `plugin-data/` to
  keep third-party plugins.
- **Security** — the Tauri capability file exposes only the APIs the app uses;
  Rust re-validates every setting and denies `unsafe` code. JS plugins run in a
  Web Worker without DOM or Tauri IPC, but that sandbox is not a security
  boundary; executable scripts run with the current user's permissions. Report
  vulnerabilities via [`SECURITY.md`](SECURITY.md).

## Project structure

```text
pomodoro/
├── src/                     React frontend (api / components / hooks / i18n /
│                            lib / plugins / store / styles / types / views)
├── src-tauri/               Rust backend
│   ├── src/engine/          Timer state machine and session schedule (pure Rust, unit-tested)
│   ├── src/                 commands / events / history / notify / plugins /
│   │                        plugin_runtime / plugin_storage / settings / state /
│   │                        storage_location / store / tray / lib / main
│   ├── capabilities/        Tauri capability configuration
│   ├── icons/               Platform app icons (generated by tauri icon)
│   └── tauri.conf.json      Window, CSP and bundling configuration
├── examples/plugins/        Copy-ready example plugins (rain-noise, neon-dial, focus-quote, camera-snapshot, celebration)
├── scripts/                 Windows build helpers, quality gate, icon and screenshot scripts
├── docs/                    Architecture, design, development, user guide, FAQ, plugins, screenshots
├── .github/                 CI, release workflow and issue/PR templates
├── pomodoro.html            Original design reference (not part of the build)
└── package.json / vite.config.ts / tsconfig.json / eslint.config.js / ...
```

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for architecture details and
module responsibilities.

## Performance

Design targets and measured values (details in
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), section 9):

| Metric      | Measured / target                                                  |
| ----------- | ------------------------------------------------------------------ |
| Idle CPU    | ~0% measured (no rAF or JS polling; one 200 ms Rust tick)          |
| Running CPU | < 1% target                                                        |
| Memory      | ~10 MB private / ~27 MB resident measured (WebView2 + React)       |
| Executable  | Single-file `pomodoro.exe`, ~4.3 MB                                |
| Installer   | ~1.6 MiB NSIS, Chromium not bundled                                |
| Startup     | First paint ~0.8–1.4 s cold start (window shown after first paint) |

## Tech stack

| Layer          | Technology                                                                                         | Version                                         |
| -------------- | -------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| Desktop        | Tauri                                                                                              | 2.13.0                                          |
| Frontend       | React / React DOM                                                                                  | 19.3.1                                          |
| Languages      | TypeScript (frontend) / Rust 2024 edition (backend)                                                | 6.0.3 / 1.100.1                                 |
| Build          | Vite                                                                                               | 8.4.2                                           |
| Tests          | Vitest + Testing Library (frontend) / `cargo test` (backend)                                       | 5.1.2                                           |
| Quality        | ESLint (typescript-eslint) / Prettier / rustfmt / clippy / `pnpm gate`                             | 10.16.0 / 3.10.2                                |
| Tauri plugins  | api / autostart / dialog / log / notification / single-instance                                    | 2.13.0 / 2.7.0 / 2.9.0 / 2.10.2 / 2.8.1 / 2.5.5 |
| Backend crates | chrono / serde / serde_json / log                                                                  | 0.4.45 / 1.0.229 / 1.0.157 / 0.4.35             |
| Styling        | Native CSS + CSS variables (no UI framework, no Tailwind)                                          | —                                               |
| Audio          | Web Audio API synthesis at runtime                                                                 | —                                               |
| Plugins        | Declarative `plugin.json` + optional `code` (sandboxed JS / spawned scripts) + seven setting types | Manifest format: PLUGINS.md                     |

## Roadmap

1.x is about polishing the quiet, offline, single-user experience. The
following are explicitly **not planned**:

| Not planned                          | Why                                                                                         |
| ------------------------------------ | ------------------------------------------------------------------------------------------- |
| Cloud sync / accounts                | Requires a backend and network; conflicts with local-first, no-account design               |
| Telemetry / usage analytics          | Privacy-first: no data is collected                                                         |
| Built-in auto-update                 | Needs network and signing infrastructure; conflicts with fully offline                      |
| Plugin marketplace / remote installs | Plugins are read only from the local plugin folder to avoid network/code distribution risks |
| Official Linux build                 | Tray/transparent-window behaviour differs across distributions; high maintenance cost       |
| Mobile                               | The desktop focus scenario differs significantly                                            |
| Social / gamification                | Conflicts with the quiet, non-intrusive product goal                                        |

Possible 1.x improvements (not commitments): more built-in plugins (ambient and
dial presets), plugin hot reload, a manifest validation tool, history pagination
and finer statistics filters. Use the issue templates for feature requests.

## Documentation

| Document                                         | Contents                                                                                     |
| ------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)   | Runtime topology, responsibilities, IPC contract, timer model, security                      |
| [`docs/PLUGINS.md`](docs/PLUGINS.md)             | Plugin folder, `plugin.json` reference, validation, code/events/heartbeats/data and security |
| [`docs/DESIGN.md`](docs/DESIGN.md)               | Design tokens, themes, layout metrics, dial scaling, motion and accessibility                |
| [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md)     | Toolchain versions, Windows/macOS setup, commands, release and troubleshooting               |
| [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md)       | Installing, planning sessions, tray, mini view, plugins, history and settings                |
| [`docs/FAQ.md`](docs/FAQ.md)                     | Common questions: size, offline behaviour, timing, reminders, plugins, Gatekeeper            |
| [`docs/assets/README.md`](docs/assets/README.md) | Screenshot file names, generation scripts, specs and display widths                          |
| [`README.zh-CN.md`](README.zh-CN.md)             | Simplified Chinese README                                                                    |
| [`CONTRIBUTING.md`](CONTRIBUTING.md)             | Contribution flow, repository conventions and checklist                                      |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)       | Community code of conduct                                                                    |
| [`SECURITY.md`](SECURITY.md)                     | Security policy and vulnerability reporting                                                  |
| [`CHANGELOG.md`](CHANGELOG.md)                   | Version history                                                                              |

The detailed documents under `docs/` are currently Chinese-first; this README
and its Chinese counterpart provide the project overview in both languages.

## Contributing & license

Issues, bug fixes and documentation improvements are welcome. Please read
[`CONTRIBUTING.md`](CONTRIBUTING.md) and
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) first. Report security issues through
the private channel described in [`SECURITY.md`](SECURITY.md).

Orbit is free software: you can redistribute it and/or modify it under the terms of the
[GNU General Public License version 3](LICENSE) (GPL-3.0-only). It is distributed in
the hope that it will be useful, but **without any warranty**; see the license for the
full terms.

Copyright (c) 2026 Orbit Contributors.

[English](README.md) | [简体中文](README.zh-CN.md)

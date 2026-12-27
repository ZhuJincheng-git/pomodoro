# Architecture

This document is the working blueprint of Orbit. It describes the runtime
topology, the split of responsibilities between the Rust core and the React
shell, the IPC contract, and the reasoning behind the important decisions.

> Keep this file in sync with the code. The IPC contract lives in
> `src/types/contract.ts` and must mirror the Rust structs in `src-tauri/src/`.
> The plugin manifest format is specified in `docs/PLUGINS.md`.

## 1. Goals

| Goal                                                                 | How it is achieved                                                                                                                                                                                                      |
| -------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Accurate timing even when the window is hidden or the machine sleeps | The timer engine lives in a Rust background thread and computes the remaining time from an absolute deadline, not from a UI frame loop.                                                                                 |
| Low footprint                                                        | No polling of the DOM, no `requestAnimationFrame` loop while idle, a single 200 ms Rust tick thread, a size-optimised release build (`opt-level = "s"`, LTO, stripped).                                                 |
| Smooth, responsive UI                                                | React 19 + a tiny external store (`useSyncExternalStore`), CSS transitions instead of JS animation, window morph animation tweened from the client.                                                                     |
| Native integration                                                   | System tray with live controls, native notifications, launch at login, close-to-tray, always-on-top mini view, remembered window geometry. Reminder mode chooses native notification, in-app toast or fullscreen timer. |
| Extensible without trusting blindly                                  | Declarative `plugin.json` manifests by default, plus an optional `code` block that only runs after an explicit, per-plugin trust prompt (sandboxed JS worker or a short-lived spawned process).                         |
| Maintainability                                                      | Pure Rust engine with unit tests, typed IPC, typed i18n dictionary, one design-token stylesheet, ESLint + rustfmt + clippy in CI.                                                                                       |

## 2. Runtime topology

```
┌───────────────────────────── Rust core (main thread + tick + heartbeat thread) ─────────────────┐
│                                                                                                 │
│  Engine (pure state machine)   Settings store        History store           Tray icon + menu    │
│  ─ deadlines, segments         ─ settings.json       ─ sessions.json         ─ live controls     │
│  ─ auto-advance                ─ sanitised           ─ atomic writes         ─ tooltip clock     │
│                                                                                                 │
│  Plugin discovery (plugins.rs): reads <config>/plugins/*/plugin.json, validates, never executes  │
│  Plugin runtime (plugin_runtime.rs): trusted executable plugins, hooks, heartbeat               │
│  Plugin storage (plugin_storage.rs): <config>/plugin-data/<id>/storage.json, isolated           │
│                                                                                                 │
│  Tick thread (200 ms): advances the clock, fires completions, updates tray tooltip, emits events │
└───────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                │ Tauri IPC (invoke / events)
┌───────────────────────────────────────────────┴─────────────────────────────────────────────────┐
│                                    React shell (one webview)                                    │
│                                                                                                 │
│  api/        typed invoke + event bindings            store/    external stores (settings, ui)  │
│  views/      Timer · Plugins · History · Settings      hooks/    timer subscription, shortcuts   │
│  components/ chrome, ring, switches, mini view        lib/      audio engine, formatting        │
│  plugins/    catalogue + effects + host/ (sandboxed Web Worker bridge for JS plugins)           │
└─────────────────────────────────────────────────────────────────────────────────────────────────┘
```

There is exactly **one webview window** (`main`). The mini view is the same
window morphed to a small size, which keeps the timer state in one place and
lets the window animation feel continuous. The mini view is always pinned above
other windows while it is active.

The tray icon is created from Rust so that it keeps working when the window is
hidden or the webview is busy. Plugin manifests are scanned by Rust at startup
and rescanned after settings updates and plugin-list refreshes; the shell owns
their visual representation and the declarative runtime effects. JavaScript
plugin entries run inside the same webview but in a generated Blob Worker, so
they never share the React tree or its stores.

## 3. Ownership

### Rust core owns

- The timer state machine and its schedule (`engine/`), including auto-advance.
- The absolute segment deadline and all clock math (sleep/hidden-safe).
- Persisted settings (`settings.json`) and session history (`sessions.json`).
- Plugin discovery and validation (`plugins.rs`): scans the plugin directory,
  validates manifests (including the declarative settings schema, the `code`
  block, referenced entry/image files) and reports only well-formed entries. It
  reads nothing outside the plugin folder, follows no symbolic links, and never
  executes plugin code itself. User-chosen setting values are only bounds-checked,
  not schema-validated, because the declaring plugin may have been uninstalled.
- The executable-plugin runtime (`plugin_runtime.rs`): keeps the
  enabled + trusted + has-code plugin list, dispatches hooks, spawns
  `executable` entries as short-lived processes, schedules heartbeats and maps
  timer transitions to hooks. It never blocks the timer path and never panics.
- Per-plugin key/value storage (`plugin_storage.rs`): one isolated document per
  plugin id under `<data_dir>/plugin-data/<id>/storage.json`, atomic
  writes, size caps and corrupt-file quarantine.
- The tray icon, its menu, its dynamic labels and the tooltip clock.
- Reminder delivery on segment completion: native notification, in-app toast or fullscreen timer (user setting).
- Window lifecycle: close-to-tray, remembered geometry, single-instance focus,
  first-paint fallback.
- Startup/session logging.

### React shell owns

- All visual state: active view, mini/normal layout, theme classes, transient
  toasts, the open plugin settings dialog and the trust warning dialog.
- Window presentation: dragging, native resize handles on every edge/corner,
  the fullscreen zoom and mini/normal morph animations, always-on-top while in
  mini view, applying the persisted window bounds.
- Plugin runtime: merging installed manifests with built-in plugins, persisting
  the enable map and the trust map, keeping at most one plugin per kind enabled,
  rendering the declarative settings schema (seven setting types on shared
  controls) in one dialog, merging the user's values with that schema (defaults
  and clamping) and applying the declarative effects (ambient Web Audio noise,
  dial CSS variables).
- The JavaScript plugin host (`src/plugins/host/`): fetching the source through
  `plugin_code`, generating the sandboxed Blob Worker, forwarding
  `orbit://plugin-event` hooks only to the matching worker, serving the
  whitelisted RPC bridge (toast / log / storage) with the plugin id bound on the
  host side, scheduling client-side heartbeats and terminating workers when a
  plugin is disabled, untrusted or removed.
- Ambient sound generation (Web Audio) and the completion chime.
- Settings forms (including plugin settings) and validation feedback (Rust still
  re-validates).
- i18n, keyboard shortcuts and accessibility.

### Deliberate non-goals

- No background service, no network access, no telemetry.
- No database: a few small JSON files with atomic writes are enough and easy to
  back up.
- No remote plugin distribution, plugin market or remote update: plugins are
  copied into the local plugin folder by the user.
- Executable plugin code is never silently executed: third-party `code` requires
  the per-plugin trust prompt, and there is no way to pre-trust a plugin from
  the manifest.

## 4. Timer model

### Schedule

A **plan** is `(totalMin, rhythm)`. A rhythm is
`{ focusMin, shortMin, longMin, every }`. Presets:

| id       | focus        | short break  | long break   | long break every |
| -------- | ------------ | ------------ | ------------ | ---------------- |
| `std`    | 25           | 5            | 15           | 4                |
| `deep`   | 45           | 10           | 20           | 3                |
| `light`  | 15           | 3            | 10           | 4                |
| `custom` | user defined | user defined | user defined | user defined     |

The schedule builder fills the requested total duration:

```text
left = totalMin, n = 0, schedule = []
while left > 0:
    n += 1
    long = (n % every == 0)
    breakLen = long ? longMin : shortMin
    focusLen = min(focusMin, left)
    if left > focusLen and left - focusLen < breakLen:
        focusLen = left                    # the remainder is folded into the focus block
    append(focus, focusLen); left -= focusLen
    if left <= 0: break
    append(long ? longBreak : shortBreak, min(breakLen, left)); left -= min(breakLen, left)
```

This mirrors the behaviour of the reference design: the requested total length is
filled exactly. A remainder that is shorter than the next break is folded into
the final focus block, so a session never ends with a stub break; otherwise the
last break is kept in full. With the standard rhythm a 60 minute plan therefore
becomes `25 focus / 5 break / 25 focus / 5 break`, while a 28 minute plan folds
into a single 28 minute focus block.

### State machine

```text
            start                      pause
   idle ───────────────▶ running ◀──────────────▶ paused
     ▲                     │                        │
     │ reset               │ deadline reached       │ start
     │                     ▼                        │
     └──────────────── segmentComplete ◀────────────┘
                           │ auto-advance (2 s) after a completed break/focus
                           ▼
                        sessionComplete  (last segment done; start = new session)
```

- `remainingMs` is derived from `deadline = SystemTime::now() + remaining` while
  running, so a slow webview, a hidden window or a long GC pause can never make
  the clock drift. Pausing stores the frozen `remainingMs`.
- `SystemTime` (wall clock) is used on purpose: if the machine sleeps during a
  focus block, the block is considered finished on wake-up, which is what a
  Pomodoro user expects.
- Completing a segment appends one `SessionRecord` to history. The session
  counter `focusedMs` accumulates completed focus durations of the current
  session only.
- On completion the engine waits `AUTO_ADVANCE_DELAY_MS = 2000` before loading
  the next segment when the relevant auto-start switch is on; otherwise it
  waits for the user.
- Reset reloads the current segment (`idle`) without losing the session
  counter; Next/Prev/Select navigate the schedule.

## 5. IPC contract

Types: `src/types/contract.ts` (authoritative for the shell).
Serde: every Rust DTO uses `#[serde(rename_all = "camelCase")]`.

### Events (Rust → shell)

| Event                       | Payload                   | When                                                    |
| --------------------------- | ------------------------- | ------------------------------------------------------- |
| `orbit://timer-snapshot`    | `TimerSnapshot`           | any state transition                                    |
| `orbit://timer-tick`        | `TickPayload`             | every 200 ms while running or auto-advancing            |
| `orbit://segment-completed` | `SegmentCompletedPayload` | segment reached zero                                    |
| `orbit://settings-changed`  | `AppSettings`             | settings changed from Rust (tray)                       |
| `orbit://ui-command`        | `UiCommandPayload`        | tray asks the shell to toggle mini / show               |
| `orbit://plugin-event`      | `PluginEventPayload`      | executable-plugin hook (JS worker; scripts are spawned) |

### Commands (shell → Rust)

| Command                                        | Args                    | Returns                 |
| ---------------------------------------------- | ----------------------- | ----------------------- |
| `bootstrap`                                    | —                       | `BootstrapPayload`      |
| `timer_snapshot`                               | —                       | `TimerSnapshot`         |
| `timer_start` / `timer_pause` / `timer_toggle` | —                       | `TimerSnapshot`         |
| `timer_reset` / `timer_next` / `timer_prev`    | —                       | `TimerSnapshot`         |
| `timer_select`                                 | `index: number`         | `TimerSnapshot`         |
| `update_settings`                              | `settings: AppSettings` | `AppSettings`           |
| `save_window_bounds`                           | `bounds: WindowBounds`  | `null`                  |
| `history_list`                                 | —                       | `SessionRecord[]`       |
| `history_clear`                                | —                       | `null`                  |
| `export_sessions_csv`                          | `path: string`          | `number` (rows written) |
| `plugins_list`                                 | —                       | `PluginEntry[]`         |
| `open_plugins_dir`                             | —                       | `null`                  |
| `plugin_code`                                  | `id: string`            | `string` (JS source)    |
| `plugin_storage_get`                           | `id`, `key`             | `string` or `null`      |
| `plugin_storage_set`                           | `id`, `key`, `value`    | `null`                  |
| `plugin_storage_delete`                        | `id`, `key`             | `null`                  |
| `plugin_storage_list`                          | `id`                    | `string[]`              |
| `plugin_storage_clear`                         | `id`                    | `null`                  |
| `storage_info`                                 | —                       | storage folder/mode     |
| `set_data_dir`                                 | `path`                  | `null`                  |
| `reset_data_dir`                               | —                       | `null`                  |
| `open_data_dir`                                | —                       | `null`                  |
| `restart_app`                                  | —                       | relaunches the app      |

`update_settings` ignores `windowBounds` and keeps the stored value; geometry is
saved through `save_window_bounds` so resize events never race settings edits.
The `plugins` map in `AppSettings` is keyed by plugin id and sanitised by Rust
(invalid ids dropped, at most 128 states). `plugins_list` returns the validated
third-party manifests sorted by id; built-in plugins are merged in the shell. It
also reloads the runtime, so a plugin fixed or added while the window is open can
start without an app restart.

`PluginEntry` carries a `settings` array of up to 24 validated declarative
settings, an optional `code` block (`PluginCode`) and the referenced
`image` options as `data:` URLs; `AppSettings` carries `pluginSettings`
(`plugin id → setting key → string | number | boolean`) and `trustedPlugins`
(`plugin id → bool`). Rust validates the _schema_ declared by a manifest and the
`code` declaration; it only bounds-checks the stored values (ids, keys, scalar
types, map sizes) because the declaring plugin may no longer be installed. The
shell merges values with the schema, applies defaults and clamping, and renders
the dialog.

### Executable plugin event flow

1. The runtime holds the **enabled + trusted + has-code** plugin list. It is
   rebuilt on startup, after `update_settings` and after `plugins_list`.
2. Timer transitions are mapped to hooks by `plugin_runtime::transition_events`
   (a pure, unit-tested function) and dispatched after every engine change.
   `app.started` is dispatched once during `setup`; heartbeats are fired by a
   dedicated Rust thread that wakes every second for `executable` plugins, while
   the JS host schedules the same contract for `javascript` plugins.
3. For a `javascript` plugin the payload is emitted as
   `orbit://plugin-event`; the shell host forwards it to that plugin's sandboxed
   Worker only. For an `executable` plugin Rust spawns the declared entry with
   the event JSON on stdin and in `ORBIT_PAYLOAD`, and kills it after 15 s.
4. JS plugins call back through a whitelisted RPC bridge (`toast` / `log` /
   `storage.*`); the host binds the plugin id and serves `plugin_storage_*`,
   which write the plugin's isolated document.

### Tray menu

| Item          | Behaviour                                      |
| ------------- | ---------------------------------------------- |
| Show / Hide   | toggles main window visibility                 |
| Start / Pause | calls the engine directly (text follows state) |
| Next segment  | calls the engine directly                      |
| Reset         | calls the engine directly                      |
| Mini view     | emits `orbit://ui-command` `toggle-mini`       |
| Quit          | exits the process                              |

## 6. Persistence

| File                        | Location                     | Contents                                                              |
| --------------------------- | ---------------------------- | --------------------------------------------------------------------- |
| `settings.json`             | `data_dir/`                  | `AppSettings`, sanitised on read and write                            |
| `sessions.json`             | `data_dir/`                  | last 5000 `SessionRecord`s (only when `recordStats` is on)            |
| `plugin.json` (per plugin)  | `data_dir/plugins/<folder>/` | declarative manifest, read-only for the app                           |
| `code.entry` (per plugin)   | inside the plugin folder     | JS source (≤ 256 KiB) or a script, read-only for the app              |
| `storage.json` (per plugin) | `data_dir/plugin-data/<id>/` | isolated key/value store (JS plugins; shared data folder for scripts) |
| `Orbit.log`                 | `data_dir/logs/Orbit.log`    | logged at `Info`                                                      |

- `data_dir` resolution order: `orbit.portable` marker next to the executable
  (portable; marker JSON may override the absolute path) → `storage-location.json`
  in the default app-config directory (custom) → platform app-config directory
  (default). Windows default: `%APPDATA%\com.orbit.pomodoro`; macOS:
  `~/Library/Application Support/com.orbit.pomodoro`.
- Changing the folder from the settings page copies settings, history, plugins and
  plugin data, writes the pointer/marker and restarts the app; logs start fresh in
  the new folder.
- Writes are atomic: serialise to `<file>.tmp`, `rename` over the target. A
  corrupt file is moved aside as `<file>.corrupt-<timestamp>` and defaults are
  used, so a bad JSON file can never brick the app.
- `settings.json` stores the plugin enable map (`plugins`), the per-plugin
  setting values (`pluginSettings`), the executable-code trust map
  (`trustedPlugins`) and the keyboard shortcut overrides (`shortcuts`, one
  `KeyboardEvent.code` per action; invalid/duplicate codes are dropped and
  defaults are resolved by the shell). Rust only bounds-checks the values — at most 128 plugin
  ids per map, at most 32 keys per plugin, valid id/key shapes, and scalar
  values (boolean, finite number, string ≤ 256 chars); `null`, arrays and
  objects are dropped. The values are _not_ compared with the plugin schema, so a
  settings file keeps loading after a plugin is uninstalled. Matching values
  against the schema, applying defaults and clamping happens in the shell.
- `plugin-data/<id>/storage.json` is a JSON object of string → string. The JS
  bridge JSON-encodes values before writing, so numbers, booleans, objects,
  arrays and `null` round-trip. Rust enforces 1..=64 character keys from
  `[a-z0-9_.-]`, values up to 64 KiB, and a compact document of at most 256 KiB;
  a mutation that would exceed the limit is rejected and the stored document is
  left untouched. Corrupt documents are quarantined like settings. One plugin id
  can never read or overwrite another id's document.
- `executable` plugins additionally receive their data folder path in
  `ORBIT_PLUGIN_DATA` and may write their own files there (no key/value caps;
  disk usage is the plugin author's responsibility).
- Plugin discovery only inspects one level of sub-folders below `plugins/`,
  reads at most one `plugin.json` per folder (max 64 KiB, no symbolic links),
  validates it strictly, skips invalid manifests with a warning, sorts by id and
  caps the result at 64 plugins. The declared `code.entry`, the JavaScript source
  and any `image` files are read on demand from inside the plugin folder, reject
  symbolic links and are size-capped (256 KiB / 64 KiB). Invalid manifests never
  fail the app.
- `Orbit.log` is created by `tauri-plugin-log` at `data_dir/logs/Orbit.log` and
  rotated by the plugin's default strategy.

## 7. Window model

- Frameless, transparent window with CSS rounded corners and a custom chrome.
  Native window shadow is disabled (`shadow: false`) and the card itself is flat
  (no CSS drop shadow either); the 14 px transparent gutter is only a
  resize/morph margin, not a shadow.
- The title bar is a drag region (`data-tauri-drag-region`) that calls
  `startDragging()`. It contains the brand plus four buttons: mini view,
  fullscreen, minimize and close (double-clicking the drag strip toggles mini
  view).
- A frameless window has no native borders, so `WindowResizeEdges` recreates
  them: eight invisible handles (6 px along each side, 18 × 18 px at each
  corner) are positioned on the **visible card border** (inside the 14 px
  transparent gutter) and call `startResizeDragging(direction)` on pointer down,
  which runs the OS resize loop with the correct cursor and DPI handling. The
  handles are hidden in mini and fullscreen mode. The window keeps
  `minWidth: 340`, `minHeight: 440` for the card (native 368×468 including the
  14 px gutters).
- Fullscreen: the title bar button toggles native fullscreen through the native
  geometry animation. Entering reads the current window bounds and the current
  monitor bounds, marks the shell fullscreen (so gutter/radius/border disappear
  with the morph), animates the native window onto the monitor over 300 ms using
  `morph_window`, and only then flips the native fullscreen flag — without the
  animation the OS would jump the window into the screen corner. Leaving first
  flips the flag off, then animates back to the bounds remembered when entering
  fullscreen. Neither the fullscreen flag nor the fullscreen rectangle is
  persisted as the remembered window size. Escape leaves fullscreen before the
  mini-view escape handling.
- Mini view: `220 × 88` logical pixels. Entering mini saves the normal bounds,
  temporarily removes the minimum-size constraint (`setMinSize(null)`), enables
  always-on-top, disables resizing and animates the native window to the mini
  size around its current centre (shrink direction keeps the smooth native
  loop). Leaving mini restores the saved bounds and normal minimum size, turns
  always-on-top off and uses the same crossfade-then-invisible-resize strategy as
  fullscreen for the expansion direction. Entering mini from fullscreen leaves
  fullscreen first. The mini surface is a **deep drag region**
  (`data-tauri-drag-region="deep"`), so dragging any blank area moves the window
  while the expand/play controls remain clickable.
- The mini view is always on top; there is no user-facing pin preference for the
  normal window.
- Window geometry animation: `window_morph.rs` exposes `morph_window`. Shrinking
  (normal → mini) runs a 60 fps loop (16 ms frames, ease-out quart) on a
  background blocking task and applies size + position atomically with a single
  `SetWindowPos` per frame on the main thread. The command resolves after the
  final frame; every new call increments a generation counter and cancels the
  previous loop (`cancel_window_morph`). Expansions (mini → normal, normal →
  fullscreen) instead fade the card out, resize once while it is invisible (a
  one-frame morph) and fade/zoom the target layout back in, because a per-frame
  window resize makes the WebView2 surface lag behind and visibly wobble. The JS
  shell falls back to its old tween when the native command is unavailable.
- Remembered geometry is saved after a 600 ms debounce; mini, minimizing and
- A close request always hides the window to the tray; the tray menu's Quit item
  is the only way to exit the app. The minimize button performs a normal OS
  minimize.
- The main and celebration windows are declared with `create: false`. Rust
  loads and manages `AppState` first, then creates them, so a cold-login webview
  cannot invoke `bootstrap` before the state exists; the shell also retries
  transient handshake failures briefly before showing the fatal boot screen.
  The window is created hidden and shown after the first React paint (with a
  Rust-side fallback timer) to avoid a white flash. Before showing, the shell
  calls `fitWindowToMonitor()`: when the logical work area is smaller than the
  configured window, the window is scaled down proportionally and centred.
- Remembered geometry is saved after a 600 ms debounce; mini, minimizing and
  obviously invalid rectangles are ignored. On startup the saved rectangle is
  reused only if it intersects a monitor, and is clamped into that monitor's
  work area; otherwise the window is centred.

## 8. Frontend architecture

```
src/
├── api/        invoke wrappers, event subscription, native plugin wrappers
│               (the only place that knows Tauri)
├── components/ presentational + composite components and co-located CSS
├── components/chrome/    title bar, view nav, boot screen, resize edges
├── components/plugins/   schema-driven settings dialog, trust warning, plugin host mount
├── components/ui/        shared controls (Dropdown, TextField, ImagePicker, Switch, Modal, …)
├── hooks/      behaviour hooks (timer subscription, window mode, shortcuts)
├── i18n/       typed zh/en dictionaries + provider
├── lib/        framework-free utilities (audio, window controller, formatting)
├── plugins/    plugin catalogue, enable/config/trust helpers and runtime effects
│   └── host/   sandboxed Web Worker bridge for executable JavaScript plugins
├── store/      external stores + selectors (settings, ui, timer, history, plugins)
├── types/      IPC contract and shared types
├── views/      one component per top level view (timer/plugins/history/settings)
├── styles/     tokens.css, base.css and layout primitives
├── App.tsx     composition root
└── main.tsx    bootstrap
```

Rules:

- Components never import `@tauri-apps/api` directly; they consume `api/` or
  hooks/store slices. This keeps the UI testable in jsdom and the dependency
  direction one-way.
- State is split into small stores; components subscribe with selectors so a
  5 Hz timer tick only re-renders the readout, not the whole tree. The open
  plugin settings dialog lives in `store/ui.ts` and is rendered once by
  `App.tsx` through a portal.
- Animation is CSS-first. JS interpolation is reserved for native window
  geometry: the mini/normal morph and the fullscreen zoom share
  `morphWindow()` in `lib/windowController.ts`.
- Every user-visible string goes through the typed i18n dictionary.
- Plugin settings and the app settings pages share the same controls:
  `components/ui/Dropdown.tsx` (portal popover, 150 ms scale+fade, keyboard
  support), `TextField.tsx` (flat underline input, commits on blur/Enter),
  `ImagePicker.tsx` (horizontal strip of `data:`-URL tiles), plus `Switch`,
  `Modal` and `SettingsRow`. Plugin manifests only describe a schema; the shell
  renders it with these controls.
- Plugins are data **plus an optional, explicitly trusted code entry**:
  `src/plugins/catalog.ts` merges the built-in plugin with the manifests reported
  by Rust, `builtin.ts` holds the built-in white-noise schema, `config.ts` merges
  schema defaults with stored values, `resolve.ts` / `toggle.ts` decide what is
  active and enforce one plugin per kind, `trust.ts` decides when the trust
  warning and the `CODE` badge are needed, `icons.ts` maps manifest icon names to
  the bundled icon set, and `usePluginRuntime.ts` applies the declarative effects
  (Web Audio noise, dial CSS variables). The settings dialog
  (`components/plugins/`) is generic: it renders whatever schema the manifest
  declares.
- Executable JavaScript plugins are hosted by `components/plugins/PluginHost.tsx`
  → `src/plugins/host/usePluginHost.ts`: it fetches the source through
  `plugin_code`, builds the worker wrapper with `workerScript.ts`, keeps the RPC
  whitelist in `protocol.ts` (shared with the worker generator, so the two sides
  cannot drift), schedules JS heartbeats and terminates workers that become
  disabled/untrusted. The dialog and the trust warning write through the same
  optimistic `patchSettings()` path as the rest of the app, so every edit is
  validated and persisted by Rust (`update_settings`) and rolls back on failure.

## 9. Performance budget

Measured on the reference Windows machine (1080p, 150 % scaling, WebView2 158)
with the release build; the targets are what the design aims for.

| Metric           | Measured / target               | Notes                                                           |
| ---------------- | ------------------------------- | --------------------------------------------------------------- |
| Idle CPU         | ~0 % measured                   | no rAF loop, no polling in JS, one 200 ms OS thread             |
| Running CPU      | < 1 % target                    | one 200 ms tick, a handful of small React re-renders per second |
| Memory           | ~10 MB private, ~27 MB RSS      | WebView2 + React bundle; engine and history are kilobytes       |
| Windows binary   | 4.1 MB                          | single `pomodoro.exe`, no bundled Chromium                      |
| NSIS installer   | 1.53 MiB                        | Tauri/NSIS, downloaded WebView2 bootstrapper                    |
| Startup to paint | 0.8 – 1.4 s cold start measured | process start → first visible frame (WebView2 process warm-up)  |
| React bundle     | ~290 kB raw / ~90 kB gzip       | first paint is a static bundle served from the custom protocol  |

## 10. Security

- Strict CSP (`default-src 'self'`), no remote code, no network access. The only
  addition for executable plugins is `worker-src 'self' blob:` / `child-src 'self'
blob:` (the generated Blob Worker); there is no remote origin anywhere.
- `unsafe_code` is denied in Rust; the capability file allows only the window,
  event, notification, autostart, dialog and log APIs the app actually uses.
- `update_settings` re-validates and clamps every field in Rust; the shell is
  never trusted.
- **Declarative plugins** are data: Rust reads one `plugin.json` per top-level
  plugin folder, skips symbolic links, caps manifests at 64 KiB and the list at
  64 plugins, and validates every field (ids, text lengths, enums, hex colours,
  the settings schema, and the `code` declaration). Declarative effects are
  limited to a noise preset + volume and five validated hex colours; manifests
  cannot reference arbitrary paths, commands, URLs or CSS/scripts. `image`
  settings are read from inside the plugin folder (no symlinks, 64 KiB, png /
  jpg / jpeg / webp / svg) and inlined as `data:` URLs — the shell never gets a
  path.
- **Executable plugins require explicit trust.** A third-party manifest with a
  `code` block is only executed when it is enabled **and** present as `true` in
  `AppSettings.trustedPlugins`; the trust flag can only be written by the
  security warning in the plugins view (`trustedPlugins[id] = true`), and the
  Rust runtime re-checks the triple (enabled + trusted + has code) before every
  dispatch, so hand-editing `settings.json` cannot bypass the prompt. Trust is
  per id and survives plugin content updates; the UI has no revoke button, so
  revoking means editing the map or deleting the folder.
- **JavaScript sandbox limits**: each plugin runs in its own Blob Worker with no
  DOM, no Tauri IPC and no access to the app's stores. The generated wrapper
  injects only the `orbit` API (`on` / `off` / `toast` / `storage` /
  `getSettings` / `log`). The host re-validates every RPC (method whitelist,
  message/value size caps) and binds the plugin id on its side, so a worker
  cannot act as another plugin or call arbitrary commands. The worker is
  terminated when the plugin is disabled, untrusted or removed. The sandbox
  reduces risk but is **not** a security boundary.
- **Script privileges**: `executable` entries are spawned with the user's
  privileges. The process runs with its working directory inside the plugin
  folder, receives the event through environment variables and stdin, has
  stdout/stderr discarded, gets no console window on Windows, and is killed
  after 15 s. It can read and write whatever the user can; only the declared
  interpreter name (not a path) is accepted, and the entry must resolve inside
  the plugin folder.
- **Storage isolation**: plugin key/value documents are per id under
  `plugin-data/<id>/`, atomically written, capped at 64 KiB per value and 256 KiB
  per document, with corrupt documents quarantined. One plugin cannot address
  another plugin's document through the command layer.
- **Plugin settings** are declarative data as well: a manifest can only select
  from its own declared options, set a bounded number, toggle a boolean, type
  bounded text, pick a validated hex colour or choose one of its embedded images.
  There are no expressions, references or paths; the shell never evaluates
  plugin-provided strings as anything but data, and Rust drops non-scalar or
  oversized stored values before they reach the shell.

## 11. Related documents

| Document                              | Why it matters here                                                                                                                         |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| [PLUGINS.md](PLUGINS.md)              | Plugin folder layout, `plugin.json` reference, validation rules, executable runtime, hooks, heartbeat, data storage and the security model. |
| [DESIGN.md](DESIGN.md)                | Design tokens, layout metrics, the dial sizing formula and motion rules referenced by §7–§8.                                                |
| [DEVELOPMENT.md](DEVELOPMENT.md)      | Toolchain versions, local setup and the commands used to build and test the code described above.                                           |
| [USER-GUIDE.md](USER-GUIDE.md)        | The user-facing behaviour behind §5–§7 (plugins, tray, mini view, settings reference).                                                      |
| [FAQ.md](FAQ.md)                      | Practical answers about timing accuracy, offline operation, plugins and platform support.                                                   |
| [SECURITY.md](../SECURITY.md)         | Vulnerability reporting and the security guarantees summarised in §10.                                                                      |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Repository conventions (IPC contract rules, i18n, tests) for changing this architecture.                                                    |
| [README.md](../README.md)             | Project overview, quick start and documentation index.                                                                                      |
| [README.zh-CN.md](../README.zh-CN.md) | 简体中文项目说明、快速开始与文档索引。                                                                                                      |

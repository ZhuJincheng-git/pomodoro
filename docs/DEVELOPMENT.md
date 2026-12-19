# 开发指南

本文档描述如何在 Windows（以及 macOS）上从源码构建、开发和调试 Orbit。运行时行为、
IPC 契约与安全边界见 [`ARCHITECTURE.md`](ARCHITECTURE.md)；设计规范见
[`DESIGN.md`](DESIGN.md)；插件格式见 [`PLUGINS.md`](PLUGINS.md)。

## 1. 工具链

以下版本是当前仓库实际验证过的组合（Windows 11 x64）：

| 工具                           | 版本                                             | 用途                                               |
| ------------------------------ | ------------------------------------------------ | -------------------------------------------------- |
| Node.js                        | 22.17.1（`engines` 要求 >= 22.12.0）             | 前端构建、测试、Tauri CLI                          |
| pnpm                           | 12.16.1（`packageManager` 字段锁定）             | 包管理与脚本                                       |
| Rust                           | 1.100.1（MSVC，`stable-x86_64-pc-windows-msvc`） | Tauri 后端；`Cargo.toml` 的 MSRV 为 1.92           |
| Visual Studio 2022 Build Tools | 17.14.8                                          | MSVC v143 编译器、Windows SDK、链接器              |
| WebView2 Runtime               | 158.0.4370.61（Evergreen）                       | 渲染前端（Windows 10 需单独安装，Windows 11 自带） |
| Tauri CLI                      | 2.13.0（`@tauri-apps/cli`）                      | `pnpm tauri:*` 脚本                                |
| Python                         | 3.13.3 + Pillow 12.2.0                           | 生成应用图标、合成文档截图                         |
| Git                            | 2.49.0                                           | 版本管理（仓库尚未初始化 Git 时可跳过）            |

`.vscode/` 中推荐了 Tauri、rust-analyzer、ESLint、Prettier 扩展；`settings.json` 已
配置保存时格式化与 ESLint 自动修复。

## 2. Windows 环境准备

### 2.1 Node.js 与 pnpm

1. 安装 Node.js 22 LTS（安装包或 `winget install OpenJS.NodeJS.LTS`），确认
   `node --version` 输出 `v22.x`。
2. 启用 corepack 以使用 `package.json` 中锁定的 pnpm 版本：

   ```powershell
   corepack enable pnpm
   pnpm --version   # 应为 12.16.1
   ```

   也可以手动安装：`npm install -g pnpm@12.16.1`。

### 2.2 Rust（MSVC）

1. 安装 [rustup](https://rustup.rs)，选择 **MSVC** 工具链（Windows 上的默认选项）。
2. 安装完成后重新打开终端，确认：

   ```powershell
   rustc --version
   cargo --version
   ```

   本项目固定使用 `stable`；`Cargo.toml` 中 `rust-version = "1.92"` 是 MSRV，当前
   验证版本为 1.100.1。

> `rustup` 默认把 `cargo.exe` 放在 `%USERPROFILE%\.cargo\bin`。如果安装了自定义
> `CARGO_HOME`，请把 `<CARGO_HOME>\bin` 加入 `PATH`；`scripts/common.ps1` 会检查
> 当前进程的 `CARGO_HOME`、持久化的用户/机器级 `CARGO_HOME` 以及
> `%USERPROFILE%\.cargo\bin`，`pnpm gate` 也复用它来定位工具链。

### 2.3 Visual Studio 2022 Build Tools

Rust 的 MSVC 目标需要 C++ 链接器：

1. 下载 [Visual Studio 2022 Build Tools](https://visualstudio.microsoft.com/downloads/)；
2. 在安装器中勾选 **“使用 C++ 的桌面开发”** 工作负载，确认包含：
   - MSVC v143 - VS 2022 C++ x64/x86 生成工具；
   - Windows 10/11 SDK（任一受支持的版本）；
3. 安装完成后无需打开 IDE，`rustup` 会自动探测 MSVC。

如果 `rustc` 报 `link.exe not found` 或 `msvc targets are not installed`，说明该工作
负载没有装全，重新运行 Visual Studio Installer 修复即可。

### 2.4 WebView2

- Windows 11 自带 Evergreen WebView2 Runtime；
- Windows 10 需要安装
  [Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)，
  开发模式与免安装 exe 都依赖系统运行时；
- NSIS 安装包使用 `downloadBootstrapper` 模式，安装时会自动为缺少运行时的用户
  下载 WebView2。

### 2.5 （可选）Python + Pillow

只有重新生成图标或合成截图时才需要：

```powershell
python -m pip install pillow
```

## 3. 安装依赖并运行

```powershell
# 1. 安装 Node 依赖（会校验 pnpm-lock.yaml）
pnpm install

# 2. 启动开发模式：Vite dev server + Tauri 窗口
pnpm tauri:dev
```

`tauri.conf.json` 的 `beforeDevCommand` 会自动执行 `pnpm dev`（Vite，固定端口
1420，`strictPort: true`），因此通常只需要运行 `pnpm tauri:dev`。Rust 代码改动会
触发重新编译并重启应用，前端代码走 Vite 热更新。

如果 `cargo` 不在 `PATH` 中，使用 Windows 辅助脚本，它会先定位 Rust 工具链再调用
Tauri CLI，并在缺少 `node_modules` 时自动安装依赖：

```powershell
pnpm app:dev
```

> 只运行 `pnpm dev` 只会启动浏览器中的 Vite 页面，缺少 Tauri IPC 时会停留在启动
> 错误界面，仅适合调试纯样式。

首次编译 Rust 依赖需要几分钟（取决于机器），之后增量构建通常在数秒内完成。

## 4. 常用命令

所有命令在仓库根目录执行，除非另有说明。

| 命令                                                   | 说明                                           |
| ------------------------------------------------------ | ---------------------------------------------- |
| `pnpm install`                                         | 安装/同步 Node 依赖（锁定 `pnpm-lock.yaml`）   |
| `pnpm tauri:dev`                                       | 启动 Tauri 开发模式（推荐）                    |
| `pnpm app:dev`                                         | Windows 辅助脚本版开发模式（自动寻找 cargo）   |
| `pnpm dev`                                             | 仅启动 Vite dev server（无 Tauri 能力）        |
| `pnpm build`                                           | 类型检查 + 构建前端到 `dist/`                  |
| `pnpm preview`                                         | 预览已构建的前端（无 Tauri 能力）              |
| `pnpm gate`                                            | 完整质量门禁（见下）                           |
| `pnpm gate -SkipRust`                                  | 只跑前端检查（改 UI/样式时更快）               |
| `pnpm gate -SkipFrontend`                              | 只跑 Rust 检查                                 |
| `pnpm typecheck`                                       | `tsc --noEmit`                                 |
| `pnpm lint` / `pnpm lint:fix`                          | ESLint（flat config，含类型感知规则）          |
| `pnpm test` / `pnpm test:watch` / `pnpm test:coverage` | Vitest（jsdom）单测与覆盖率                    |
| `pnpm format` / `pnpm format:check`                    | Prettier 全量格式化 / 校验                     |
| `pnpm app:build`                                       | Windows 发布构建：`pomodoro.exe` + NSIS 安装包 |
| `pnpm app:build -- -NoBundle`                          | 只构建 `pomodoro.exe`，不生成安装包            |
| `pnpm tauri:build`                                     | 直接调用 `tauri build`（跨平台通用入口）       |
| `pnpm tauri`                                           | Tauri CLI 透传，例如 `pnpm tauri icon`         |

`pnpm gate` 调用 `scripts/gate.ps1`，按顺序执行（任一步失败即中止）：

1. `prettier --check .`
2. `tsc --noEmit`
3. `eslint .`
4. `vitest run`
5. `vite build`
6. `cargo fmt --check`
7. `cargo clippy --all-targets -- -D warnings`
8. `cargo test`

它使用 Windows 自带的 PowerShell；macOS / Linux 上可安装 PowerShell 7 后手动执行
`pwsh scripts/gate.ps1`（`package.json` 里的 `pnpm gate` 调用的命令名是 `powershell`），
或者按上面的列表逐项手动运行。CI 保留前后端拆分的 job，但运行的是同一组检查；
提交 PR 前只需保证 `pnpm gate` 通过。

Rust 侧命令在 `src-tauri/` 目录执行：

```powershell
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 5. 项目结构

```text
pomodoro/
├── .github/                 CI、Release 工作流、issue/PR 模板
├── docs/                    ARCHITECTURE / PLUGINS / DESIGN / DEVELOPMENT /
│   │                        USER-GUIDE / FAQ
│   └── assets/              README 截图（由维护者生成）
├── examples/
│   └── plugins/             可复制的示例插件（rain-noise / neon-dial / focus-quote）
├── public/                  favicon.svg
├── scripts/                 Windows 构建辅助脚本、质量门禁、图标生成、截图采集与合成
├── src/                     React 前端
│   ├── api/                 invoke / 事件 / 窗口 / 原生插件封装（唯一接触 Tauri 的层）
│   ├── components/          chrome、timer、mini、history、settings、ui、plugins
│   ├── hooks/               启动、快捷键、拨盘尺寸、上次视图等行为
│   ├── i18n/                zh/en 类型化字典与 provider
│   ├── lib/                 音频引擎、统计、时间格式化、窗口控制等纯工具
│   ├── plugins/             插件目录、内置插件、设置合并、运行时效果、排他/信任逻辑
│   │   └── host/            可执行 JS 插件的沙箱 Worker 宿主（协议、包装脚本、心跳）
│   ├── store/               settings / timer / history / plugins / ui 外部 store
│   ├── styles/              tokens、base、shell、ui、timer、settings、plugins、history
│   ├── types/contract.ts    前端与 Rust 的 IPC 契约（唯一来源）
│   ├── views/               timer / plugins / history / settings 四个视图
│   ├── App.tsx              组合根
│   └── main.tsx             入口
├── src-tauri/               Rust 后端
│   ├── capabilities/        Tauri 能力（权限）配置
│   ├── icons/               由 `tauri icon` 生成的各平台图标
│   ├── src/
│   │   ├── engine/          纯计时状态机 + 会话排程（含单元测试）
│   │   ├── commands.rs      IPC 命令层
│   │   ├── events.rs        Rust → 前端事件发布
│   │   ├── history.rs       历史记录存储与 CSV 导出
│   │   ├── notify.rs        系统通知（提醒方式为 system 时）
│   │   ├── plugins.rs       插件清单发现、校验与打开目录
│   │   ├── plugin_runtime.rs 可执行插件运行时：事件派发、进程派生、心跳、计时器钩子
│   │   ├── plugin_storage.rs 插件私有键值存储（按 id 隔离、原子写入、容量上限）
│   │   ├── settings.rs      设置模型、默认值与校验
│   │   ├── state.rs         运行时共享状态与编排
│   │   ├── storage_location.rs 数据目录解析（默认 / 自定义 / 便携）与迁移
│   │   ├── store.rs         JSON 原子读写
│   │   ├── tray.rs          托盘图标、菜单与提示
│   │   ├── lib.rs           Tauri 应用装配
│   │   └── main.rs          二进制入口
│   ├── Cargo.toml
│   └── tauri.conf.json
├── app-icon.svg             扁平应用图标源文件（唯一的图标真源）
├── pomodoro.html            最初的设计参考稿（不参与构建）
├── index.html
├── package.json / pnpm-lock.yaml / vite.config.ts / tsconfig.json
├── eslint.config.js / .prettierrc.json / .editorconfig
└── README.md / README.zh-CN.md / CONTRIBUTING.md / CHANGELOG.md / LICENSE / SECURITY.md
```

## 6. 测试、Lint 与格式化

- **一键门禁**：`pnpm gate` 串行运行 Prettier 检查、tsc、ESLint、Vitest、Vite
  build、cargo fmt / clippy / test，是提交前唯一必须跑的命令；细节见第 4 节。
- **前端单测**：Vitest + jsdom，测试文件与被测模块同目录（`*.test.ts(x)`），
  `src/test/setup.ts` 负责加载 `@testing-library/jest-dom`；插件相关逻辑有
  `src/plugins/resolve.test.ts`、`toggle.test.ts`、`config.test.ts`（设置 schema
  的默认值/回退/裁剪）、`trust.test.ts`（信任判定），可执行宿主有
  `src/plugins/host/qualify.test.ts`、`workerScript.test.ts`、`heartbeat.test.ts`、
  `src/plugins/pluginToast.test.ts`、`src/components/plugins/PluginHost.test.tsx` 与
  `PluginsView.trust.test.tsx`，共享控件有 `src/components/ui/controls.test.tsx`。
- **Rust 单测**：内联在各模块的 `#[cfg(test)] mod tests` 中，使用临时目录测试
  持久化与插件扫描，不依赖真实用户目录。插件清单与设置 schema 校验、
  `pluginSettings` / `trustedPlugins` 的清洗、`plugin_runtime.rs` 的事件映射 /
  心跳采样 / 进程监督、`plugin_storage.rs` 的隔离与容量上限都有独立测试。
- 当前测试基线为 **111** 个前端测试（17 个测试文件）与 **139** 个 Rust 单测
  （均可用 `pnpm test` 与 `cargo test` 复核）；具体数量以 `pnpm gate` 的实际输出
  为准，新增测试时不需要同步文档里的这个数字。
- **ESLint**：`eslint.config.js` 使用 typescript-eslint 的 type-checked 规则，
  禁止 floating promise、未使用变量等；`no-console` 只允许 `warn`/`error`。
- **Prettier**：`.prettierrc.json` 为单引号、分号、`printWidth: 100`，Markdown 单独
  设为 96 列且 `proseWrap: "preserve"`。提交前运行 `pnpm format:check`。
- **rustfmt / clippy**：使用默认 rustfmt 配置；`clippy` 在 `Cargo.toml` 中启用了
  `all`、`explicit_iter_loop`、`redundant_clone`，CI 以 `-D warnings` 运行。
- `.editorconfig` 统一 UTF-8、LF、2 空格缩进（Rust/TOML 为 4 空格，PowerShell 为
  4 空格）。

CI 会在 `windows-latest` 上执行同样的 Rust 检查，并在 Ubuntu 上执行前端检查，见
`.github/workflows/ci.yml`。

## 7. 手动验证插件

插件清单在启动时扫描，并在 `update_settings` / `plugins_list` 之后重新加载。开发时
可以用仓库里的示例快速验证整条链路：

```powershell
$target = Join-Path $env:APPDATA 'com.orbit.pomodoro\plugins'
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -Recurse examples\plugins\rain-noise $target
Copy-Item -Recurse examples\plugins\neon-dial $target
Copy-Item -Recurse examples\plugins\focus-quote $target
# 重启 Orbit → 插件页应出现 Rain noise、Neon dial 与 Focus quote
```

### 纯声明式插件

- 两个声明式插件同时出现在「已安装」分组，作者与版本显示正确，**没有** `CODE`
  徽标；
- 两个插件行都在开关左侧显示齿轮按钮；点击后打开同一个设置对话框；
- `Rain noise` 的对话框有音色选项（白 / 粉红 / 棕）与 0–100 音量滑杆：拖动音量时
  声音与音色切换均即时生效；`Neon dial` 的对话框有五个圆形色板，改色后拨盘立即
  变色；
- 关闭并重启后，之前改过的插件设置值仍然保留（写在 `settings.json` 的
  `pluginSettings` 里）；
- 启用 `Rain noise` 会关闭内置白噪音和其它环境音插件；
- 启用 `Neon dial` 后拨盘颜色变化，停用后恢复主题颜色；
- 清单写错（例如大写 `id`、非法颜色、`select` 默认值不在选项里）时插件被跳过，
  `Orbit.log` 中有警告；
- 删除文件夹并重启后插件消失，应用仍可正常启动（残留的 `pluginSettings` 无害）。

### 可执行插件（信任 + JS Worker）

`Focus quote` 是 JavaScript 可执行示例，用来验证信任流程、沙箱事件与私有存储：

1. **`CODE` 徽标**：插件行名称右侧出现 `CODE` 徽标，悬停提示「此插件会执行代码，
   请确认来源可信。」；
2. **信任警告**：第一次打开开关时弹出「启用可执行插件？」对话框，正文说明风险、
   显示插件名与作者。点「取消」后开关保持关闭，`settings.json` 的
   `trustedPlugins` 不写入；再次打开仍会询问；
3. **确认信任**：点「仍要启用」后插件启用，`settings.json` 中出现
   `"trustedPlugins": { "example.focus-quote": true }`；之后停用 / 重新启用**不会**
   再弹警告；
4. **设置对话框**：齿轮按钮打开对话框，包含 `text`（单行文本框，失焦 / 回车提交，
   剩余字符 ≤ 10 时显示计数）、`dropdown`（动画下拉框，键盘可用）与 `image`
   （横向图片条，`sun` / `moon` 两张内嵌 SVG）三种控件；修改后立即写回
   `pluginSettings`；
5. **事件与 Toast**：完成一个专注段后出现带鼓励语的 Toast，文本末尾的计数每次
   +1；等待 25 分钟太长时，可先退出应用，把 `settings.json` 的 `rhythmId` 改为
   `custom`、`customRhythm.focusMin` 改为 `1`、`every` 改为 `1` 后重启（界面不提供
   自定义节奏编辑，验证完请改回）；
6. **私有存储**：退出应用后查看
   `%APPDATA%\com.orbit.pomodoro\plugin-data\example.focus-quote\storage.json`，
   内容是 `{"completed":"<次数>"}`；重启后计数从该文件继续；
7. **Worker 重建**：把插件停用再启用（修改 `storage.json` 后同样需要停用再启用）
   Worker 会重新创建，并重新收到补发的 `app.started`；

JS 宿主错误可以在开发者工具（右键 → 检查）Console 中看到 `[plugin:<id>]` 前缀的
日志；插件抛错时每个会话最多弹一条「插件运行出错」Toast，并写入 `Orbit.log`。

### 心跳（手动）

仓库没有内置心跳示例，可在插件的**本地副本**上临时验证（不要提交）：

1. 在 `plugin.json` 的 `code.hooks` 里加入 `"heartbeat"`，并增加
   `"heartbeat": { "mode": "periodic", "intervalSec": 10 }`；
2. 在 JS 入口里加 `orbit.on('heartbeat', (p) => orbit.log('heartbeat', p));`；
3. 重启并启用后，Console 中每约 10 秒出现一次 `heartbeat`，载荷含 `dueAt`（ISO
   时间）与 `intervalSec`；切换到 `"mode": "normal"`（`meanSec` / `stddevSec` /
   `minSec` / `maxSec`）后间隔应随机波动且始终落在 `[minSec, maxSec]`；
4. `executable` 插件的心跳由 Rust 线程派发（每秒检查），可通过脚本把
   `ORBIT_EVENT` 追加到 `ORBIT_PLUGIN_DATA` 下的日志文件来验证。

### `executable` 脚本（手动）

仓库不附带脚本示例（避免要求额外解释器）。用 Node.js 临时验证：

1. 新建 `%APPDATA%\com.orbit.pomodoro\plugins\dev.notify\plugin.json`：`kind` 为
   `ambient`、`ambient.volume` 为 `0`，`code` 为
   `{ "runtime": "executable", "entry": "notify.js", "interpreter": "node",
"hooks": ["app.started", "focus.completed"] }`；
2. 同目录放 `notify.js`：

   ```js
   const fs = require('node:fs');
   const path = require('node:path');
   const line = `${process.env.ORBIT_EVENT} ${process.env.ORBIT_PAYLOAD}\n`;
   fs.appendFileSync(path.join(process.env.ORBIT_PLUGIN_DATA, 'events.log'), line);
   ```

3. 重启并启用（需要走信任流程）；完成一个专注段后检查
   `plugin-data\dev.notify\events.log`，应出现 `app.started` 与 `focus.completed`
   两行 JSON 载荷；进程最长 15 秒，stdout / stderr 被丢弃；
4. 把 `interpreter` 改成不存在的命令、或把 `entry` 指到插件文件夹外，可验证失败
   只记 `Orbit.log` 警告、不影响计时。

### 通用检查点

- 心跳间隔、`trustedPlugins`、`pluginSettings` 与存储值都写入本机文件，不产生网络
  请求；
- 停用插件后 Worker / 后续进程派发停止，拨盘与音频恢复主题默认。

插件格式、设置 schema、事件/心跳与校验规则的完整说明见 [`PLUGINS.md`](PLUGINS.md)。

## 8. 图标与截图生成

### 应用图标

应用图标以仓库根目录的 `app-icon.svg` 为唯一源文件（扁平珊瑚色圆角方块 + 奶油色
表盘），通过 Tauri CLI 生成各平台尺寸：

```powershell
pnpm icons                        # tauri icon app-icon.svg → src-tauri/icons/**
```

- 不要手工编辑 `src-tauri/icons/` 下的文件，改动会在下次生成时被覆盖；
- `public/favicon.svg` 是同一份 SVG 的副本，修改 `app-icon.svg` 后同步复制；
- `src-tauri/build.rs` 已把 `src-tauri/icons/` 声明为构建输入：重新生成图标后执行
  `pnpm tauri build` 会强制重新编译 Windows 图标资源，避免 exe / 任务栏 / 托盘继续
  使用旧图标；只替换 exe 而不重新构建时，Windows 还可能缓存旧图标；
- 修改图标后提交 `app-icon.svg`、`public/favicon.svg` 与 `src-tauri/icons/` 的变动。

### 文档截图

截图由两个脚本生成（应用必须正在运行且窗口可见）：

```powershell
# 1. 截取窗口卡片区域（自动去掉透明边距，按 DPI 缩放）
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-timer.png
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-mini.png -LogicalWidth 240 -LogicalHeight 108 -Gutter 10
#    插件设置对话框是主窗口的一部分：安装 focus-quote 示例并在「插件」页打开设置对话框后截取整个窗口
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-plugin-settings.png
#    信任警告同样是主窗口的一部分：启用 focus-quote 时在警告对话框弹出后截取
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-trust-dialog.png

# 2. 圆角遮罩 + 投影 + 主题渐变背景，可下采样
python scripts/compose-screenshot.py docs/assets/raw-timer.png docs/assets/screenshot-timer.png --output-width 860
python scripts/compose-screenshot.py docs/assets/raw-mini.png docs/assets/screenshot-mini.png --mini --dark
python scripts/compose-screenshot.py docs/assets/raw-plugin-settings.png docs/assets/screenshot-plugin-settings.png --output-width 860
python scripts/compose-screenshot.py docs/assets/raw-trust-dialog.png docs/assets/screenshot-trust-dialog.png --output-width 860
```

普通窗口逻辑尺寸为 888×708，迷你窗口为 240×108；`capture-screenshot.ps1` 的
`-Gutter` 参数对应 14 / 10。插件设置对话框和普通视图共用同一个窗口尺寸，截取时
先把窗口调整到 860×680 卡片（888×708 原生窗口）并打开对话框；`screenshot-trust-dialog.png`
建议展示启用 `focus-quote` 时的信任警告。截图命名与展示要求见
[`assets/README.md`](assets/README.md)。

## 9. Windows 发布构建

```powershell
pnpm app:build                       # pomodoro.exe + NSIS 安装包
pnpm app:build -- -NoBundle          # 只构建 exe
```

产物位置：

| 文件        | 路径                                                             |
| ----------- | ---------------------------------------------------------------- |
| 可执行文件  | `src-tauri/target/release/pomodoro.exe`                          |
| NSIS 安装包 | `src-tauri/target/release/bundle/nsis/Orbit_1.1.0_x64-setup.exe` |

安装包为 **current user** 模式（无需管理员权限），支持简体中文与英文安装界面，
包含 WebView2 下载引导程序。

发布新版本前需要同步以下版本号并更新 `CHANGELOG.md`：

1. `package.json` 的 `version`；
2. `src-tauri/tauri.conf.json` 的 `version`；
3. `src-tauri/Cargo.toml` 的 `[package] version`；
4. 构建一次（或 `cargo check`）以刷新 `Cargo.lock`；
5. 提交后打 `vX.Y.Z` 标签并推送，`.github/workflows/release.yml` 会构建 Windows 与
   macOS 产物、上传到草稿 Release，并附加独立的 `pomodoro.exe`。

目前发布产物**没有代码签名**：Windows SmartScreen 会提示未知发布者，macOS
Gatekeeper 会要求手动确认，这是预期行为。

## 10. macOS 构建说明

- 需要在 macOS 上构建，无法从 Windows 交叉编译；
- 依赖：Xcode Command Line Tools（`xcode-select --install`）、Rust stable、
  Node.js 22 / pnpm；
- 透明窗口依赖 `tauri.conf.json` 的 `app.macOSPrivateApi: true` 与 Cargo 中
  `tauri` 的 `macos-private-api` feature（两者都已启用）。使用私有 API 的应用
  **不能上架 Mac App Store**，只能通过 Developer ID 分发；
- 共享配置里的 `bundle.targets` 只列出了 Windows 的 `nsis`，在 macOS 上请显式指定
  打包类型：

  ```bash
  pnpm exec tauri build --bundles app,dmg
  ```

  产物位于 `src-tauri/target/release/bundle/macos/Orbit.app` 与
  `src-tauri/target/release/bundle/dmg/`；

- 仓库没有配置签名身份与公证（`bundle.macOS.signingIdentity` 未设置），本地构建
  的 `.app` 可以直接运行；分发给他人时首次打开需要在“系统设置 → 隐私与安全性”
  中允许，或使用 `xattr -dr com.apple.quarantine /Applications/Orbit.app`。

## 11. 本地数据

开发时修改设置会直接写入真实用户数据目录，重置方式：

所有用户文件都在同一个数据目录下（设置 → 数据 可查看/更改；便携版为程序旁
`data/`）：

| 文件     | 数据目录下       | macOS 默认位置                                                    |
| -------- | ---------------- | ----------------------------------------------------------------- |
| 设置     | `settings.json`  | `~/Library/Application Support/com.orbit.pomodoro/settings.json`  |
| 历史     | `sessions.json`  | `~/Library/Application Support/com.orbit.pomodoro/sessions.json`  |
| 插件     | `plugins\`       | `~/Library/Application Support/com.orbit.pomodoro/plugins/`       |
| 插件数据 | `plugin-data\`   | `~/Library/Application Support/com.orbit.pomodoro/plugin-data/`   |
| 日志     | `logs\Orbit.log` | `~/Library/Application Support/com.orbit.pomodoro/logs/Orbit.log` |

Windows 默认数据目录：`%APPDATA%\com.orbit.pomodoro`。

删除 `settings.json` 后下次启动会重新执行“首次运行”逻辑（按系统语言/主题初始化），
删除 `sessions.json` 会清空历史，删除 `plugins\` 会移除第三方插件。删除
`plugin-data\<id>\` 会清除对应插件的私有存储（停用 / 删除插件都不会自动清除）。

## 12. 常见问题排查

| 现象                                  | 原因                                                                   | 处理                                                                                                                                            |
| ------------------------------------- | ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `cargo` / `rustc` 不是内部或外部命令  | Rust 未安装，或 `cargo.exe` 不在 `PATH`                                | 重新打开终端；把 `<CARGO_HOME>\bin` 或 `%USERPROFILE%\.cargo\bin` 加入 `PATH`；或直接使用 `pnpm app:dev` / `pnpm app:build`（脚本会定位工具链） |
| 启动报 WebView2 相关错误、窗口空白    | 系统缺少 WebView2 Runtime                                              | 安装 Evergreen WebView2 Runtime；Windows 11 通常已自带                                                                                          |
| `Error: Port 1420 is already in use`  | Vite 使用固定端口且 `strictPort: true`                                 | 找到占用进程：`Get-NetTCPConnection -LocalPort 1420 \| Select-Object OwningProcess`，结束该进程或改用 `TAURI_DEV_HOST` 在另一台机器上开发       |
| 首次 `pnpm app:build` 卡在下载 NSIS   | Tauri bundler 首次构建需要下载 NSIS 工具链                             | 检查代理/网络后重试；离线环境可设置 `HTTP_PROXY`/`HTTPS_PROXY` 或提前缓存                                                                       |
| 首次 Rust 编译非常慢                  | 需要编译完整 Tauri 依赖树                                              | 属正常现象，之后为增量编译；`src-tauri/target/` 可能占用数 GB                                                                                   |
| `pnpm install` 报 pnpm 版本不匹配     | 未启用 corepack 或全局 pnpm 版本过旧                                   | `corepack enable pnpm` 后重试，或安装 `pnpm@12.16.1`                                                                                            |
| `pnpm gate` 第一步 Prettier 失败      | 代码未按 Prettier 格式化                                               | `pnpm exec prettier --write <改动的文件>` 或 `pnpm format` 后重新运行                                                                           |
| `pnpm gate` 找不到 `cargo`            | PowerShell 会话的 `PATH` 里没有 Rust 工具链                            | 把 `%USERPROFILE%\.cargo\bin` 加入 `PATH` 后重开终端；脚本会自动检查 `CARGO_HOME`（含持久化的用户/机器级变量）与 `%USERPROFILE%\.cargo\bin`     |
| `pnpm gate` 在 Vite build 后失败      | 前端检查通过、Rust 检查失败（或反之）                                  | 按输出定位；只想快速跑一侧时用 `pnpm gate -SkipRust` / `pnpm gate -SkipFrontend`                                                                |
| 透明窗口在远程桌面/虚拟机中显示为黑底 | 宿主机不支持透明合成                                                   | 属系统限制；本地桌面环境正常                                                                                                                    |
| 窗口显示在屏幕外或标题栏被挡住        | 小屏幕/高缩放下逻辑工作区不足                                          | 启动时会自动按比例缩小并居中；若仍异常，删除 `settings.json` 中的 `windowBounds` 后重启                                                         |
| macOS 上窗口没有圆角/透明失效         | 未启用 `macos-private-api`                                             | 确认 `Cargo.toml` 的 `tauri` features 与 `tauri.conf.json` 的 `macOSPrivateApi` 均为 `true`                                                     |
| 窗口拖不动                            | 无边框窗口不会自带拖动区域                                             | 拖动标题栏区域；标题栏已设置 `data-tauri-drag-region`，双击标题栏切换迷你视图                                                                   |
| 插件装好后没有出现                    | 清单只在启动时扫描 / 目录层级不对 / 清单非法                           | 重启应用；确认路径为 `plugins\<文件夹>\plugin.json`；查看 `Orbit.log` 中的警告；详见 [`PLUGINS.md`](PLUGINS.md)                                 |
| 可执行插件启用时没有弹出信任警告      | 该 id 之前已被信任 / 插件没有 `code` 块                                | 检查 `settings.json` 的 `trustedPlugins`；只有第三方可执行插件首次启用才弹警告；撤销信任见 [`PLUGINS.md`](PLUGINS.md) 第 2 节                   |
| 插件行没有 `CODE` 徽标                | 插件是纯声明式或内置，或窗口太窄                                       | 徽标只出现在带 `code` 块的第三方插件行上，容器宽度 ≤ 520px 时隐藏；确认清单 `code` 块已通过校验                                                 |
| 可执行插件启用后没有任何 Toast / 行为 | `hooks` 未订阅该事件 / JS 未注册 handler / 脚本派生失败                | 对比清单 `hooks` 与运行时代码；看 Console 的 `[plugin:<id>]` 与 `Orbit.log`；脚本需要可用的 `interpreter`；详见第 7 节                          |
| JS 插件报错                           | 插件抛错 / RPC 参数非法 / 存储超限                                     | 每个会话最多一条错误 Toast；查看 Console 与 `Orbit.log`；修复后重启应用或让清单重新扫描                                                         |
| 脚本插件没有效果、看不到输出          | stdout / stderr 被丢弃 / 进程超时 15 秒                                | 让脚本把结果写入 `ORBIT_PLUGIN_DATA` 下的日志文件；把长任务拆到自己的进程或改用 JS 插件                                                         |
| 心跳没有触发                          | `hooks` 未包含 `"heartbeat"` / 未声明 `heartbeat` / `intervalSec` 非法 | 同时声明 `code.hooks` 中的 `"heartbeat"` 与 `code.heartbeat`；间隔必须在 10 秒–24 小时内，`normal` 模式还要满足 `minSec ≤ meanSec ≤ maxSec`     |
| 插件私有存储没有写入                  | 值超过 64 KiB / 文档超过 256 KiB / key 非法                            | 缩小数据或改用脚本自己写文件；key 只能是 `[a-z0-9_.-]{1,64}`；查看 `Orbit.log` 与 `plugin-data` 下的隔离文件                                    |
| 图片设置项不显示图片                  | 图片不在插件文件夹内 / 是符号链接 / 格式或大小不符                     | 使用 `png` / `jpg` / `jpeg` / `webp` / `svg`，相对路径位于插件文件夹内，≤ 64 KiB                                                                |
| 深色主题下窗口边距出现不透明黑边      | 文档或窗口被设置了 `color-scheme` / 窗口背景色                         | 确认 `index.html` 没有 `color-scheme` meta、`tokens.css` 没有声明 `color-scheme`，且 `tauri.conf.json` 的 `backgroundColor` 为 `#00000000`      |

## 13. 提交约定

- 一个 PR 只做一件事，标题使用 `feat:` / `fix:` / `docs:` / `refactor:` / `chore:`
  之类的前缀；
- 修改用户可见文案时同步更新 `src/i18n/zh.ts` 与 `en.ts`；
- 修改设置或 IPC 时同步更新 `src/types/contract.ts` 与 `src-tauri/src/`，并更新
  `docs/ARCHITECTURE.md`；
- 修改插件格式、设置 schema、`code` 运行时、事件与心跳、私有存储或校验规则时同步
  更新 `src-tauri/src/plugins.rs` / `plugin_runtime.rs` / `plugin_storage.rs`、
  `docs/PLUGINS.md`、`SECURITY.md` 与 `examples/plugins/`；
- 提交前运行 `pnpm gate`（见第 4 节），详见 [`CONTRIBUTING.md`](../CONTRIBUTING.md)。

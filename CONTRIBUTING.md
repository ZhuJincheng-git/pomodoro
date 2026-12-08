# 贡献指南

感谢你愿意帮助 Orbit！本文档说明如何报告问题、提交代码与文档，以及仓库的硬性
约定。第一次参与开源也没关系 —— 只要 PR 清晰、可复现、经过验证，就欢迎。

参与本项目即表示你同意遵守 [行为准则](CODE_OF_CONDUCT.md)。安全漏洞请**不要**走
公开 issue，按 [SECURITY.md](SECURITY.md) 的流程私密报告。

## 1. 可以贡献什么

- **Bug 报告**：使用仓库的 Bug report issue 模板，附上版本、系统、复现步骤与日志；
- **功能建议**：使用 Feature request 模板。请先确认它符合 Orbit 的定位：安静、
  低占用、完全离线、无账号、无遥测；
- **代码**：修 bug、改进性能、完善无障碍与测试；
- **文档**：README、用户指南、FAQ 的错误与补充；
- **翻译**：目前只发布简体中文与 English 两种界面语言，文案改进同样欢迎。

以下方向不在项目计划内，请勿为此提交 PR：云同步 / 账号体系、遥测与统计上报、
联网更新、社交功能、Linux / 移动端适配（1.x）、插件市场 / 远程安装插件、**绕过信任
警告自动执行第三方插件代码**（可执行插件必须由用户显式信任）。

## 2. 开发环境

完整的工具链版本、Windows 环境准备、命令与排错见
[`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md)。最短路径：

```powershell
pnpm install
pnpm tauri:dev

# 提交前：一条命令跑完所有检查
pnpm gate
```

需要 Node.js 22、pnpm 12、Rust stable（MSVC）与 Visual Studio 2022 Build Tools
（C++ 桌面开发工作负载）。不需要单独安装 Tauri CLI，它由 `@tauri-apps/cli` 提供。

## 3. 仓库约定

改动代码前请先了解 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) 与
[`docs/DESIGN.md`](docs/DESIGN.md) 中的约定：

### 3.1 前端

- **组件不得直接导入 `@tauri-apps/api`**。所有 IPC 走 `src/api/`，行为放进
  `hooks/` 或 `store/`，这样组件可以在 jsdom 中测试；
- 状态使用 `src/store/` 中的小型外部 store，通过选择器订阅，避免计时 tick 引发
  整树重渲染；
- 动画 CSS 优先；只有原生窗口 morph 允许用 JS 插值；
- 所有面向用户的字符串都走 `src/i18n/` 的类型化字典，不硬编码文案；
- 颜色、圆角、缓动不得硬编码，使用 `src/styles/tokens.css` 的变量；
- 可执行 JS 插件只能通过 `src/plugins/host/` 的宿主运行：Worker 包装脚本由
  `workerScript.ts` 生成，消息协议与白名单定义在 `protocol.ts`；不要在组件里直接
  `new Worker` 或把插件源码拼进 React 树。

### 3.2 后端

- 计时与排程逻辑保持纯函数 / 纯状态机，可单测，不依赖 Tauri；
- 所有命令返回 `Result`，不 panic；所有设置字段在 Rust 侧重新校验；
- 持久化必须原子写入，损坏文件隔离而不是崩溃；
- 不引入网络请求、遥测、后台常驻服务；不新增不必要的能力（capability）；
- `unsafe` 代码在 workspace 中默认禁止；
- 可执行插件运行时（`plugin_runtime.rs` / `plugin_storage.rs`）的安全约束不可
  放宽：只有「已启用 + 已信任 + 有 `code` 块」的插件才会被选中；脚本进程必须保持
  15 秒超时、stdout/stderr 丢弃、环境变量契约不变；插件存储必须保持按 id 隔离、
  原子写入与 64 KiB/值、256 KiB/文档上限。修改这些限制需要同步更新
  `docs/PLUGINS.md`、`SECURITY.md` 与对应测试，并在 PR 中说明理由。

### 3.3 IPC 契约

`src/types/contract.ts` 与 Rust 侧的 serde 结构必须一一对应（camelCase）。修改
字段时同时改两边，并在 `docs/ARCHITECTURE.md` 的 IPC 表中更新说明。

### 3.4 插件

- 插件分两类：**纯声明式插件**（只有 `plugin.json`，应用不执行任何代码）与**可执行
  插件**（额外声明 `code` 块）。清单格式、设置 schema、`code` 校验、事件、心跳与
  数据存储规则见 [`docs/PLUGINS.md`](docs/PLUGINS.md)；
- **信任是硬约束**：第三方可执行插件只有用户通过安全警告显式信任后才会运行；Rust
  运行时会再次校验「已启用 + 已信任 + 有代码」，不能只依赖前端状态。任何让可执行
  代码绕过信任提示的改动都不会被合并；
- Rust 侧（`src-tauri/src/plugins.rs`、`plugin_runtime.rs`、`plugin_storage.rs`）
  负责发现、校验、派发、进程派生与数据隔离；前端（`src/plugins/`）负责目录合并、
  启用状态、设置值合并、信任状态与效果应用；新增的可执行能力必须走
  `src/plugins/host/` 的宿主与白名单协议，不要在组件里另起运行时；
- 修改清单格式、设置 schema 或校验规则时，必须同步更新 `docs/PLUGINS.md`、
  `examples/plugins/` 中的示例以及 `src/plugins/*.test.ts` /
  `src-tauri/src/plugins.rs` 的测试；修改 `code`、事件或心跳时必须同时更新
  `plugin_runtime.rs` 的测试与 `src/plugins/host/*.test.ts`；
- 启用状态由 `settings.plugins`（id → bool）保存，设置值由
  `settings.pluginSettings`（id → key → 标量）保存，信任状态由
  `settings.trustedPlugins`（id → bool）保存；同类插件互斥的逻辑在
  `src/plugins/toggle.ts`，设置合并/回退/裁剪在 `src/plugins/config.ts`，信任判定在
  `src/plugins/trust.ts`，不要在前端组件里单独实现；
- 新增设置项时只使用 `select` / `dropdown` / `number` / `toggle` / `text` /
  `color` / `image` 七种声明式类型，并复用 `src/components/ui/` 的共享控件
  （`Dropdown` / `TextField` / `ImagePicker` / `Switch` / `Modal`），不要引入可执行
  的自定义控件、任意 CSS 或表达式；
- 插件私有数据只允许通过 Rust 的存储命令（JS 插件经宿主 RPC）或脚本的
  `ORBIT_PLUGIN_DATA` 目录访问，必须保持按插件 id 隔离；新增存储能力时要沿用
  key/value 校验与容量上限，并补充 `plugin_storage.rs` 的测试；
- 安全预期：JS 沙箱只暴露 `orbit` API（无 DOM / Tauri IPC），脚本以当前用户权限
  运行；文档与 PR 中不得把沙箱描述成安全边界，不得掩盖可执行插件的风险。

## 4. 提交与分支

- 从 `main` 切出分支，命名如 `fix/mini-restore-bounds`、`feat/dial-plugin`；
- 提交信息使用 Conventional Commits 风格：
  `feat: ...`、`fix: ...`、`docs: ...`、`refactor: ...`、`test: ...`、`chore: ...`
  （scope 可选，如 `feat(settings): ...`）；
- 一个 PR 只做一件事；不要把格式化、无关重构和新功能混在一起；
- 不要提交 `dist/`、`node_modules/`、`src-tauri/target/`、`src-tauri/gen/` 或
  日志文件；截图中间产物 `docs/assets/raw-*.png` 也不要提交；
- 需要更新 `pnpm-lock.yaml` / `Cargo.lock` 时一并提交。

## 5. 提交前检查

**定义完成（definition of done）**：在仓库根目录运行 `pnpm gate` 并全部通过。它会
按顺序执行 Prettier 检查、TypeScript 类型检查、ESLint、Vitest、Vite 生产构建，以及
`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`。
CI 运行同一组检查，所以本地门禁通过即意味着 PR 会通过 CI 的检查 job。

```powershell
pnpm gate               # 完整门禁
pnpm gate -SkipRust     # 只跑前端（快速迭代 UI/样式）
pnpm gate -SkipFrontend # 只跑 Rust
```

- 各步骤的单独命令见 [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) 第 4 节；需要
  排查某一步失败时再逐项运行；
- 只格式化自己改动的文件：`pnpm exec prettier --write <files>`；
- 测试不要为了让结果变绿而删除断言或 `skip`；如果确实需要调整，请在 PR 中说明；
- 可执行插件相关改动至少覆盖：前端 `src/plugins/trust.test.ts`、
  `src/plugins/host/workerScript.test.ts`、`qualify.test.ts`、`heartbeat.test.ts`、
  `src/components/plugins/PluginsView.trust.test.tsx`，以及 Rust
  `src-tauri/src/plugin_runtime.rs` / `plugin_storage.rs` 的测试；
- 界面改动请附截图（浅色 + 深色各一张更佳）；可见的插件代码/信任/设置控件改动应
  附上插件页、设置对话框或信任警告的截图。

## 6. 常见改动的清单

### 新增一个设置项

1. `src/types/contract.ts`：加入字段并注明含义与范围；
2. `src-tauri/src/settings.rs`：加入字段、`Default` 默认值、`sanitized()` 裁剪、
   `serde` 命名与默认值测试；
3. `src-tauri/src/lib.rs` / `state.rs`：如果设置会影响运行时（引擎、托盘、窗口），
   接上对应逻辑；
4. `src/components/settings/`：在合适的分组里加入控件（`Dropdown` / `TextField` /
   `ImagePicker` / `Switch` / `SettingsRow`）；应用设置页与插件设置对话框共用
   `src/components/ui/` 的控件，不要复制样式或另造控件；
5. `src/i18n/zh.ts` + `en.ts`：加入文案（zh 是键的唯一来源）；
6. `docs/USER-GUIDE.md` 的设置表与 `docs/ARCHITECTURE.md`（如有行为变化）；
7. `CHANGELOG.md` 的 `Unreleased` 部分。

### 新增一个 IPC 命令

1. `src-tauri/src/commands.rs` 实现命令并在 `src-tauri/src/lib.rs` 的
   `invoke_handler` 中注册；
2. `src/types/contract.ts` 的 `COMMANDS` / 类型中加入契约；
3. `src/api/ipc.ts` 增加类型化封装；
4. 在 `docs/ARCHITECTURE.md` 的命令表中补充；
5. 前端不要直接 `invoke`，只通过 `api/ipc.ts`。

### 新增一个内置插件

1. 在 `src/lib/constants.ts` 定义插件 id；
2. 在 `src/plugins/builtin.ts` 定义回退配置（`ambient` / `dial`）与可选的设置
   schema（`PluginSetting[]`，类型见 [`docs/PLUGINS.md`](docs/PLUGINS.md) 3.4）；
3. 在 `src/plugins/catalog.ts` 构造 `PluginDefinition`（内置项排在最前，`select`
   选项文字走 i18n）；
4. 在 `src/plugins/resolve.ts` / `usePluginRuntime.ts` 中确认效果能被应用（设置
   key 必须在 [`docs/PLUGINS.md`](docs/PLUGINS.md) 第 9 节的运行时契约内才会生效）；
5. 在 `src/i18n/zh.ts` + `en.ts` 添加名称、描述与选项文案；
6. 补充 `src/plugins/resolve.test.ts` / `toggle.test.ts` / `config.test.ts` 的测试；
7. 如新增了 CSS 变量，更新 `docs/DESIGN.md` 的调色板变量表。

### 修改插件清单格式

1. `src-tauri/src/plugins.rs`：更新 `RawManifest` / 设置 schema / `code` 校验、边界
   常量与测试；
2. `src/types/contract.ts`：同步 `PluginEntry` / `PluginAmbient` / `PluginDial` /
   `PluginSetting` / `PluginCode` / `PluginHook` / `PluginHeartbeat`；
3. `src/plugins/types.ts` / `catalog.ts` / `builtin.ts` / `config.ts` / `resolve.ts`：
   同步前端模型、设置合并与效果；涉及代码/信任时同步 `trust.ts`；
4. `docs/PLUGINS.md`：更新字段表、设置 schema、`code` 与钩子、心跳、存储、校验
   规则与安全模型；
5. `examples/plugins/`：确认三个示例仍能通过新的校验；
6. `CHANGELOG.md` 的 `Unreleased` 部分。

### 新增 / 修改可执行插件能力

1. `src-tauri/src/plugins.rs`：`code` 声明校验（runtime、entry、interpreter、args、
   hooks、heartbeat）与对应测试；
2. `src-tauri/src/plugin_runtime.rs`：事件派发、进程派生（环境变量、15 秒超时、
   stdout/stderr 丢弃）、心跳调度与 `transition_events` 测试；
3. `src-tauri/src/plugin_storage.rs`：存储隔离与容量上限，补充 / 更新测试；
4. `src/plugins/host/`：JS 宿主的 `protocol.ts`（RPC 白名单）、`workerScript.ts`、
   `qualify.ts`、`heartbeat.ts` 与 `usePluginHost.ts`，并更新
   `src/components/plugins/PluginHost.test.tsx`；
5. `src/plugins/trust.ts` 与 `src/components/plugins/TrustPluginDialog.tsx`：信任判定
   或警告文案变化时更新 `trust.test.ts` / `PluginsView.trust.test.tsx`；
6. `SECURITY.md` 的插件章节、`docs/PLUGINS.md`、`docs/FAQ.md` 与本文件的安全预期；
7. 手动验证：安装示例、启用时确认信任警告、运行事件与心跳、检查
   `settings.json` 的 `trustedPlugins` 与 `plugin-data/<id>/storage.json`
   （步骤见 [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) 第 7 节）。

### 新增文案 / 修改翻译

- 以 `src/i18n/zh.ts` 为键的来源，`en.ts` 必须覆盖所有键（TypeScript 会检查）；
- 占位符使用 `{name}` 形式，两个语言保持一致；
- 文案要简洁、技术化，避免营销式表达。

### 修改界面视觉

- 只改 `src/styles/tokens.css` 中的变量或新增变量，不要在组件里写死颜色；
- 动画遵循 `docs/DESIGN.md` 的时长与缓动；
- 同时检查三套主题与 340×440 最小尺寸下的可用性。

## 7. Pull Request 流程

1. 推送分支并填写 PR 模板（变更类型、`pnpm gate` 结果、检查清单）；
2. 关联相关 issue（`Closes #123`）；
3. 维护者会审查代码、运行 CI，并可能请求修改；
4. 合并前请确保 CI 全绿、目标分支为最新。

如果 PR 在 30 天内没有回应，可以礼貌地 ping 一次；项目由志愿者维护，无法保证
即时响应，但每个 PR 都会被认真查看。

## 8. 文档与图片

- README.md 为英文主入口，README.zh-CN.md 为简体中文版本；其余文档以中文为主；
- 文档中的命令必须实际可运行，版本号必须与 `package.json` / `Cargo.toml` 一致；
- 插件格式、校验规则、`code` 运行时、事件/心跳、数据存储与安全模型必须与
  `src-tauri/src/plugins.rs` / `plugin_runtime.rs` / `plugin_storage.rs` 一致，
  参见 [`docs/PLUGINS.md`](docs/PLUGINS.md)；可执行插件的风险说明必须与
  [`SECURITY.md`](SECURITY.md) 保持一致；
- 版本与测试基数的说法：当前为 **111** 个前端测试（17 个测试文件）与 **139** 个
  Rust 单测；新增测试后以 `pnpm gate` 输出为准，可更新 README / DEVELOPMENT 中的
  数字；
- 图片放在 `docs/assets/`，文件名与 [`docs/assets/README.md`](docs/assets/README.md)
  的约定一致，引用时使用相对路径；截图可用开发指南第 8 节的脚本生成；
- 修改文档后运行 `pnpm exec prettier --check "**/*.md"` 可只校验 Markdown；
  完整的 `pnpm gate` 会连带检查代码，纯文档 PR 可只跑 Markdown 校验。

## 9. 许可证

提交到本仓库的代码与文档默认以 [GNU 通用公共许可证第 3 版](LICENSE)
（GPL-3.0-only）发布。请勿提交来自其他项目的、许可证不兼容的代码；引用第三方代码时
需在 PR 中说明来源与许可证。

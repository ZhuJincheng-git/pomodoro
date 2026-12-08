# 安全策略

Orbit 是一个完全离线运行的桌面应用：不联网、不上传数据、没有遥测，也没有内置的
联网更新通道。安全问题的攻击面主要是本地安装包、Tauri 配置、Rust 命令层、前端
IPC 边界、持久化 JSON、声明式插件清单，以及 1.0 新增的**可执行插件**（沙箱 JavaScript
与 Rust 派生的本地脚本），因此我们仍然认真对待每一个漏洞报告。

## 支持的版本

| 版本                 | 支持状态            |
| -------------------- | ------------------- |
| 1.x（1.0.0 起）      | ✅ 接收安全修复     |
| 1.0.0 之前的开发版本 | ❌ 不再支持，请升级 |

发布产物目前**没有代码签名**（Windows 未签名、macOS 未公证），请只从本仓库的
GitHub Releases 下载，并核对文件哈希。

## 报告漏洞

请**不要**通过公开 issue 披露漏洞细节。

1. 首选通过 GitHub 仓库的 **Security → Report a vulnerability** 私密提交
   （GitHub Security Advisories）。
2. 如果仓库尚未启用私密报告，请先开一个不含细节的 issue，说明"有安全问题需要
   私下沟通"，维护者会与你建立私密联系渠道。
3. 请尽量包含以下信息：
   - Orbit 版本（`Orbit.log` 中的启动日志，形如 `Orbit 1.0.0 started`，或安装包
     文件名）；
   - 操作系统版本（Windows 10/11 内部版本号，或 macOS 版本与芯片架构）；
   - 复现步骤、影响描述，以及可选的 PoC / 截图 / 日志片段；
   - 你希望公开披露的时间安排。

请不要在报告中附带无关的个人数据。日志位于
`%LOCALAPPDATA%\com.orbit.pomodoro\logs\Orbit.log`（macOS 为
`~/Library/Logs/com.orbit.pomodoro/Orbit.log`），提交前请检查并删除个人信息。

## 响应流程

| 阶段               | 目标                                         |
| ------------------ | -------------------------------------------- |
| 确认收到           | 3 个工作日内                                 |
| 初步评估与影响分级 | 7 个工作日内                                 |
| 修复与补丁版本     | 视严重程度尽快发布，修复完成前会与你同步进度 |
| 公开披露           | 补丁发布后，经报告者同意再公开细节与致谢     |

这是个人维护的开源项目，以上时间为尽力而为的目标，不是法律意义上的 SLA。

## 在范围内

- Orbit 的 Rust 核心（`src-tauri/src/`）与前端代码（`src/`）；
- Tauri 配置、能力文件（`src-tauri/capabilities/`）与 CSP 绕过；
- IPC 契约（`src/types/contract.ts` 与 Rust 命令）中的越权、注入或崩溃问题；
- 插件清单解析（`src-tauri/src/plugins.rs`）：路径穿越、符号链接、超大/恶意 JSON、
  非法颜色/文本造成崩溃或 UI 注入；
- 可执行插件机制（`src-tauri/src/plugin_runtime.rs`、`plugin_storage.rs`、
  `src/plugins/host/`）：绕过信任判定、JS Worker 沙箱逃逸（获得 DOM / Tauri IPC /
  其它插件数据）、脚本进程能力超出文档约定、插件数据越权读取或写入、心跳/事件
  派发的注入或崩溃；
- 安装包（NSIS）与发布工作流中的供应链问题；
- 持久化文件（`settings.json`、`sessions.json`、`plugin.json`、
  `plugin-data/<id>/storage.json`）被恶意构造后导致的代码执行、越权或数据损坏。

## 不在范围内

- 第三方依赖本身的上游漏洞 —— 请直接报告给上游项目，我们会跟进升级；
- 操作系统、WebView2 运行时、NSIS 本身的问题；
- 需要物理接触设备或已获得系统管理员权限的攻击场景；
- 已停止支持的版本；
- **第三方插件自身代码的行为**：可执行插件按设计会运行插件作者提供的代码（在用户
  显式信任之后），它做的事情由插件作者负责，不属于 Orbit 自身的漏洞；但 Orbit 的
  信任流程、沙箱边界与数据隔离被绕过属于范围内；
- 第三方插件的**内容/设计**问题（例如配色难看、噪音不好听）；
- 社会工程、钓鱼，以及与本项目无关的域名/账号仿冒（可另行告知维护者）。

## 第三方插件与可执行代码

1.0 起插件可以声明可选的 `code` 块。这**按设计**允许执行第三方代码：

- **JavaScript 插件**运行在 `src/plugins/host/` 生成的沙箱 Web Worker 中。Worker
  没有 DOM、没有 Tauri IPC、没有应用 store，只能看到标准的 Worker 全局对象和注入
  的 `orbit` API（`on` / `off` / `toast` / `storage` / `getSettings` / `log`）；
  宿主对 RPC 方法白名单二次校验，插件 id 由宿主绑定，CSP 只允许
  `worker-src 'self' blob:`，没有远程网络目标。**沙箱会降低风险，但它不是安全
  边界**：插件仍是在你的 WebView 中运行的第三方代码。
- **`executable` 脚本插件**由 Rust 在事件到达时派生一个短生命周期进程，以**你的
  用户权限**运行：工作目录限定在插件文件夹，stdout / stderr 被丢弃，Windows 上不
  创建控制台窗口，最长运行 15 秒后被强制结束；事件载荷通过环境变量（`ORBIT_EVENT`
  / `ORBIT_PAYLOAD` 等）与标准输入传入。它可以读写你能读写的文件、执行你能执行的
  程序，**不受** JS 沙箱限制。
- **信任提示**：第三方可执行插件首次启用时会弹出安全警告，只有用户点击「仍要启用」
  后才会写入 `trustedPlugins[id] = true` 并启用；Rust 运行时再次校验「已启用 + 已
  信任 + 有代码」，手工编辑 `settings.json` 也无法绕过。信任按插件 id 保存，且不随
  插件内容/版本变化——更新插件后不会重新询问。
- **数据隔离**：每个插件的键值存储位于 `<app_config_dir>/plugin-data/<id>/storage.json`，
  按 id 隔离，单值 ≤ 64 KiB、单文档 ≤ 256 KiB，原子写入；一个插件不能读取或覆盖
  另一个插件的键值数据。

**建议用户采取的措施**：

1. 只安装和启用你理解来源的插件；可执行插件行会显示 `CODE` 徽标，启用前先阅读其
   代码（`code.entry` 指向的文件）与清单；
2. 不要信任来源不明的插件文件夹；插件目录位于用户配置目录，能写入它的人本来也能
   修改 `settings.json` 与你的其它文件；
3. 更新插件后重新检查代码——信任状态不会因为内容更新而失效；
4. 不再使用某个可执行插件时，先停用，再删除插件文件夹；如需清除其私有数据，退出
   应用后删除 `plugin-data/<id>/`；
5. 发现沙箱逃逸、信任绕过、路径穿越或数据越权时，按下面的流程私密报告。

### 相机 / 麦克风等设备访问

插件可以使用操作系统提供的设备能力（例如 `examples/plugins/camera-snapshot` 通过
Python/OpenCV 调用摄像头）。Orbit 本身不会替插件申请或授予设备权限；Windows 的
相机开关、相机使用指示与桌面应用隐私设置仍然生效。启用这类插件前请确认：

- 你理解它会定期采集图像/音频，以及保存位置（插件的隔离数据目录）；
- 采集频率是否可接受（相机插件默认约每 60 秒一次）；
- 敏感环境（会议、他人隐私）下先停用插件。

## 安全设计说明

- **离线**：前端 CSP 为 `default-src 'self'`，`connect-src` 仅允许 Tauri IPC；
  `worker-src` / `child-src` 仅允许 `'self'` 与 `blob:`（供 JS 插件沙箱）；项目
  中没有网络请求代码，也没有远程代码加载。
- **最小权限**：`src-tauri/capabilities/default.json` 只开放窗口、事件、通知、
  开机自启、对话框与日志 API。
- **后端优先**：`update_settings` 等命令在 Rust 侧重新校验并裁剪所有字段，前端
  永远不被信任；`unsafe_code` 在 workspace 中为 `deny`。
- **声明式插件**：Rust 只读取 `<app_config_dir>/plugins/<folder>/plugin.json` 与
  清单声明的代码入口 / `image` 图片；纯声明式插件不执行任何代码，不加载脚本 /
  动态库 / 可执行文件；扫描只覆盖一层子目录，跳过符号链接，限制清单 64 KiB、列表
  64 个，并严格校验 `id`、文本长度、枚举、十六进制颜色与设置 schema。声明式效果被
  限制为“选择一种噪声 + 音量”或“设置五个拨盘颜色”，不能引用文件路径、命令、URL
  或任意 CSS/脚本。
- **可执行插件（纵深防御）**：第三方可执行插件必须由用户在安全警告中显式信任；
  Rust 在派发前再次校验启用与信任状态。JS 入口按 `.js`、≤ 256 KiB、UTF-8 校验，
  在独立 Blob Worker 中运行且只能通过白名单 RPC 与宿主通信；脚本入口必须是插件
  文件夹内的普通文件，`interpreter` 只接受 `[A-Za-z0-9._-]` 命令名（经系统 PATH
  查找），运行 15 秒后强制结束，输出被丢弃。插件存储按 id 隔离并限制单值与单文档
  大小，原子写入。
- **无远程代码**：不使用远程 URL 加载前端资源，也没有自动更新器。

## English summary

Orbit is an offline Tauri desktop app with no network access, telemetry or remote
update channel. Report vulnerabilities privately through the repository's GitHub
Security Advisories ("Security → Report a vulnerability"). If advisories are not
enabled yet, open a minimal issue asking for a private channel without disclosing
details. Include the affected version (see `Orbit.log`), OS, reproduction steps and
impact. Plugins are declarative JSON by default; since 1.0 a manifest may also
declare an optional `code` block. Third-party executable plugins only run after an
explicit trust prompt (JavaScript in a sandboxed Web Worker with no DOM or Tauri
access, `executable` entries spawned as short-lived processes with the user's
privileges and a 15 s timeout), and Rust re-checks enabled + trusted + has-code
before dispatching. The JS sandbox reduces risk but is not a security boundary;
plugin code behaves as authored and is not itself an Orbit vulnerability. Sandbox
escapes, trust bypasses, path traversal and storage isolation bugs are in scope.
We aim to acknowledge reports within three business days and coordinate disclosure
after a fix ships. Never disclose security details in a public issue.

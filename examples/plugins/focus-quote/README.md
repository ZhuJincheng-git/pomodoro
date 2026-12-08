# Focus quote（可执行示例插件）

一个**可执行 JavaScript 插件**示例。它同时保留了 `ambient` 类型（音量 0，用来占位
现有类型模型），并在 `code` 块里运行一段 JavaScript：

- 订阅 `app.started` 与 `focus.completed`；
- 每个专注段完成后，用 `orbit.toast(...)` 显示一条可定制的鼓励语，并附带完成次数；
- 用 `orbit.storage` 在自己的私有数据目录里累计完成次数；
- 声明 `text` / `dropdown` / `image` 三种设置项，演示七种设置类型中的新增三种。

因为它带有代码，**第三方插件首次启用时必须通过信任警告**；插件行会显示 `CODE` 徽标。

## 文件

```text
focus-quote/
├── plugin.json
├── main.js
└── assets/
    ├── moon.svg
    └── sun.svg
```

## `plugin.json`

```json
{
  "id": "example.focus-quote",
  "name": "Focus quote",
  "description": "Shows a short encouragement after each focus block and keeps a local counter.",
  "version": "1.0.0",
  "author": "Orbit Contributors",
  "kind": "ambient",
  "ambient": {
    "noise": "white",
    "volume": 0.0
  },
  "settings": [
    {
      "key": "quote",
      "type": "text",
      "icon": "keyboard",
      "maxLength": 80,
      "default": "Focus is a habit."
    },
    {
      "key": "tone",
      "type": "dropdown",
      "icon": "bell",
      "default": "success",
      "options": [
        { "value": "info", "label": "Info", "icon": "info" },
        { "value": "success", "label": "Encourage", "icon": "check" },
        { "value": "error", "label": "Remind", "icon": "bell" }
      ]
    },
    {
      "key": "avatar",
      "type": "image",
      "icon": "grid",
      "default": "sun",
      "options": [
        { "value": "sun", "label": "Sun", "image": "assets/sun.svg" },
        { "value": "moon", "label": "Moon", "image": "assets/moon.svg" }
      ]
    }
  ],
  "code": {
    "runtime": "javascript",
    "entry": "main.js",
    "interpreter": null,
    "args": [],
    "hooks": ["app.started", "focus.completed"],
    "heartbeat": null
  }
}
```

- `settings` 里的 `image` 选项写的是插件文件夹内的相对路径；Rust 在加载清单时读取
  这些文件（拒绝符号链接、≤ 64 KiB、仅 png / jpg / jpeg / webp / svg），并内嵌为
  `data:` URL 传给前端，前端永远拿不到路径。
- `code.entry` 是插件文件夹内相对路径，必须是 ≤ 256 KiB 的 UTF-8 `.js` 文件。
- `hooks` 是事件订阅白名单；没有列出的钩子不会派发。
- `heartbeat` 为 `null` 表示不需要定时唤醒；如需心跳，要同时把 `"heartbeat"` 加进
  `hooks`。

## `main.js`

```js
/**
 * Focus quote — example JavaScript plugin.
 *
 * Runs inside a sandboxed Web Worker with only the `orbit` API available:
 * events, toasts and isolated key/value storage. No DOM, no network, no direct
 * access to the Tauri IPC layer.
 */

let completed = 0;

function settings() {
  return orbit.getSettings() || {};
}

async function loadCounter() {
  const stored = await orbit.storage.get('completed');
  completed = Number.parseInt(stored || '0', 10) || 0;
}

orbit.on('app.started', () => {
  loadCounter();
});

orbit.on('focus.completed', async () => {
  completed += 1;
  await orbit.storage.set('completed', String(completed));
  const values = settings();
  const quote =
    typeof values.quote === 'string' && values.quote.trim()
      ? values.quote
      : 'Focus is a habit.';
  const tone = values.tone === 'info' || values.tone === 'error' ? values.tone : 'success';
  await orbit.toast(`${quote} · ${completed}`, tone);
});

loadCounter();
```

## 工作原理

- **沙箱**：这段代码由 Orbit 生成的一段包装脚本包住，运行在独立的 Blob Web Worker
  中（应用 CSP 只允许 `worker-src 'self' blob:`）。Worker 里没有 DOM、没有 Tauri
  IPC、没有应用的 store，只能看到标准的 Worker 全局对象和注入的 `orbit` API。
- **事件**：Rust 把计时状态转换映射成钩子，通过 `orbit://plugin-event` 推给前端
  宿主，宿主只转发给对应插件的 Worker。`orbit.on(event, handler)` 的 `payload` 是
  已解析的对象。
- **设置**：`orbit.getSettings()` 返回合并后的设置快照（清单默认值 + 用户保存值，
  前端已按 schema 回退与裁剪）。设置值在 `settings.json` 的
  `pluginSettings["example.focus-quote"]` 里，格式为
  `{ "quote": "...", "tone": "success", "avatar": "sun" }`。
- **Toast**：`orbit.toast(message, tone, image?)`，`tone` 取 `info` / `success` /
  `error`；第三个参数可选，必须是 `data:image/...` 开头的缩略图（本示例没有使用）。
- **私有存储**：`orbit.storage.get / set / delete / list / clear` 读写
  `<配置目录>/plugin-data/example.focus-quote/storage.json`。JS 侧写入前会
  `JSON.stringify`，读取时再解码，所以可以保存任意可 JSON 序列化的值；单个值
  ≤ 64 KiB、整个文档 ≤ 256 KiB。
- **补发的 `app.started`**：应用启动时 Rust 已经派发过 `app.started`，所以 JS 宿主
  在创建 Worker 后会补发一次（载荷只保证 `startedAt`）；脚本插件不会收到补发。

## 安装

1. Orbit → 插件 → 开发者 → **打开插件目录**；
2. 把整个 `focus-quote` 文件夹复制进去；
3. **重启 Orbit**；
4. 在「已安装」分组启用 **Focus quote**：由于它带代码，会先弹出安全警告
   「启用可执行插件？」，确认插件名与作者后点「仍要启用」；点「取消」则保持关闭；
5. 默认受信任后，之后停用 / 重新启用不会再询问（信任按 id 保存在
   `settings.json` 的 `trustedPlugins` 中，更新插件内容也不会重新询问）；
6. 点击行上的齿轮按钮，可以编辑鼓励语（`text`）、选择语气（`dropdown`）与头像
   （`image`）。

Windows PowerShell：

```powershell
$target = Join-Path $env:APPDATA 'com.orbit.pomodoro\plugins'
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -Recurse examples\plugins\focus-quote $target
```

macOS：

```bash
mkdir -p "$HOME/Library/Application Support/com.orbit.pomodoro/plugins"
cp -R examples/plugins/focus-quote "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
```

## 验证与数据

- 完成一个专注段后应出现一条带鼓励语与计数的 Toast；
- 退出应用后查看 `<配置目录>/plugin-data/example.focus-quote/storage.json`，
  内容是 `{"completed":"<次数>"}`，重启后计数继续累计；
- 停用 / 删除插件不会删除这个文件；需要清理时退出应用后手动删除
  `plugin-data\example.focus-quote\`；
- 插件运行出错时每个会话最多弹一条「插件运行出错」提示并写入 `Orbit.log`，
  Worker 会停止；修复代码后重启应用（或让清单重新扫描）会再试一次。

## 可以怎么改

| 字段 / 行为       | 说明                                                                                                                       |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `code.hooks`      | 换成/追加 [`docs/PLUGINS.md`](../../../docs/PLUGINS.md) 第 5 节列出的任意钩子，例如 `session.completed`、`break.completed` |
| `code.heartbeat`  | 想定时唤醒时加 `{ "mode": "periodic", "intervalSec": 600 }`，并把 `"heartbeat"` 加进 `hooks`                               |
| `settings`        | 七种类型都可以用；`key` 与运行时逻辑对应即可，见 `docs/PLUGINS.md` 3.4                                                     |
| `tone` / `avatar` | 示例里 `avatar` 只出现在设置对话框，没有参与 Toast；可以自己扩展 `orbit.toast` 的图片参数                                  |

> 本示例的 `kind` 仍是 `ambient`：1.0 只有 `ambient` / `dial` 两种类型，所以纯通知类
> 插件用 `ambient` + 音量 0 占位——启用它会按同类互斥关掉其它环境音插件，但不会出声。
> 这是类型模型的限制，不是 bug。

完整规则（清单字段、设置 schema、事件、心跳、存储与安全模型）见
[`docs/PLUGINS.md`](../../../docs/PLUGINS.md)；更多示例见
[`examples/plugins/`](../README.md)。

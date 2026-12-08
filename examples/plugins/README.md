# 示例插件

本目录存放可直接复制到 Orbit 插件目录的示例。它们同时用来验证 `plugin.json`
的格式与校验规则，格式定义见 [`docs/PLUGINS.md`](../../docs/PLUGINS.md)。

| 示例                                  | 类型                | 可执行           | 设置项                                          | 需要信任 |
| ------------------------------------- | ------------------- | ---------------- | ----------------------------------------------- | -------- |
| [`rain-noise`](rain-noise/)           | `ambient`，纯声明式 | 否               | `select` 音色 + `number` 音量                   | 否       |
| [`neon-dial`](neon-dial/)             | `dial`，纯声明式    | 否               | 五个 `color` 拨盘颜色                           | 否       |
| [`focus-quote`](focus-quote/)         | `utility` + `code`  | 是（JavaScript） | `text` 鼓励语 + `dropdown` 语气 + `image` 头像  | 是       |
| [`camera-snapshot`](camera-snapshot/) | `utility` + `code`  | 是（Python）     | `number` 拍照间隔（10–3600 秒，默认 60）        | 是       |
| [`celebration`](celebration/)         | `utility` + `code`  | 是（JavaScript） | `dropdown` 庆祝动画（随机 + 14 种，选择时预览） | 是       |

- `rain-noise` / `neon-dial` 只包含声明式数据，应用不会执行任何代码，也不需要信任；
- `focus-quote` 在 `code` 块里声明了 JavaScript 入口，运行在沙箱 Web Worker 中，
  首次启用会弹出信任警告，插件行显示 `CODE` 徽标；它演示事件钩子、Toast 与按插件
  隔离的私有存储。

## 安装

1. Orbit → 插件 → 开发者 → **打开插件目录**；
2. 把示例文件夹整个复制进去（每个插件一个一级子文件夹，内含 `plugin.json`）；
3. **重启 Orbit**；
4. 在「插件」页启用；声明了设置项的插件行会出现齿轮按钮。

Windows PowerShell：

```powershell
$target = Join-Path $env:APPDATA 'com.orbit.pomodoro\plugins'
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -Recurse examples\plugins\rain-noise $target
Copy-Item -Recurse examples\plugins\neon-dial $target
Copy-Item -Recurse examples\plugins\focus-quote $target
Copy-Item -Recurse examples\plugins\camera-snapshot $target
Copy-Item -Recurse examples\plugins\celebration $target
```

macOS：

```bash
mkdir -p "$HOME/Library/Application Support/com.orbit.pomodoro/plugins"
cp -R examples/plugins/rain-noise "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
cp -R examples/plugins/neon-dial "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
cp -R examples/plugins/focus-quote "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
cp -R examples/plugins/camera-snapshot "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
cp -R examples/plugins/celebration "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
```

## 注意

- 这些示例用于说明格式，不是稳定的插件发布：`id` 一经使用请保持不变；
- 插件清单只在启动时扫描（设置更新或插件列表刷新时也会重新加载），修改后请重启
  应用；
- 可执行插件会运行代码：只安装你理解来源的插件。完整安全说明见
  [`SECURITY.md`](../../SECURITY.md) 与 [`docs/PLUGINS.md`](../../docs/PLUGINS.md)
  第 10 节。

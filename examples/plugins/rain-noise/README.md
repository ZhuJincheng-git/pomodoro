# Rain noise（示例插件）

一个 `ambient` 类型插件：启用后持续播放粉红噪音，音量 0.4；它还声明了两项设置，
所以插件行上会出现齿轮按钮，可以在设置对话框里切换音色、调节音量。

## 文件

```text
rain-noise/
└── plugin.json
```

`plugin.json`：

```json
{
  "id": "example.rain-noise",
  "name": "Rain noise",
  "description": "Soft pink noise for a rainy focus session.",
  "version": "1.0.0",
  "author": "Orbit Contributors",
  "kind": "ambient",
  "ambient": {
    "noise": "pink",
    "volume": 0.4
  },
  "settings": [
    {
      "key": "noise",
      "type": "select",
      "icon": "waves",
      "default": "pink",
      "options": [
        { "value": "white", "label": "White noise", "icon": "waves" },
        { "value": "pink", "label": "Pink noise", "icon": "waves" },
        { "value": "brown", "label": "Brown noise", "icon": "waves" }
      ]
    },
    {
      "key": "volume",
      "type": "number",
      "icon": "volume",
      "min": 0,
      "max": 100,
      "step": 5,
      "default": 40
    }
  ]
}
```

## 安装

1. Orbit → 插件 → 开发者 → **打开插件目录**；
2. 把整个 `rain-noise` 文件夹复制进去；
3. 重启 Orbit；
4. 在「已安装」分组中启用 **Rain noise**（会同时关闭其它环境音插件）；
5. 点击行上的齿轮按钮，即可切换白 / 粉红 / 棕噪音、调节 0–100 音量。

Windows PowerShell：

```powershell
$target = Join-Path $env:APPDATA 'com.orbit.pomodoro\plugins'
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -Recurse examples\plugins\rain-noise $target
```

## 可修改的字段

| 字段             | 允许值                                        |
| ---------------- | --------------------------------------------- |
| `ambient.noise`  | `"white"` / `"pink"` / `"brown"`              |
| `ambient.volume` | `0.0`–`1.0`（缺省 `0.4`）                     |
| `settings`       | 最多 24 个声明式设置项，七种类型见 PLUGINS.md |

`settings` 里的 `noise` / `volume` 设置项会覆盖 `ambient` 里的默认值：音色取
`white` / `pink` / `brown`，音量按 0–100 解释（`volume / 100` 作为实际音量）。
也可以改 `name`、`description`、`version`、`author`，但 `id` 一经使用请保持不变。
完整规则见 [`docs/PLUGINS.md`](../../../docs/PLUGINS.md)。

> 本示例是**纯声明式插件**，不包含也不执行任何代码，因此不需要信任、也没有 `CODE`
> 徽标。想了解可执行插件的信任流程、事件与私有存储，见
> [`../focus-quote`](../focus-quote/README.md)。

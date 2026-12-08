# Neon dial（示例插件）

一个 `dial` 类型插件：为计时器拨盘提供高对比度的霓虹配色。只改变拨盘本身（进度弧、
休息弧、轨道、计时数字与拨盘背景），不改变窗口和主题的其它颜色。它把五个颜色都声明
为 `color` 设置项，因此插件行上会出现齿轮按钮，可以在设置对话框里直接改色。

## 文件

```text
neon-dial/
└── plugin.json
```

`plugin.json`：

```json
{
  "id": "example.neon-dial",
  "name": "Neon dial",
  "description": "A high-contrast neon palette for the timer dial.",
  "version": "1.0.0",
  "author": "Orbit Contributors",
  "kind": "dial",
  "dial": {
    "progress": "#00f5d4",
    "break": "#ff4d6d",
    "track": "#1b263b",
    "ink": "#e0fbfc",
    "background": "#0b132b"
  },
  "settings": [
    { "key": "progress", "type": "color", "icon": "palette", "default": "#00f5d4" },
    { "key": "break", "type": "color", "icon": "palette", "default": "#ff4d6d" },
    { "key": "track", "type": "color", "icon": "palette", "default": "#1b263b" },
    { "key": "ink", "type": "color", "icon": "palette", "default": "#e0fbfc" },
    { "key": "background", "type": "color", "icon": "palette", "default": "#0b132b" }
  ]
}
```

## 颜色字段

五个字段全部必填，格式为 `#rgb`、`#rrggbb` 或 `#rrggbbaa`：

| 字段         | 作用的界面元素     |
| ------------ | ------------------ |
| `progress`   | 专注进度弧、进度点 |
| `break`      | 休息时段的进度弧   |
| `track`      | 未完成的进度轨道   |
| `ink`        | 拨盘中央的计时数字 |
| `background` | 拨盘圆环背后的底色 |

`settings` 里与清单同名的 `color` 设置项会覆盖上述默认配色；用户改色后拨盘立即
生效，值保存在 `settings.json` 的 `pluginSettings` 中。

## 安装

1. Orbit → 插件 → 开发者 → **打开插件目录**；
2. 把整个 `neon-dial` 文件夹复制进去；
3. 重启 Orbit；
4. 在「已安装」分组中启用 **Neon dial**（同类型的其它拨盘插件会被自动关闭）；
5. 点击行上的齿轮按钮，用五个圆形色板调整拨盘配色。

macOS：

```bash
mkdir -p "$HOME/Library/Application Support/com.orbit.pomodoro/plugins"
cp -R examples/plugins/neon-dial "$HOME/Library/Application Support/com.orbit.pomodoro/plugins/"
```

> 清单里的颜色值不合法会让整个插件被跳过而不是部分生效；`id` 一经使用请保持不变。
> 完整规则见 [`docs/PLUGINS.md`](../../../docs/PLUGINS.md)。本示例是**纯声明式
> 插件**，不包含也不执行任何代码，因此不需要信任、也没有 `CODE` 徽标；可执行示例见
> [`../focus-quote`](../focus-quote/README.md)。

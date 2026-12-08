# 插件开发指南

Orbit 的插件是一个文件夹，里面放一个 `plugin.json` 清单。清单本身是**声明式数据**：
Rust 在启动时读取、校验并把它显示在「插件」页，前端把清单描述的默认效果应用到界面
与声音上。清单还可以声明两类可选内容：

1. **设置项**（`settings`）：由统一的设置对话框展示，用户的选择写回 `settings.json`；
2. **可执行部分**（`code`）：让插件在 Orbit 的事件上运行 JavaScript 或操作系统进程。

没有 `code` 块的插件是**纯声明式插件**，不执行任何代码，也不需要信任；带 `code` 的
插件是**可执行插件**，第三方可执行插件必须由用户在安全警告中显式信任后才会启动。

| 能力         | 纯声明式插件           | 可执行插件                                 |
| ------------ | ---------------------- | ------------------------------------------ |
| 清单来源     | `plugin.json`          | `plugin.json` + `code` 块                  |
| 运行方式     | 前端按 `kind` 应用效果 | JS 在沙箱 Web Worker / 脚本由 Rust 派生    |
| 需要信任     | 否                     | 第三方插件需要；内置插件默认受信任         |
| 清单可声明项 | `ambient` / `dial`     | 同左，另外可声明代码、钩子与心跳           |
| 事件与数据   | 无                     | 事件钩子、`orbit` API 或环境变量、私有存储 |

1.0 支持三种插件类型（`kind`）：

| 类型 `kind` | 默认作用                                                 | 由谁实现                |
| ----------- | -------------------------------------------------------- | ----------------------- |
| `ambient`   | 选择并播放白 / 粉红 / 棕噪音，可设置音量                 | 前端 Web Audio 实时合成 |
| `dial`      | 为计时器拨盘提供一套配色（进度、休息、轨道、文字、背景） | 前端 CSS 自定义属性     |
| `utility`   | 没有声明式效果，只运行代码（如定时拍照、通知、同步）     | 插件自己的代码 / 脚本   |

所有插件（内置与第三方）在全新安装时默认关闭，只有 `settings.plugins` 中显式记录为
`true` 的插件才会运行或改变界面；插件页只负责展示开关，不会自动启用任何插件。

内置的白噪音（`orbit.white-noise`）是一个 `ambient` 插件，但不是文件夹里的清单：它
不需要安装，显示在内置分组中，也不需要信任。内置番茄（`orbit.tomato`）同样不是
清单，它是编译在前端的视觉开关，不运行代码；启用后普通计时页保留进度环，只把中央
倒计时数字换成可互动番茄，详见 [`USER-GUIDE.md`](USER-GUIDE.md) 第 7 节。第三方的
`utility` 插件**必须**声明 `code`，不能带 `ambient` / `dial`；内置番茄是内置视觉
开关的例外。`utility` 插件之间互不影响，也不参与环境音/拨盘的同类互斥。

> 安全提示：可执行插件会运行第三方代码。只安装和信任你理解来源的插件；JS 沙箱与
> 信任警告会降低风险，但**不会**把不受信任的代码变成安全的。详见
> [第 10 节](#10-安全模型)。

## 1. 插件目录

插件存放在应用**数据目录**下的 `plugins` 子目录（设置 → 数据 → 数据目录 中查看；
便携版为程序旁的 `data/plugins/`）：

| 平台    | 默认路径                                                    |
| ------- | ----------------------------------------------------------- |
| Windows | `%APPDATA%\com.orbit.pomodoro\plugins\`                     |
| macOS   | `~/Library/Application Support/com.orbit.pomodoro/plugins/` |

可以在应用内打开：**插件 → 开发者 → 打开插件目录**。目录不存在时会自动创建。

每个插件占一个**一级子文件夹**，清单固定命名为 `plugin.json`；清单通过相对路径
引用的代码与图片也必须在这个文件夹内：

```text
plugins/
├── example.focus-quote/
│   ├── plugin.json          ← 清单（必需）
│   ├── main.js              ← code.entry（JavaScript 示例）
│   └── assets/
│       ├── sun.svg          ← image 设置项引用的图片
│       └── moon.svg
├── example.rain-noise/
│   └── plugin.json
├── example.neon-dial/
│   └── plugin.json
├── example.camera-snapshot/
│   ├── plugin.json
│   ├── main.py              ← code.entry（Python 示例）
│   └── requirements.txt
└── README.txt               ← 直接放在 plugins/ 下的文件会被忽略
```

- 文件夹名字可以随意（建议与 `id` 一致），插件身份来自清单里的 `id`，不是文件夹名；
- 只会扫描**一层**子目录，更深的目录不会被读取；
- 每个子文件夹最多读取一个 `plugin.json`；代码入口与 `image` 设置项引用的图片在
  清单校验时按需读取，其它文件不会主动读取（脚本运行时自己读取的文件除外）；
- 清单、JS 入口与图片都**拒绝符号链接**，防止越过插件文件夹读取。

## 2. 安装、启用、停用与信任

### 安装与更新

1. 打开「插件」页 → 「开发者」→ **打开插件目录**；
2. 把一个包含 `plugin.json` 的插件文件夹复制进去（例如仓库里的
   [`examples/plugins/focus-quote`](../examples/plugins/focus-quote) 或
   [`examples/plugins/camera-snapshot`](../examples/plugins/camera-snapshot)）；
3. **重启 Orbit**。插件清单只在启动时扫描，运行中不会自动发现、更新或删除文件夹；
4. 重启后插件出现在「已安装」分组里。

更新插件时用新版本覆盖同一个文件夹（或整个文件夹），再重启 Orbit；建议同时提升
`version`。文件夹名可以不与版本相关。

删除插件：先停用，再删除插件文件夹，最后重启 Orbit。残留的启用状态与信任状态不会
造成问题：只有还存在的清单才会显示，找不到对应 `id` 的状态会被忽略。插件的私有数据
（见第 7 节）**不会**随插件删除而清除，需要时请手工删除。

### 启用 / 停用

- 打开插件行右侧的开关即可启用；再次点击关闭即停用；
- **同一时间每种类型只能启用一个插件**：启用一个新的 `ambient` 插件会自动停用
  当前启用的白噪音或其它 `ambient` 插件，`dial` 插件同理；
- 启用状态保存在 `settings.json` 的 `plugins` 字段（`id → true/false`）里，重启后
  保持；
- 停用只是关闭效果，不会删除插件文件夹，也不会清除设置值、信任状态或私有数据；
- 可执行插件被停用后，它的 Worker / 进程运行时立即停止接收后续事件。

### 可执行插件与信任

清单里有 `code` 块的第三方插件被启用时，Orbit 会先弹出**安全警告**：

![启用可执行插件前的安全警告](assets/screenshot-trust-dialog.png)

- 标题为「启用可执行插件？」，正文说明「此插件将执行代码，请仅启用你信任的插件。」，
  并显示插件名与作者；
- 点「取消」：开关保持关闭，不写入信任；点「仍要启用」：在同一次设置写入中记录信任
  （`trustedPlugins[id] = true`）并启用插件；
- 信任是**按插件 id 持久化**的：信任一次后，以后停用 / 重新启用不会再弹警告；
  信任也**不随插件内容或版本变化**——用新版本覆盖插件文件夹后，应用不会再次询问，
  因此只应信任你确认过来源的插件，更新后请重新检查代码；
- 内置插件默认受信任；纯声明式插件没有代码，永远不会弹警告；
- 界面目前没有「撤销信任」按钮；要撤销，请退出应用后把 `settings.json` 中
  `trustedPlugins` 对应项改为 `false`（或删除该项）再启动，或直接删除插件文件夹。

插件行上会显示一个小的 **`CODE`** 徽标（悬停提示「此插件会执行代码，请确认来源
可信。」），用来区分可执行第三方插件与纯声明式插件；没有 `code` 的插件没有徽标。
内置白噪音没有徽标。

Rust 侧同样执行这条规则：只有**已启用 + 已信任 + 有 `code` 块**的插件才会被运行时
选中（见 [第 4 节](#4-可执行插件运行时)）。这是对前端状态的二次校验（纵深防御），
即使手工编辑 `settings.json` 也无法绕过信任。

### 插件设置

清单声明了设置项（`settings` 非空）的插件，会在开关左侧多显示一个**齿轮按钮**；
没有声明设置项的插件（以及旧版清单）不显示齿轮。点击齿轮打开**同一个**扁平设置
对话框：

![插件设置对话框（可执行示例 Focus quote）](assets/screenshot-plugin-settings.png)

- 标题是插件名；每一行由清单里的 `icon` 引导，右侧是控件。七种设置类型的控件见
  [3.4 节](#34-settings-数组可选)；
- 界面刻意保持极简：设置项本身**没有** `label` 字段，也不显示说明文字，只有控件
  本身与图标的层级；无障碍名称由「插件名 · 设置 key」组成；
- 所有控件都是应用共享控件（动画下拉框、单行文本框、图片选择条、开关、滑杆、
  色板），键盘与减少动效规则与设置页一致；
- 选择立即保存（没有「确定 / 取消」按钮），`Esc`、点击遮罩或右上角关闭按钮退出；
- 设置**立即保存并重新解析**，不需要重启 Orbit，也不会重置计时或重建排程；拨盘
  配色、音量与音色都即时生效；文本类设置在失焦或按回车时提交；
- 插件处于停用状态时也可以编辑设置，重新启用后使用新值；
- 值保存在 `settings.json` 的 `pluginSettings` 中（见第 8 节）；停用、删除插件都
  不会删除这些值（删除后成为无害的残留数据）；
- 可执行插件不会自动获得设置值：JS 插件通过 `orbit.getSettings()` 读取合并后的
  设置快照，脚本插件需要自己读取 `settings.json`（不推荐）或在代码里写死，见
  [4.1](#41-javascript-运行时) / [4.2](#42-脚本运行时)。

## 3. 清单格式（`plugin.json`）

JSON 对象，UTF-8 编码（允许 BOM），严格区分大小写；未知的额外字段会被忽略，方便
将来添加可选字段。

### 3.1 顶层字段

| 字段          | 类型           | 必填                        | 规则                                                                                                                                                                                   |
| ------------- | -------------- | --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `id`          | string         | ✅                          | 1–64 个字符，只允许小写 ASCII 字母、数字、`.`、`_`、`-`（正则 `[a-z0-9._-]{1,64}`），即 `^[a-z0-9._-]{1,64}$`；建议使用反向域名或命名空间，如 `com.example.rain`、`example.rain-noise` |
| `name`        | string         | ✅                          | 插件显示名，去掉首尾空白后 1–80 个字符                                                                                                                                                 |
| `description` | string \| null | ❌                          | 可选描述，去掉首尾空白后最多 280 个字符；空串或只有空白等价于 `null`                                                                                                                   |
| `version`     | string         | ✅                          | 1–32 个字符的版本字符串，保存原样（应用不强制 SemVer，但强烈建议使用 `MAJOR.MINOR.PATCH`）                                                                                             |
| `author`      | string \| null | ❌                          | 可选的作者名，去掉首尾空白后最多 80 个字符                                                                                                                                             |
| `kind`        | string         | ✅                          | `"ambient"`、`"dial"` 或 `"utility"`（小写）；`utility` 不能带 `ambient` / `dial`，且必须声明 `code`                                                                                   |
| `ambient`     | object         | 当 `kind = "ambient"` 时 ✅ | 见 3.2；其它类型下会被忽略                                                                                                                                                             |
| `dial`        | object         | 当 `kind = "dial"` 时 ✅    | 见 3.3；其它类型下会被忽略                                                                                                                                                             |
| `settings`    | array          | ❌                          | 可选的声明式设置项数组，最多 24 项；省略等价于空数组。见 3.4                                                                                                                           |
| `code`        | object         | ❌                          | 可选的可执行部分；省略表示纯声明式插件。见 3.5                                                                                                                                         |
| `locales`     | object         | ❌                          | 可选的插件名/描述翻译，键为 `zh` 或 `en`，最多两项；可只提供一个语言，顶层 `name` / `description` 是回退。见 3.1.1                                                                     |

`name`、`version` 不能为空或纯空白字符串；`kind` 不支持大写或其它值，非法值会让
整个插件被跳过。

#### 3.1.1 插件多语言

`locales` 可选，用于让插件名、描述、设置项标签和选项文字跟随应用语言。只允许
`zh` / `en` 两个键，开发者可以只提供一个；当前语言没有对应翻译时使用顶层
`name` / `description` 与清单里的原始设置文字。每个语言的 `name` 必填、
`description` 可选；`settings` 可选，键为设置 key，支持 `label` 与按 option
`value` 索引的 `options` 标签。长度规则与对应的顶层字段一致：

```json
{
  "name": "Rain noise",
  "description": "Soft pink noise for a rainy focus session.",
  "settings": [
    {
      "key": "noise",
      "type": "select",
      "icon": "waves",
      "default": "pink",
      "options": [
        { "value": "white", "label": "White noise", "icon": "waves" },
        { "value": "pink", "label": "Pink noise", "icon": "waves" }
      ]
    }
  ],
  "locales": {
    "zh": {
      "name": "雨声",
      "description": "适合雨天专注的柔和粉红噪音。",
      "settings": {
        "noise": {
          "label": "音色",
          "options": { "white": "白噪音", "pink": "粉红噪音" }
        }
      }
    }
  }
}
```

### 3.2 `ambient` 对象

| 字段     | 类型   | 必填 | 规则                                                                      |
| -------- | ------ | ---- | ------------------------------------------------------------------------- |
| `noise`  | string | ✅   | `"white"`、`"pink"` 或 `"brown"`（小写）                                  |
| `volume` | number | ❌   | `0.0`–`1.0`，缺省为 `0.4`；超出范围会被裁剪到边界，非有限数值回退到 `0.4` |

`ambient` 里的值是该插件音频的**默认配置**。如果清单同时声明了 `noise` /
`volume` 设置项，运行时用用户选择覆盖这里的默认值（见第 9 节）；下面的示例就是一个
可调音色与音量的插件：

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

### 3.3 `dial` 对象

五个颜色字段全部必填，格式为 CSS 十六进制颜色：`#rgb`、`#rrggbb` 或 `#rrggbbaa`
（`#` 不能省略），大小写均可；应用会去掉首尾空白并统一转成小写。非法颜色会让整个
插件被跳过。

| 字段         | 对应界面元素             | 对应 CSS 变量       | 主题中的回退值       |
| ------------ | ------------------------ | ------------------- | -------------------- |
| `progress`   | 专注进度弧、进度点与彗星 | `--dial-progress`   | `--voltage`          |
| `break`      | 休息时段的进度弧         | `--dial-break`      | `--brk`              |
| `track`      | 未完成的进度轨道         | `--dial-track`      | `--line`             |
| `ink`        | 拨盘中央的计时数字       | `--dial-ink`        | `--ink`              |
| `background` | 拨盘圆环背后的底色       | `--dial-background` | 透明（沿用当前主题） |

`dial` 里的颜色同样是**默认配色**：如果清单同时把五个颜色声明为 `color` 设置项，
用户选择会覆盖这里的默认值（见第 9 节）。下面示例同时声明了五个颜色设置项：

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

> `dial` 插件只改变**拨盘区域**的配色（圆环、进度、数字与拨盘背景），不会改变
> 窗口、侧栏、设置页或任意主题颜色。

### 3.4 `settings` 数组（可选）

`settings` 是一个声明式设置项数组。每一项都必须有 `key`、`type`、`icon`，`type`
是小写字符串并决定其余字段；最多 24 项，`key` 在同一插件内必须唯一。

| 字段   | 适用类型 | 规则                                                                                           |
| ------ | -------- | ---------------------------------------------------------------------------------------------- |
| `key`  | 全部     | 1–32 个字符，`[a-z0-9_-]`；同一插件内唯一；也是 `pluginSettings` 的键                          |
| `type` | 全部     | `"select"` / `"dropdown"` / `"number"` / `"toggle"` / `"text"` / `"color"` / `"image"`（小写） |
| `icon` | 全部     | 1–32 个字符，`[a-z-]`；未知名称不会报错，界面回退到 `settings` 图标                            |

七种类型共用应用里的共享控件，呈现方式与校验规则如下：

| `type`     | 控件                                 | 字段                                                                      |
| ---------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `select`   | 选项按钮组（chips），点选即切换      | `options`（2–16 个）、`default`                                           |
| `dropdown` | 动画下拉框（与设置页同一组件）       | 与 `select` 完全相同；只是呈现为下拉弹层                                  |
| `number`   | 滑杆 + 当前数值                      | `min`、`max`（`min < max`）、`step`（> 0）、`default`（有限且位于闭区间） |
| `toggle`   | 标准开关                             | `default`（布尔）                                                         |
| `text`     | 单行文本框，失焦 / 回车提交          | `maxLength`（1–200）、`default`（字符数不超过 `maxLength`）               |
| `color`    | 圆形色板，点击打开系统颜色选择器     | `default`（`#rgb` / `#rrggbb` / `#rrggbbaa`，统一转小写）                 |
| `image`    | 横向滚动的圆角方块图片条，点选即切换 | `options`（1–16 个）、`default`（必须是某个选项 `value`）                 |

`select` / `dropdown` / `image` 的选项对象：

| 字段    | 类型   | 必填            | 规则                                                                                                                                                   |
| ------- | ------ | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `value` | string | ✅              | 1–32 个字符，`[a-z0-9._-]`；保存到 `pluginSettings` 的就是它                                                                                           |
| `label` | string | `select` 必填   | 去掉首尾空白后 1–24 个字符；`select` 显示在按钮上，`image` 只作为工具提示与无障碍名称                                                                  |
| `icon`  | string | ❌（仅 select） | 1–32 个字符，`[a-z-]`；在 `select` 选项文字左侧显示，缺省序列化为 `null`                                                                               |
| `image` | string | `image` 必填    | 插件文件夹内的相对路径（规则同 3.5 的 `entry`），扩展名 `png` / `jpg` / `jpeg` / `webp` / `svg`，文件 ≤ 64 KiB；Rust 读取后内嵌为 `data:` URL 传给前端 |

说明：

- `image` 选项的 `image` **不能**是 `http(s)`、`data:` 或绝对路径；只能是插件文件夹内
  的普通文件。读取时会跳过符号链接，并拒绝超过 64 KiB 的文件；
- `label` 对 `image` 是可选的；省略时无障碍名称回退到选项的 `value`；
- 以下 `settings` 片段同时使用了七种类型（数值、颜色与 key 只是示例）：

```json
"settings": [
  {
    "key": "noise",
    "type": "select",
    "icon": "waves",
    "default": "white",
    "options": [
      { "value": "white", "label": "White", "icon": "waves" },
      { "value": "pink", "label": "Pink", "icon": "waves" },
      { "value": "brown", "label": "Brown", "icon": "waves" }
    ]
  },
  {
    "key": "tone",
    "type": "dropdown",
    "icon": "bell",
    "default": "info",
    "options": [
      { "value": "info", "label": "Info", "icon": "info" },
      { "value": "success", "label": "Encourage", "icon": "check" }
    ]
  },
  { "key": "volume", "type": "number", "icon": "volume", "min": 0, "max": 100, "step": 5, "default": 40 },
  { "key": "soft", "type": "toggle", "icon": "bell", "default": true },
  { "key": "quote", "type": "text", "icon": "keyboard", "maxLength": 80, "default": "Focus is a habit." },
  { "key": "progress", "type": "color", "icon": "palette", "default": "#f05a47" },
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
]
```

要点：

- **只有第 9 节运行时契约读取的 key 才会自动影响声音 / 拨盘**：`ambient` 插件读取
  `noise` / `volume`，`dial` 插件读取 `progress` / `break` / `track` / `ink` /
  `background`。声明其它 key 是合法的——它们会出现在设置对话框里并被保存；效果由
  插件的可执行代码（`orbit.getSettings()`）自己决定；
- **设置项没有 `label` 字段**：界面只用图标 + 控件本身表达含义，`select` / `dropdown`
  的选项文字来自 `label`；无障碍名称由前端拼接「插件名 · 设置 key」；
- 旧清单省略 `settings` 时，插件照常加载，`PluginEntry.settings` 为 `[]`（没有齿轮
  按钮）。给现有插件**新增可选设置项**是向后兼容的变更。

### 3.5 `code` 对象（可选）

`code` 声明插件的可执行部分。省略它就是一个纯声明式插件；声明后，插件必须通过
信任流程才会运行（第三方插件），并在启用期间接收自己订阅的事件。

```json
{
  "runtime": "javascript",
  "entry": "main.js",
  "interpreter": null,
  "args": [],
  "hooks": ["app.started", "focus.completed"],
  "heartbeat": null
}
```

| 字段          | 类型           | 必填 | 规则                                                                                                                                     |
| ------------- | -------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `runtime`     | string         | ✅   | `"javascript"` 或 `"executable"`（小写）                                                                                                 |
| `entry`       | string         | ✅   | 插件文件夹内的相对路径，1–128 个字符；只用 `/` 分隔，不能是绝对路径、不能含 `\`、`:`、空段、`.`、`..`；文件必须是普通文件（非符号链接）  |
| `interpreter` | string \| null | ❌   | 仅 `executable` 可用；`null` 表示直接运行 `entry`。非空时 1–64 个字符，只允许 `[A-Za-z0-9._-]`（**必须是 PATH 中的命令名，不能是路径**） |
| `args`        | string[]       | ❌   | 至多 8 个，每个至多 128 个字符；原样传给子进程                                                                                           |
| `hooks`       | string[]       | ✅   | 1–10 个、不重复的事件名，见第 5 节；这是事件订阅的**白名单**                                                                             |
| `heartbeat`   | object \| null | ❌   | 可选的心跳调度，见第 6 节；省略或 `null` 表示不需要心跳                                                                                  |

运行时额外规则：

- `javascript`：
  - `interpreter` 必须省略或为 `null`（写别的值会让插件被跳过）；
  - `entry` 扩展名必须是 `.js`（不区分大小写）；
  - 文件必须 ≤ **256 KiB**（262144 字节）且是合法 UTF-8 文本；清单校验时读取一次，
    命令 `plugin_code` 读取时再次检查大小；
- `executable`：
  - `entry` 可以是任意普通文件，没有内置大小限制；
  - 没有 `interpreter` 时由操作系统直接执行 `entry`：Windows 依赖文件关联，macOS /
    Linux 需要文件有可执行权限，否则进程派生失败并只记一条警告；
  - `interpreter` 只能是命令名（如 `python`、`node`、`pwsh`），通过系统 PATH 查找；
    不能写绝对路径或带参数（把参数放进 `args`）；
- `hooks` 至少有 1 个；重复项、未知事件名都会让插件被跳过；
- `code` 不存在时，`hooks` / `heartbeat` 没有意义；声明了 `heartbeat` 但 `hooks` 里
  没有 `"heartbeat"` 时不会产生心跳（见第 6 节）。

**JavaScript 清单示例**（`examples/plugins/focus-quote/plugin.json` 的节选）：

```json
{
  "id": "example.focus-quote",
  "name": "Focus quote",
  "kind": "ambient",
  "ambient": { "noise": "white", "volume": 0.0 },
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

> 只做通知/集成的插件使用 `kind: "utility"`，不需要用静音 `ambient` 占位：utility
> 插件互不影响，也不参与环境音/拨盘的同类互斥。Focus quote 与 Camera snapshot 都是
> utility 示例。

**executable 清单示例**：

```json
{
  "id": "com.example.notify",
  "name": "Session notifier",
  "version": "1.0.0",
  "kind": "utility",
  "code": {
    "runtime": "executable",
    "entry": "notify.py",
    "interpreter": "python",
    "args": ["--quiet"],
    "hooks": ["focus.completed", "session.completed"],
    "heartbeat": {
      "mode": "periodic",
      "intervalSec": 300
    }
  }
}
```

## 4. 可执行插件运行时

Rust 的可执行插件运行时在应用启动、`update_settings` 与 `plugins_list` 之后重新
扫描清单并重建「已启用 + 已信任 + 有代码」的插件列表。事件派发不阻塞调用方，也不会
让应用崩溃：派生失败、超时或插件抛错只记录警告 / 一条错误提示。

### 4.1 JavaScript 运行时

JS 插件的源码必须通过清单校验（`.js`、≤ 256 KiB、UTF-8）。启用并信任后，前端宿主
（`src/plugins/host/`）会：

1. 通过 `plugin_code` 命令读取源码；
2. 把源码嵌进一段生成的包装脚本，创建 **Blob URL Web Worker**（应用 CSP 已允许
   `worker-src 'self' blob:`；不需要 `eval`）；
3. 每个插件一个 Worker；Worker 与宿主之间只走白名单消息协议。

Worker 里**没有** DOM、没有 Tauri 内部对象、没有应用的 store；插件只能看到标准的
Worker 全局对象和注入的 `orbit` API。宿主对每条 RPC 再做一次校验，并把插件 id 绑定
在自己一侧——插件无法冒充别的插件。

`orbit` API：

| 成员                                  | 说明                                                                                                                                                                             |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `orbit.version`                       | 固定为 `1`                                                                                                                                                                       |
| `orbit.pluginId`                      | 当前插件 id                                                                                                                                                                      |
| `orbit.on(event, handler)`            | 订阅事件；`handler(payload, event)`，`payload` 是已经 `JSON.parse` 过的对象。重复订阅会叠加；未在清单 `hooks` 里声明的事件不会被派发                                             |
| `orbit.off(event, handler)`           | 取消一个 handler                                                                                                                                                                 |
| `orbit.celebration(preset?)`          | 请求一次庆祝：可选预设 id（见 4.2）；省略 / `random` 时每次随机。宿主校验白名单后，在当前显示器上的透明点击穿透悬浮层播放彩带（约 6.5 秒），主窗口保持不变；无效 id 会拒绝该 RPC |
| `orbit.previewCelebration(preset?)`   | 使用同一个透明悬浮层预览彩带（约 6.5 秒），主窗口不改变大小或视图，彩带可飘出主窗口；用于插件设置中的效果预览。预设校验和 `orbit.celebration` 相同                               |
| `orbit.toast(message, tone?, image?)` | 弹出一条 Orbit Toast。`tone` 为 `"info"` / `"success"` / `"error"`（其它值回退 `"info"`）；`image` 可选，必须是 `data:image/...` URL，且 ≤ 128 KiB 字符                          |
| `orbit.storage.get(key)`              | 读取本插件私有值；不存在返回 `null`；值按 JSON 解码                                                                                                                              |
| `orbit.storage.set(key, value)`       | 写入（JSON 编码）；任何可 JSON 序列化的值；超过 64 KiB 会失败                                                                                                                    |
| `orbit.storage.delete(key)`           | 删除一个 key；不存在时无操作                                                                                                                                                     |
| `orbit.storage.list()`                | 返回本插件的所有 key（排序）                                                                                                                                                     |
| `orbit.storage.clear()`               | 清空本插件的私有存储                                                                                                                                                             |
| `orbit.getSettings()`                 | 返回解析后的设置快照（schema 默认值 + 用户值合并后的普通对象）                                                                                                                   |
| `orbit.log(...args)`                  | 写一条插件日志：最多 8 个参数、每个 ≤ 500 字符；输出到控制台并镜像到 `Orbit.log`                                                                                                 |

JS 插件还会在宿主推送设置快照后收到 `settings.changed` 事件（`payload.settings` 是解析后的完整设置对象）。它不需要写进清单 `hooks`，可用于“选择设置后立即预览”这类交互；初始设置也会派发一次。

边界与错误处理：

- 文本类 RPC 有上限（Toast 500 字符、日志每参数 500 字符等）；超长部分被截断，
  超限的存储写入会被拒绝；
- 插件同步抛错或返回未处理的 Promise rejection 会向宿主报告一条错误；每个插件每个
  会话最多弹一条「插件运行出错」提示，错误同时写入 `Orbit.log`；
- 单个插件的 Worker 崩溃不会影响 React 界面和其它插件；该 Worker 会停止，修复后需要
  重启应用（或在重新扫描清单后由宿主重启）；
- 停用、取消信任或删除插件时，Worker 会被终止；插件源码在重新扫描后发生变化时，
  宿主会重建 Worker；
- 应用启动时 Rust 已经派发过 `app.started`，所以 JS 宿主在**创建**每个 Worker 后会
  补发一次 `app.started`（补发载荷只保证 `startedAt`，不含 `appVersion`）。

一个完整的 JS 插件示例见
[`examples/plugins/focus-quote/main.js`](../examples/plugins/focus-quote/main.js)：

```js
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

### 4.2 庆祝动画（`orbit.celebration`）

`orbit.celebration(preset?)` 是给插件用的“完成感”原语：宿主校验预设后，在主窗口
之外显示一个透明、点击穿透的悬浮窗口并覆盖当前显示器，在其中的 canvas 上播放
canvas-confetti 动画约 6.5 秒，然后隐藏悬浮窗口。主窗口的大小、位置、正常 / 迷你 /
全屏模式都不变；悬浮层不读取屏幕、键盘、剪贴板或应用数据，也不给插件新增权限。

可用预设（14 个固定效果，加上 `random`）：

| id              | 名称       | id                    | 名称     |
| --------------- | ---------- | --------------------- | -------- |
| `classic-burst` | 爆炸式彩带 | `confetti-rain`       | 彩带雨   |
| `fireworks`     | 烟花爆炸   | `rainbow-celebration` | 彩虹庆祝 |
| `matrix-rain`   | 黑客矩阵   | `space-wormhole`      | 宇宙虫洞 |
| `dragon-breath` | 龙息火焰   | `quantum-explosion`   | 量子爆炸 |
| `galaxy-spiral` | 星系漩涡   | `candy-shower`        | 糖果雨   |
| `aurora-dance`  | 极光舞蹈   | `pixel-explosion`     | 像素爆炸 |

示例插件的设置项用 `dropdown` 暴露这 15 个选项（`random` + 14 个固定效果），并在
`session.completed` 时调用：

```js
orbit.on('session.completed', async () => {
  const effect = orbit.getSettings()?.effect || 'random';
  await orbit.celebration(effect);
});
```

插件还可以监听 `settings.changed`，在选择新效果时用 `orbit.previewCelebration`
立即在透明悬浮层中预览（结束后隐藏悬浮层）：

```js
orbit.on('settings.changed', () => {
  orbit.previewCelebration(orbit.getSettings()?.effect || 'random');
});
```

注意：`preset` 会按 RPC 字符串上限截断到 40 字符；只有白名单内的 id 才会播放，未知
id 会以 RPC 错误返回，插件可以捕获。`session.completed` 只在**整个计划**完成时派发，
不是每个专注段。

### 4.3 脚本运行时（`runtime: "executable"`）

脚本插件由 Rust 为**每一个订阅的事件**派生一个短生命周期进程：

- 命令：`interpreter`（若声明）+ `entry` + `code.args`；没有 `interpreter` 时直接执行
  `entry`；
- 工作目录：插件文件夹；
- 环境变量：

  | 变量                | 值                                                     |
  | ------------------- | ------------------------------------------------------ |
  | `ORBIT_PLUGIN_ID`   | 插件 id                                                |
  | `ORBIT_PLUGIN_DIR`  | 插件文件夹的绝对路径（也是工作目录）                   |
  | `ORBIT_PLUGIN_DATA` | `<配置目录>/plugin-data/<id>/` 的绝对路径（见第 7 节） |
  | `ORBIT_EVENT`       | 事件名，例如 `timer.started`                           |
  | `ORBIT_PAYLOAD`     | 事件载荷的 JSON 字符串                                 |

- 同一份 JSON 也会写入子进程的**标准输入**（写完即关闭）；
- 标准输出与标准错误被丢弃（`Stdio::null()`），脚本无法通过输出与 Orbit 交互；
- Windows 上进程以无控制台窗口标志创建；
- 进程最长运行 **15 秒**，超时会被强制结束；后台线程监督，不阻塞计时线程；
- 进程的退出码与输出不会被 Orbit 读取或展示；
- 脚本以当前用户权限运行，可读写自己的数据目录，也可以访问用户能访问的其它文件
  （见安全模型）。

脚本读取事件的最小示例（Python，`entry: "notify.py"`、`interpreter: "python"`）：

```python
import json
import os
import sys

payload = json.loads(sys.stdin.read() or "{}")
with open(os.path.join(os.environ["ORBIT_PLUGIN_DATA"], "events.log"), "a", encoding="utf-8") as log:
    log.write(f'{os.environ["ORBIT_EVENT"]} {json.dumps(payload, ensure_ascii=False)}\n')
```

> 脚本收到的载荷是 **JSON 字符串**（环境变量 / stdin），需要自己解析；JS Worker 收到
> 的则是解析后的对象。

## 5. 事件钩子

清单 `code.hooks` 必须列出插件想接收的事件（白名单，1–10 个，不能重复）。只有
**已启用 + 已信任**的插件会收到事件；事件派发不区分纯声明式效果——即使插件同时
声明了 `ambient` / `dial` 效果，代码仍会按 `hooks` 收到事件。

### 5.1 事件一览

| 事件                | 触发时机                                                                      | 载荷                                                                                  |
| ------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `app.started`       | 应用启动完成、运行时初始化后一次性派发                                        | `{ appVersion, startedAt }`；`startedAt` 为 ISO-8601 UTC 时间                         |
| `timer.started`     | 一个时段从空闲 / 完成态进入运行，或运行中切到下一段                           | 公共字段（见 5.2）                                                                    |
| `timer.paused`      | 运行中 → 暂停                                                                 | 公共字段                                                                              |
| `timer.resumed`     | 暂停 → 继续运行（**只发这一个事件**，不会再发 `timer.started`）               | 公共字段                                                                              |
| `focus.started`     | 新开始的时段是专注段（与 `timer.started` 同时派发）                           | 公共字段                                                                              |
| `focus.completed`   | 专注段完成                                                                    | 完成字段（见 5.3），`kind = "focus"`                                                  |
| `break.started`     | 新开始的时段是休息段（与 `timer.started` 同时派发）                           | 公共字段                                                                              |
| `break.completed`   | 短休 / 长休完成                                                               | 完成字段，`kind = "shortBreak"` / `"longBreak"`                                       |
| `session.completed` | 整个计划完成（在 `focus.completed` / `break.completed` 之外**额外**派发一条） | 完成字段，`kind` 为最后完成的时段                                                     |
| `heartbeat`         | 心跳到期                                                                      | `{ dueAt, intervalSec }`；`dueAt` 为 ISO-8601 UTC，`intervalSec` 为本次实际间隔（秒） |

时间线的具体规则（由 `plugin_runtime::transition_events` 实现）：

- **开始**：`空闲 → 运行`、`时段完成 → 运行`（自动衔接）、`本次完成 → 运行`（新一
  轮），以及「运行中且 index 变化」（完成与自动衔接被合并进一次快照）都会派发
  `timer.started` + `focus.started` / `break.started`；
- **完成**：运行中的时段进入 `时段完成` / `本次完成`，或运行中 index 变化时，按
  **完成前**那个时段的 kind 派发 `focus.completed` / `break.completed`；如果这次完成
  让整个计划结束，再额外派发 `session.completed`；
- **暂停 / 继续**：`运行 → 暂停` 只派发 `timer.paused`；`暂停 → 运行` 只派发
  `timer.resumed`，不会重复派发开始事件；
- 手动「重置」「上一时段 / 下一时段」「跳转时段」本身不派发事件；如果操作前恰好结算
  了一个已到期的时段，则按完成规则派发；
- `app.started` 只在启动时派发一次。**启动之后**才启用 / 信任的可执行插件不会收到
  它（JS 插件在创建 Worker 时会收到一次补发；脚本插件不会）；
- 应用退出过程中不再派发事件；停用 / 取消信任后立即停止派发。

### 5.2 公共字段（start / pause / resume）

```json
{
  "status": "running",
  "remainingMs": 1452000,
  "index": 1,
  "kind": "shortBreak",
  "planTotalMin": 60,
  "snapshot": { "status": "running", "schedule": [], "index": 1, "remainingMs": 1452000 }
}
```

| 字段           | 含义                                                                  |
| -------------- | --------------------------------------------------------------------- |
| `status`       | `idle` / `running` / `paused` / `segmentComplete` / `sessionComplete` |
| `remainingMs`  | 当前时段的剩余毫秒数                                                  |
| `index`        | 当前时段在排程中的下标                                                |
| `kind`         | 当前时段的类型：`focus` / `shortBreak` / `longBreak`                  |
| `planTotalMin` | 本次会话计划的总分钟数                                                |
| `snapshot`     | 完整 `TimerSnapshot`（camelCase），结构见契约文件                     |

### 5.3 完成字段（focus.completed / break.completed / session.completed）

完成事件的 `status` / `remainingMs` / `snapshot` 取自完成**之后**的快照，`index` /
`kind` 描述**刚刚完成**的那个时段：

```json
{
  "status": "segmentComplete",
  "remainingMs": 300000,
  "index": 0,
  "kind": "focus",
  "planTotalMin": 60,
  "snapshot": { "status": "segmentComplete", "index": 0, "remainingMs": 300000 }
}
```

- 两个休息类型（`shortBreak` / `longBreak`）都映射到 `break.completed`；
- `session.completed` 与最后一段的完成事件使用同一份载荷（`status` 通常为
  `sessionComplete`）。

### 5.4 JS 与脚本的差异

| 项目     | JavaScript 插件 Worker                      | `executable` 脚本插件                   |
| -------- | ------------------------------------------- | --------------------------------------- |
| 载荷形式 | 已解析的 JavaScript 对象                    | JSON 字符串（`ORBIT_PAYLOAD` 与 stdin） |
| 订阅方式 | 清单 `hooks` + 运行时 `orbit.on(event, fn)` | 清单 `hooks`；每个事件启动一个进程      |
| 生命周期 | 长期运行的 Worker                           | 一次性进程（≤15 秒）                    |
| 错误反馈 | 错误提示 + `Orbit.log`                      | 只写 `Orbit.log` 警告（派生 / 超时）    |

## 6. 心跳

`code.heartbeat` 让插件在没有用户操作时也能按计划收到 `heartbeat` 事件。它必须与
`hooks` 里的 `"heartbeat"` 一起使用；只有声明了 `heartbeat` **且**订阅了
`"heartbeat"` 事件的插件才会被调度。

两种模式：

| 模式       | 行为                                                    | 字段与范围                                                                                                                                                     |
| ---------- | ------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `periodic` | 固定间隔；可引用插件设置里的数字                        | `intervalSec`：10–86400（秒，可小数，作为未配置设置时的默认值）；`intervalSetting`（可选）：设置 key，必须是 `number` 设置，取其值 10–86400 覆盖 `intervalSec` |
| `normal`   | 以 `meanSec` 为均值、`stddevSec` 为标准差的截断正态分布 | `meanSec` 10–86400；`stddevSec` 0.1–86400；`minSec` / `maxSec` 5–86400 且 `minSec ≤ maxSec`；`meanSec` 必须在 `[minSec, maxSec]` 内；不支持 `intervalSetting`  |

规则与实现：

- 调度器：`executable` 插件由 Rust 的后台心跳线程调度（每秒检查一次，应用退出时
  停止）；`javascript` 插件由前端宿主用 `setTimeout` 按同一契约调度（间隔至少
  1 秒，防止忙循环）；
- `normal` 模式用 Box–Muller 变换生成正态样本，再裁剪到 `[minSec, maxSec]`；每次
  触发后重新抽取下一次间隔。它适合「每隔几分钟随机提醒一次」这类自然节奏，避免
  固定节拍带来的机械感；
- `periodic` 可以声明 `intervalSetting` 指向一个 `number` 设置：运行时读取该
  设置的当前值（10–86400 秒）作为间隔，未设置或值非法时回退到 `intervalSec`；
  修改设置会触发运行时重新加载，并从修改时刻起按新间隔重新计时。`normal` 模式不支持
  该字段，避免把用户设置的均值与静态的 `stddevSec` / 截断范围混在一起；
- 首次心跳在插件被调度 / 重新加载后按当前配置开始计时；停用、取消信任、删除插件
  或应用退出会移除调度；
- 载荷 `{ dueAt, intervalSec }`：`dueAt` 是本次心跳的到期时间（ISO-8601 UTC），
  `intervalSec` 是产生本次心跳的间隔（JS 宿主取整为整数秒）；
- 间隔下限（周期 10 秒、截断 5 秒）防止插件被过于频繁地唤醒；上限 24 小时避免
  意外创建超长定时器；这些是硬限制，超出会让插件被跳过。

```json
"heartbeat": { "mode": "periodic", "intervalSec": 600 }
```

```json
"heartbeat": { "mode": "periodic", "intervalSec": 60, "intervalSetting": "interval_sec" }
```

```json
"heartbeat": {
  "mode": "normal",
  "meanSec": 300,
  "stddevSec": 60,
  "minSec": 120,
  "maxSec": 600
}
```

> 清单里只需要写所选模式使用的字段；未使用的字段在传给前端的 `PluginCode.heartbeat`
> 里统一为 `0.0`（`intervalSetting` 为 `null`）。`intervalSetting` 引用的 key 必须
> 出现在同一个清单的 `settings` 里且类型为 `number`，否则清单会被拒绝。`heartbeat`
> 为 `null` 或省略表示不调度心跳。JS 插件的心跳同样读取该设置覆盖值。

## 7. 插件私有数据存储

每个插件都有一个独立的数据文件夹，位于应用数据目录下：

```text
<data_dir>/plugin-data/
├── example.focus-quote/
│   ├── storage.json        ← JS 插件键值存储（也供脚本插件共享）
│   └── events.log          ← 脚本插件自己写的文件示例
└── com.example.notify/
    └── storage.json
```

- `storage.json` 是一个 JSON 对象（`BTreeMap<String, String>`），字符串到字符串；
  JS 侧通过 `orbit.storage.set` 写入的值会先 `JSON.stringify`，读取时再解码，因此
  可以保存数字、布尔、对象、数组、`null` 等任意可 JSON 序列化的值；
- `executable` 脚本通过环境变量 `ORBIT_PLUGIN_DATA` 拿到**同一个**文件夹；Rust 会在
  每次派生进程前确保目录存在，脚本可以自由读写自己需要的文件（不走 64 KiB 单值
  上限，但请自行控制磁盘占用）；
- 存储按插件 id 隔离：一个插件无法读取或覆盖另一个插件的数据；命令层也会校验 id
  与 key 的格式；
- 数据不会随停用 / 删除插件自动清除；删除插件后如需清理，请手动删除
  `plugin-data/<id>/`。

容量与安全限制：

| 项目       | 限制                                                                          |
| ---------- | ----------------------------------------------------------------------------- |
| key        | `[a-z0-9_.-]{1,64}`                                                           |
| 单个 value | ≤ 64 KiB（65536 字节，UTF-8；Rust 检查字节长度，JS 宿主也检查一次）           |
| 整个文档   | 紧凑 JSON 序列化后 ≤ 256 KiB（262144 字节）；超限的写入被拒绝，原文件保持不变 |
| 写入方式   | 原子写入（临时文件 + rename），读取方不会看到半写文件                         |
| 损坏文件   | 隔离为 `storage.json.corrupt-<时间戳>`，插件从空存储继续工作                  |
| 文档结构   | 非对象 / 无法解析的文档按损坏处理；值不是字符串时同样无法加载                 |

最佳实践：

- **按用途命名 key**：如 `last_run_at`、`stats.completed`、`prefs.theme`，避免和其它
  版本的插件冲突；用 `.` 分段比拉长 key 更清晰；
- **保持小**：每次 `set` 都会重写整个文档；不要把它当作数据库。大块或频繁追加的
  数据适合交给 `executable` 脚本自己写文件；
- **把它当普通数据**：文件是明文 JSON，用户和其它本地程序都能读取 / 修改；不要存
  密码、令牌等敏感信息；
- **处理失败**：容量上限或磁盘错误会让 `set` reject；插件应捕获并降级，而不是让
  每次事件都报错；
- **升级兼容**：读取旧值时做类型判断；`get` 返回 `null` 表示从未写入过。

JS 示例（带计数器）：

```js
const raw = await orbit.storage.get('stats.completed');
const completed = Number.parseInt(typeof raw === 'number' ? String(raw) : raw || '0', 10) || 0;
await orbit.storage.set('stats.completed', completed + 1);
```

## 8. 启用状态、设置值与信任的持久化

启用状态保存在 `settings.json` 的 `plugins` 对象里：

```json
{
  "plugins": {
    "orbit.white-noise": true,
    "example.focus-quote": false,
    "example.neon-dial": true
  }
}
```

插件设置值保存在同一文件的 `pluginSettings` 对象里，结构是
`插件 id → 设置 key → string | number | boolean`：

```json
{
  "pluginSettings": {
    "orbit.white-noise": { "noise": "pink", "volume": 55 },
    "example.neon-dial": { "progress": "#00f5d4", "ink": "#e0fbfc" }
  }
}
```

可执行插件的信任标记保存在 `trustedPlugins` 里（`插件 id → true/false`）：

```json
{
  "trustedPlugins": {
    "example.focus-quote": true
  }
}
```

- 设置值与启用状态**相互独立**：停用插件不会删除已保存的值，重新启用后继续使用；
  删除插件文件夹后，残留的设置值会被忽略（不会被读取，也无害）；
- 值按标量保存：字符串（如 `select` 的选项 `value`、`color` 的颜色、`text` 的文本）
  最长 **256** 个字符（比 `text` 的 `maxLength` 上限 200 更宽，给未来类型留余量），
  `number` 必须是有限数字，`toggle` 保存布尔值；`null`、数组、对象会被丢弃；
- Rust 只做通用边界清洗，不按插件 schema 校验：最多 **128** 个插件 id、每个插件最多
  **32** 个 key、key 必须符合 `[a-z0-9_-]{1,32}`、字符串值最多 **256** 个字符、数字必须
  是有限值；插件 id 与 key 非法的条目会被删除；
- `trustedPlugins` 同样最多 128 条，只接受合法插件 id；值为 `true` 才表示受信任；
  没有 `code` 的插件不需要、也不会自动写入信任；
- 真正按 schema 校验发生在**前端**：缺少的值使用清单 `default`；非法值回退到
  `default`；超出范围的数字被裁剪到 `[min, max]`；未知 key 忽略。因此手工编辑
  `settings.json` 写错值时，应用不会崩溃，只是该设置回到默认值；
- 内置白噪音的 `id` 固定为 `orbit.white-noise`，它的设置同样存放在
  `pluginSettings["orbit.white-noise"]` 里；
- 应用在切换开关时会自动关闭同类型的其它插件，保证同类互斥：
  - `ambient`：内置白噪音与所有第三方 `ambient` 插件互斥，最多一个启用；
  - `dial`：所有第三方 `dial` 插件互斥，最多一个启用；
- 如果手工编辑 `settings.json` 同时启用了多个同类型插件，前端解析时仍有确定行为：
  `ambient` 优先使用内置白噪音，否则使用 `id` 字典序最小的已启用插件；`dial` 使用
  `id` 字典序最小的已启用插件。正常使用 UI 不会出现这种状态。

## 9. 声明式运行时效果

启用的插件在应用 `ambient` / `dial` 效果前，前端会先做一次 **schema 合并**
（`src/plugins/config.ts`）：

- 以清单里的 `settings` 为 schema，逐个 key 读取 `pluginSettings` 里的值；
- 缺失的值使用 `default`；`select` / `dropdown` 的未知取值回退 `default`；`number`
  的非法值回退 `default`、越界值裁剪到 `[min, max]`；`toggle` 非布尔值回退
  `default`；`color` 非十六进制回退 `default`；`text` 截断到 `maxLength`；`image`
  只接受声明过的选项值，否则回退 `default`；`pluginSettings` 里 schema 未声明的 key
  被忽略。
- 合并结果再交给各类型的固定运行时，同时可通过 `orbit.getSettings()` 提供给 JS 插件。

### `ambient`

- 音频由 Web Audio 在运行时合成，不加载任何音频文件；
- 清单的 `ambient.noise` / `ambient.volume` 是默认值，支持两个可选设置项覆盖：
  - **`noise`**：`select`（也可以声明为 `dropdown`），取值必须是 `"white"` /
    `"pink"` / `"brown"`；其它值（或未声明该设置）回退到清单的 `ambient.noise`。
    环境音播放中切换音色会**立即**重新生成对应的噪声源；
  - **`volume`**：`number`，按 **0–100** 解释，`volume / 100` 覆盖清单的
    `ambient.volume`（该值本身仍在 0–1 内使用）；超出 0–100 时由前端裁剪。播放中
    拖动音量滑杆会平滑过渡；
- 与内置白噪音使用同一套契约：内置项默认白噪音、音量 40（即 0.4），用户值保存在
  `pluginSettings["orbit.white-noise"]`；
- 需要一次用户点击或按键来解锁浏览器 / WebView 的自动播放限制；
- 与「提示音」设置互不影响：提示音是时段结束的铃声，环境音是持续播放的背景声；
- 窗口隐藏到托盘时环境音继续播放，退出应用后停止。

### `dial`

- 启用后，前端在 `document.documentElement` 上设置 `--dial-progress`、
  `--dial-break`、`--dial-track`、`--dial-ink`、`--dial-background`；
- 五个颜色都可以声明为 `color` 设置项，用用户选择覆盖清单 `dial` 对象里的默认配色；
  `key` 与清单字段同名（`progress` / `break` / `track` / `ink` / `background`）；
  用户值非法或缺少时使用清单配色；
- 停用或删除插件时这些变量被移除，拨盘回退到当前主题的颜色；
- 与主题互不冲突：任意主题下都可以启用拨盘配色，拨盘配色优先；
- 切换主题不会停用插件。

> 声明了 `settings` 但 key 不在上面契约里的插件仍然合法：那些设置会出现在对话框里
> 并被保存；对于纯声明式插件它们不会自动产生运行时效果，对于可执行插件可以通过
> `orbit.getSettings()` 自行使用。

`executable` 插件的代码副作用（Toast、文件、外部程序、网络等）**不受**上面这组固定
效果的约束，它以当前用户权限做代码允许的事情——这正是信任警告存在的原因。

## 10. 安全模型

Orbit 同时支持「数据」与「代码」，两条规则分开描述：

### 10.1 清单与纯声明式插件

1. **清单是数据**：Rust 只把 `plugin.json` 当 JSON 解析；纯声明式插件没有任何脚本、
   动态库或网络加载；
2. **只读需要的文件**：扫描只读一级子文件夹中的 `plugin.json`；`code.entry` 与
   `image` 图片在清单校验时按需读取，且必须位于插件文件夹内、拒绝符号链接；
3. **严格输入校验**：第 3、4 节的所有限制在 Rust 侧执行；非法清单被跳过而不是让
   应用失败；
4. **声明式效果受限**：`ambient` 只能选择三种噪声算法与一个 0–1 音量；`dial` 只能
   提供五个经过十六进制校验的颜色。声明式设置项只能在清单**自己声明的选项 / 数值
   范围 / 布尔值 / 十六进制颜色 / 文本长度**里取值，没有表达式、引用或任意 CSS；
5. **设置值与信任值也是数据**：用户值只作为标量保存（布尔 / 有限数字 / 最长 256
   字符的字符串），前端读取时按 schema 回退与裁剪，绝不把插件提供的字符串当作代码、
   选择器或文件路径执行；
6. **渲染安全**：`name` / `description` / `author` / 选项 `label` 只作为文本渲染
   （由 React 转义），`id` 只作为映射键与列表键使用；`icon` 名只用于在白名单图标
   集里查找，未知名称回退到默认图标。

### 10.2 可执行插件

1. **信任是必需的**：第三方可执行插件只有被用户显式信任后才会启动；Rust 侧再次
   校验「已启用 + 已信任 + 有代码」，手工改 `settings.json` 打开开关也无法执行；
2. **JavaScript 沙箱**：JS 运行在独立的 Blob Web Worker 中，没有 DOM、没有 Tauri
   IPC、没有应用 store；只暴露 `orbit` API，RPC 方法白名单由宿主二次校验，插件 id
   由宿主绑定；应用 CSP 允许 `worker-src 'self' blob:`，但没有远程网络目标；
3. **脚本进程隔离**：每个事件派生一个独立进程，工作目录限定在插件文件夹，stdout /
   stderr 丢弃，Windows 无控制台窗口，最长 15 秒后强制结束；载荷通过环境变量与
   stdin 传入；
4. **数据隔离**：键值存储按插件 id 分文件夹，无法读取其它插件的数据；
5. **沙箱不是安全边界**：JS Worker 降低风险（没有 DOM / Tauri 内部对象），但插件
   仍是在本机运行的第三方代码；`executable` 脚本以**你的用户权限**运行，可以读写
   你能读写的文件、执行你能执行的程序。信任前请阅读插件源码、确认来源，只安装你
   信任的插件。

已知边界：

- 插件目录位于用户配置目录中，能写这里的人本来就能修改 `settings.json`；插件系统
  不扩大本机权限边界，但会执行你**信任的**第三方代码；
- 应用不提供网络下载插件、插件市场或远程更新；插件只会从本地目录读取；
- 插件行为（例如脚本做了什么）由插件作者负责，不属于 Orbit 自身的漏洞；但沙箱
  绕过、信任校验绕过、路径穿越等属于安全漏洞，请按 [`../SECURITY.md`](../SECURITY.md)
  私密报告。

## 11. 版本与兼容性

- 当前清单没有 `schemaVersion` 字段，1.0 的校验规则即本文档所述规则；
- 应用会忽略未知字段，因此新增可选字段可以向后兼容；新增**必填**字段或改变语义
  属于破坏性变更，会在文档中明确标注；
- `settings`、`code`、`code.heartbeat` 都是可选字段：没有它们的旧清单照常加载；
- 给已有插件新增可选设置项、给已有设置项追加 `select` / `dropdown` / `image` 选项、
  给新版应用新增可选 `code` 能力，都是向后兼容的变更；改变已有设置 key 的语义、
  缩小数值范围或移除选项会悄悄改变用户已保存的值，属于破坏性变更，请改用新的 key；
- 建议每次发布提升 `version`（SemVer），并在插件自述里写清最低兼容的 Orbit 版本；
- 修改 `kind` 时请使用新的 `id`（同一 `id` 改变类型会让旧的启用状态失去意义）；
- 可执行插件的 `hooks` 是白名单：新增事件需要新版 Orbit 支持；旧版应用会忽略未知
  事件名并让整个插件被跳过（而不是部分生效）；
- 元数据长度上限（80/280/80/32 字符）同时也是列表界面的排版约束，请遵守。

## 12. 编写内置插件

内置插件与第三方插件共享同一套声明式运行机制（包括设置 schema），但它编译在应用
内，没有清单文件，也不能带 `code` 块（可执行部分只来自插件文件夹）：

| 层         | 文件                                                          | 作用                                                                                                                                                                                         |
| ---------- | ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 类型       | `src/plugins/types.ts`                                        | `PluginDefinition`（`PluginEntry` + `builtin` + `icon`），前端可渲染的插件模型                                                                                                               |
| 常量       | `src/lib/constants.ts`                                        | `WHITE_NOISE_PLUGIN_ID = 'orbit.white-noise'`、`TOMATO_PLUGIN_ID = 'orbit.tomato'`                                                                                                           |
| 内置定义   | `src/plugins/builtin.ts`                                      | `BUILTIN_WHITE_NOISE_AMBIENT`（回退配置 白噪音 / 0.4）、`BUILTIN_WHITE_NOISE_SETTINGS`（设置 schema：音色 select + 音量 number 0–100/步进 5/默认 40）、`BUILTIN_TOMATO` 与内置番茄的视觉实现 |
| 目录       | `src/plugins/catalog.ts`                                      | `builtinWhiteNoise(t)` 构造内置白噪音并用 i18n 翻译设置项选项文字；`buildPluginCatalog(installed, t)` 把 Rust 返回的清单与内置插件合并，内置项永远在最前                                     |
| 设置       | `src/plugins/config.ts`                                       | 纯函数：`sanitiseSettingValue` / `resolvePluginConfig` 按 schema 合并用户值；`ambientFromConfig` / `dialFromConfig` 生成生效配置                                                             |
| 解析       | `src/plugins/resolve.ts`                                      | `resolveAmbient` / `resolveDial` 决定当前真正生效的插件配置（已合并用户设置）                                                                                                                |
| 排他与信任 | `src/plugins/toggle.ts` / `trust.ts`                          | `pluginTogglePatch` 在启用某插件时关闭同类型的其它插件；`needsTrust` / `isExecutable` 判断是否需要信任警告与 `CODE` 徽标                                                                     |
| 图标       | `src/plugins/icons.ts`                                        | `pluginIcon(name)` 把清单里的图标名映射到内置图标集，未知名称回退 `settings`                                                                                                                 |
| 运行时     | `src/plugins/usePluginRuntime.ts`                             | 把生效配置应用到 Web Audio（环境音）和 CSS 变量（拨盘配色），由 `App.tsx` 挂载一次                                                                                                           |
| 可执行宿主 | `src/components/plugins/PluginHost.tsx` + `src/plugins/host/` | 运行 JS Worker、转发事件、服务 RPC、按信任 / 启用状态启动与终止 Worker                                                                                                                       |
| 对话框     | `src/components/plugins/`                                     | `PluginSettingsModal`（通用设置对话框）、`PluginSettingControl`（七种控件）与 `TrustPluginDialog`（信任警告）                                                                                |
| 视图       | `src/views/PluginsView.tsx`                                   | 渲染内置/已安装分组、开关、齿轮按钮、`CODE` 徽标与「开发者」分组                                                                                                                             |
| 番茄视图   | `src/components/timer/TomatoFace.tsx` + `tomato.ts`           | 内置番茄的 canvas 渲染、拖动/弹簧形变、双击重生与 +/-/0 缩放；`Dial` 的 tomato 模式用它替代数字 readout，保留进度环                                                                          |

内置番茄没有设置 schema，只提供插件开关；`TimerView` 直接读取
`settings.plugins['orbit.tomato']`，把参数传给 `Dial` 的 `tomato` 模式；该模式保留
进度环、彗星与分段标签，只把中央数字 readout 换成 `TomatoFace`。几何与交互参数
来自独立实现 `src/components/timer/tomato.ts`，由纯函数单测覆盖。

内置白噪音的具体设置：

| 设置     | 类型     | 规则 / 默认值                                                               |
| -------- | -------- | --------------------------------------------------------------------------- |
| `noise`  | `select` | `white` / `pink` / `brown`，默认 `white`；选项文字来自 i18n `noise.*`       |
| `volume` | `number` | `min 0` / `max 100` / `step 5` / `default 40`；运行时按 `volume / 100` 使用 |

新增一个**同类型**内置插件的步骤：

1. 在 `src/lib/constants.ts` 定义插件 `id`；
2. 在 `src/plugins/builtin.ts` 定义回退配置（`ambient` 或 `dial` 数据）与可选的
   `PluginSetting[]` schema（类型与规则见 3.4）；
3. 在 `src/plugins/catalog.ts` 里构造 `PluginDefinition` 并加入
   `buildPluginCatalog`（注意 `builtin: true` 与图标）；`select` 选项文字要用 `t()`
   翻译，语言键加到 `src/i18n/zh.ts` / `en.ts`（zh 是键的来源）；
4. 如果声明了设置项，确认 `src/plugins/config.ts` 的合并逻辑与
   `resolve.ts` / `usePluginRuntime.ts` 会读取这些 key（只有第 9 节的契约 key 才会
   产生效果）；
5. 在 `src/plugins/resolve.test.ts` / `toggle.test.ts` / `config.test.ts` 补充测试；
6. 检查 `docs/DESIGN.md` 的拨盘变量表与 `docs/PLUGINS.md` 第 9 节的运行时契约是否
   仍准确（如果新增了新的 CSS 变量或设置 key）。

新增一种**新的插件类型**需要同时修改 `src/types/contract.ts`、Rust 的
`plugins.rs` 枚举与校验、以及前端 `resolve.ts` / `usePluginRuntime.ts`，属于跨层
改动，请先开 issue 讨论。可执行插件不新增 `kind`：它们复用现有类型的声明式效果，
代码副作用由 `code` 自行决定。

## 13. 示例

仓库提供五个可直接复制的示例（与 Rust 校验器、设置 schema 保持一致）：

| 示例                                                                      | 类型                | 说明                                                                                                                                    |
| ------------------------------------------------------------------------- | ------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| [`examples/plugins/rain-noise`](../examples/plugins/rain-noise)           | `ambient`，纯声明式 | 粉红噪音、音量 0.4；声明 `noise` 音色与 `volume` 音量两个设置项，不需要信任                                                             |
| [`examples/plugins/neon-dial`](../examples/plugins/neon-dial)             | `dial`，纯声明式    | 霓虹配色拨盘；把五个颜色都声明为 `color` 设置项，不需要信任                                                                             |
| [`examples/plugins/focus-quote`](../examples/plugins/focus-quote)         | `utility` + 代码    | JavaScript 可执行示例：专注完成后用 Toast 显示鼓励语，并用私有存储累计次数；声明 `text` / `dropdown` / `image` 设置项，首次启用需要信任 |
| [`examples/plugins/camera-snapshot`](../examples/plugins/camera-snapshot) | `utility` + 代码    | Python 可执行示例：按可调间隔（10–3600 秒，默认 60）心跳调用摄像头，JPEG 保存到插件隔离目录（最近 500 张），需要 Python 3 + OpenCV      |
| [`examples/plugins/celebration`](../examples/plugins/celebration)         | `utility` + 代码    | JavaScript 可执行示例：在 `session.completed` 时请求桌面悬浮层庆祝，`dropdown` 选择随机或 14 种固定动画；首次启用需要信任               |

安装方式见 [`examples/plugins/README.md`](../examples/plugins/README.md)。在
Windows PowerShell 中复制并重启应用：

```powershell
$target = Join-Path $env:APPDATA 'com.orbit.pomodoro\plugins'
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -Recurse examples\plugins\rain-noise $target
Copy-Item -Recurse examples\plugins\neon-dial $target
Copy-Item -Recurse examples\plugins\focus-quote $target
Copy-Item -Recurse examples\plugins\camera-snapshot $target
Copy-Item -Recurse examples\plugins\celebration $target
# 重启 Orbit → 插件页启用；Focus quote / Celebration 第一次启用会弹出信任警告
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

安装后在「插件」页启用；声明了设置项的插件行会出现齿轮按钮。`Focus quote` 第一次
启用会走信任流程（见第 2 节），启用后每完成一个专注段会弹一条带计数的鼓励 Toast；
它的私有计数器保存在 `<配置目录>/plugin-data/example.focus-quote/storage.json`。
`Celebration` 会在完成整个计划时播放桌面悬浮层彩带；不想要动画时停用它即可。

## 14. 疑难排查

| 现象                                | 可能原因                                                                            | 处理                                                                                      |
| ----------------------------------- | ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| 插件没有出现在「已安装」里          | 文件夹嵌套过深（不是一级子目录）                                                    | 只放 `plugins/<任意名>/plugin.json`                                                       |
| 同上                                | 清单不是合法 JSON，或字段不合法                                                     | 查看 `Orbit.log`（`<数据目录>/logs/Orbit.log`）中的警告                                   |
| 同上                                | 清单超过 64 KiB，或 `plugin.json` 是符号链接                                        | 缩小清单 / 使用普通文件                                                                   |
| 同上                                | 安装后没有重启应用                                                                  | 重启 Orbit 后重新进入插件页                                                               |
| 同上                                | 插件数量超过 64 个                                                                  | 只保留需要的插件                                                                          |
| 插件出现了但开关后没效果            | 同类型已有别的插件启用，被自动关闭                                                  | 检查同类型其它插件的开关状态                                                              |
| 可执行插件启用时没有弹出信任警告    | 该 id 之前已被信任，或插件是纯声明式 / 内置                                         | 想重新确认时先按第 2 节撤销信任；纯声明式插件本来就不会执行代码                           |
| 插件启用后没有任何 Toast / 行为     | `hooks` 未包含对应事件；JS 插件没有 `orbit.on` 注册；脚本进程派生失败               | 检查清单 `hooks`、Worker 控制台 / `Orbit.log`；脚本需有可执行权限或可用 `interpreter`     |
| JS 插件报错（每个会话最多一条提示） | 插件代码抛错、RPC 参数非法、存储超限                                                | 让插件捕获错误；查看 `Orbit.log`；修复后重启应用                                          |
| 请求庆祝后没有动画                  | 预设 id 非法、插件未启用 / 未信任、`hooks` 没有 `session.completed`，或窗口在托盘中 | 检查 `Orbit.log` 与插件设置；`orbit.celebration` 的 Promise 会以错误拒绝无效 id           |
| 脚本插件运行很久后被结束            | 单次事件最长 15 秒                                                                  | 把工作拆到自己的进程 / 文件，或改用 JS（长期 Worker）                                     |
| 脚本的输出看不到                    | stdout / stderr 被丢弃                                                              | 把结果写入 `ORBIT_PLUGIN_DATA` 或自己的数据目录；调试时用日志文件                         |
| 设置对话框里改了值没效果            | 插件未启用 / 设置 key 不是运行时契约使用的 key / 插件代码没有读取                   | 启用插件；`ambient` 用 `noise` / `volume`，`dial` 用五个颜色 key（第 9 节）；代码读取 key |
| 设置值改了又变回默认                | 值不符合 schema（未知选项、非法颜色、数字越界、文本超长）                           | 按 3.4 的规则修正；非法值会被回退 / 裁剪，而不是报错                                      |
| 图片设置看不到图片                  | 图片不在插件文件夹、是符号链接、格式不支持或超过 64 KiB                             | 使用 `png` / `jpg` / `jpeg` / `webp` / `svg`，相对路径放在插件文件夹内，≤ 64 KiB          |
| 拨盘配色没变化                      | 启用了 `ambient` 而不是 `dial`，或配色字段非法                                      | 确认 `kind`、颜色格式与开关状态                                                           |
| 「打开插件目录」失败                | 无法创建目录或被系统策略拦截                                                        | 手动创建上面第 1 节中的路径                                                               |
| 修改清单 / 代码后没有生效           | 清单只在启动时扫描                                                                  | 重启 Orbit                                                                                |

日志文件位置见「用户指南」的数据位置章节。可执行插件的额外排查建议：

- 确认插件行有 `CODE` 徽标、开关已打开且信任已记录；
- 查看 `Orbit.log` 中 `plugin runtime reloaded`、`failed to spawn executable`、
  `ran longer than`、`plugin worker` 等关键字；
- 用 `plugin-data/<id>/` 下自己的日志文件观察脚本实际收到的 `ORBIT_EVENT` 与载荷；
- JS 插件的错误也可以在开发者工具（右键 → 检查）的 Console 中看到 `[plugin:<id>]`
  前缀的日志。

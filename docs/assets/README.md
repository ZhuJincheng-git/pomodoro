# 截图说明

`docs/assets/` 存放 README 与文档引用的界面截图。截图可以手动截取，也可以用仓库里的
两个脚本生成（推荐），仓库中不需要提交其他设计源文件。

## 需要的文件

| 文件                             | 内容                                                                                           | 建议主题        | 卡片尺寸（逻辑像素） |
| -------------------------------- | ---------------------------------------------------------------------------------------------- | --------------- | -------------------- |
| `screenshot-timer.png`           | 计时器主视图，正在运行的专注时段，显示进度环、剩余时间与右侧时段列表                           | 浅色 `sunrise`  | 860 × 680            |
| `screenshot-settings.png`        | 设置页（时长 / 统计 / 数据 / 行为 / 外观），时长与外观使用下拉框                               | 深色 `midnight` | 860 × 680            |
| `screenshot-history.png`         | 历史页，含汇总数字、最近 7 天图表和最近记录列表（需要有演示数据）                              | 冷灰 `graphite` | 860 × 680            |
| `screenshot-plugins.png`         | 插件页，显示内置白噪音与番茄、已安装插件（可含示例插件与 `CODE` 徽标）与开发者分组             | 浅色 `sunrise`  | 860 × 680            |
| `screenshot-plugin-settings.png` | 插件页 + 打开 `focus-quote`（可执行示例）的设置对话框，展示 `text` / `dropdown` / `image` 控件 | 浅色 `sunrise`  | 860 × 680            |
| `screenshot-trust-dialog.png`    | 启用带 `code` 块的第三方插件时的安全警告：警告图标、风险说明、取消 / 仍要启用                  | 浅色 `sunrise`  | 860 × 680            |
| `screenshot-celebration.png`     | 庆祝动画：插件完成后在桌面透明悬浮层播放 canvas-confetti 彩带（示例 `celebration`）            | 浅色 `sunrise`  | 1280 × 720           |
| `screenshot-tomato.png`          | 普通计时页开启内置番茄插件：保留进度环，中央倒计时数字换成可互动番茄                           | 浅色 `sunrise`  | 860 × 680            |
| `screenshot-mini.png`            | 迷你视图，220 × 88 小窗，建议放在桌面背景或其他窗口之上以体现置顶                              | 深色 `midnight` | 220 × 88             |

`README.md` 与 `README.zh-CN.md` 的截图区引用以上全部九张（`screenshot-mini.png` 与
`screenshot-tomato.png` 单列，插件设置与信任警告两列并排）；`screenshot-plugin-settings.png` 与 `screenshot-trust-dialog.png`
同时被 [`../PLUGINS.md`](../PLUGINS.md) 与 [`../USER-GUIDE.md`](../USER-GUIDE.md)
引用。

当前仓库已包含全部九个文件：`screenshot-timer.png`、`screenshot-settings.png`、
`screenshot-history.png`、`screenshot-plugins.png`、`screenshot-plugin-settings.png`、
`screenshot-trust-dialog.png`、`screenshot-celebration.png`、`screenshot-mini.png`、
`screenshot-tomato.png`。**现有截图统一为浅色
`sunrise` 主题**；规范上建议至少保留一张浅色与一张深色主题的截图以便对比三套主题，
重新生成时可按上表的“建议主题”补齐深色 / 冷灰版本，并同步更新两份 README 的图注。

> 截图文件由维护者在发布前生成并放入本目录；新增或替换截图时请同步更新本文档的
> 表格与展示宽度建议。

## 用脚本生成（推荐）

应用必须正在运行且窗口可见。脚本分两步：

```powershell
# 1. 截取窗口卡片区域
#    普通窗口：888 x 708，透明边距 Gutter = 14
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-timer.png
#    迷你窗口：240 x 108，透明边距 Gutter = 10
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-mini.png -LogicalWidth 240 -LogicalHeight 108 -Gutter 10
#    插件设置对话框是主窗口的一部分：安装 focus-quote 并打开其设置对话框后按普通窗口截取
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-plugin-settings.png
#    信任警告同样是主窗口的一部分：启用 focus-quote 时在警告弹出后截取
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-trust-dialog.png
#    普通视图（设置页等）同样按 888 x 708 窗口截取
./scripts/capture-screenshot.ps1 -Output docs/assets/raw-settings.png

# 2. 圆角遮罩 + 参考投影 + 主题渐变背景；--dark 使用深色背景，--mini 用于迷你卡片
python scripts/compose-screenshot.py docs/assets/raw-timer.png docs/assets/screenshot-timer.png
python scripts/compose-screenshot.py docs/assets/raw-settings.png docs/assets/screenshot-settings.png --dark
python scripts/compose-screenshot.py docs/assets/raw-plugin-settings.png docs/assets/screenshot-plugin-settings.png
python scripts/compose-screenshot.py docs/assets/raw-trust-dialog.png docs/assets/screenshot-trust-dialog.png
python scripts/compose-screenshot.py docs/assets/raw-mini.png docs/assets/screenshot-mini.png --mini --dark

# 可选：下采样到适合 GitHub 显示的宽度
python scripts/compose-screenshot.py docs/assets/raw-timer.png docs/assets/screenshot-timer.png --output-width 860
```

说明：

- `capture-screenshot.ps1` 会按窗口 DPI 截取卡片本身，自动去掉四周的透明边距；
  它需要应用窗口可见（截图前会 `SW_RESTORE` 并置于前台），不能截取隐藏到托盘的窗口；
- `compose-screenshot.py` 会为卡片加 26px（普通）/ 20px（迷你）圆角、投影和渐变背景，
  所以**成品尺寸比卡片大**（四周各留 56px 背景 + 阴影空间）；`--output-width` 用于
  下采样；
- 中间产物 `raw-*.png` 不要提交，合成完成后删除即可；
- 生成脚本同样需要 Python + Pillow（见开发指南）。

## 截取建议

1. **用演示数据**：历史页与计时器请保留几条演示记录，不要使用全空状态；插件页
   同时安装 `examples/plugins/` 中的 rain-noise、neon-dial 与 focus-quote 以展示
   第三方插件行与 `CODE` 徽标；插件设置对话框截图建议打开 `focus-quote`（`text` /
   `dropdown` / `image` 三种控件）或内置白噪音（音色 + 音量）、`neon-dial`（五个
   颜色）的设置对话框；
2. **信任警告截图**：先删除/撤销 focus-quote 的信任（编辑 `settings.json` 的
   `trustedPlugins`），再启用它，在「启用可执行插件？」对话框弹出时截取；
3. **主题分配**：按上表的主题建议截取，两份 README 即可同时展示浅色、深色与冷灰三种
   观感；插件页、插件设置与信任警告截图沿用浅色 `sunrise`，便于对照；
4. **HiDPI**：在 200% 缩放的显示器上截取会得到更高分辨率的原图，`--output-width`
   可再下采样，清晰度更好；
5. **内置番茄截图**：在 设置 → 数据 前先启用内置番茄插件，再截取普通计时页；
   截图里不应出现倒计时（这是插件的预期效果）；
6. **格式**：PNG；不要手工加圆角或外阴影（合成脚本会处理），不要压缩到出现色带；
7. **不要提交个人信息**：截图中不要出现真实姓名、系统用户名、通知内容等。

## 在文档中的引用方式

两份 README 与各文档统一使用**相对路径**引用，例如：

```markdown
![Orbit 计时器界面（浅色主题）](docs/assets/screenshot-timer.png)
```

`docs/` 下的文档相对自己的位置引用：

```markdown
![Orbit 历史界面](assets/screenshot-history.png)
```

## 建议展示宽度

| 位置                                                         | 建议显示宽度            | 说明                                                      |
| ------------------------------------------------------------ | ----------------------- | --------------------------------------------------------- |
| README 顶部主截图 `screenshot-timer.png`（两份 README 共用） | 860 px（或容器全宽）    | 单张展示，保持 860:680 比例                               |
| README 其余截图                                              | 每张约 420 px，两列并排 | 两列并排，迷你视图单列；行内可用 `<img width="420">` 控制 |
| `docs/USER-GUIDE.md` 中的截图                                | 640–860 px              | 单列展示                                                  |
| 插件页截图                                                   | 640–860 px              | 与普通视图相同宽度                                        |
| 插件设置对话框截图                                           | 640–860 px              | 与普通视图相同宽度；文档内单列展示                        |
| 信任警告截图                                                 | 640–860 px              | 与普通视图相同宽度；文档内单列展示                        |
| 迷你视图截图                                                 | 220–440 px              | 不要放大到与普通视图相同宽度                              |

`docs/assets/*.png` 已在 `.prettierignore` 中排除，不会被 Prettier 处理。

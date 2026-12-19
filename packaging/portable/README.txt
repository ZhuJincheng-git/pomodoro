Orbit {{VERSION}} — 便携版 / Portable
=====================================

这是 Orbit 的免安装、便携版本。解压后直接运行 pomodoro.exe，所有用户文件都保存在
本文件夹的 data\ 目录中：

  data\settings.json      界面设置、插件开关与信任状态
  data\sessions.json      历史记录（数据统计开启时）
  data\plugins\           第三方插件（已附带 Camera snapshot 与 Celebration 示例）
  data\plugin-data\       插件私有数据
  data\logs\Orbit.log     运行日志

移动整个文件夹即可把 Orbit 和全部用户数据一起迁移（建议先退出 Orbit）。
请不要删除 orbit.portable：这个标记文件让 Orbit 进入便携模式；删除后会退回系统
默认数据目录（Windows: %APPDATA%\com.orbit.pomodoro）。

更新绿色版
----------
1. 托盘 → 退出 Orbit，确认任务管理器里没有 pomodoro.exe。
2. 先备份整个 data\ 文件夹（最保险是整个程序文件夹）。
3. 解压新版压缩包到临时目录，只把新版 pomodoro.exe 复制到本文件夹覆盖旧文件。
4. 保留本文件夹里的 orbit.portable 和 data\ 不要删除或覆盖；启动后设置、历史、
   插件、插件数据与信任状态都会保留。

不要直接把新版压缩包整包解压覆盖旧目录：新包里的 orbit.portable 是空标记，会覆盖
自定义数据目录指针；data\plugins 里的示例插件也可能覆盖你修改过的版本。
如果想换到新文件夹：把旧文件夹的 data\ 和 orbit.portable 复制到新文件夹后再启动。

自定义数据目录
--------------
启动后可在 设置 → 数据 → 数据目录 中把数据改到别的绝对路径；确认后 Orbit 会复制
数据并重启。该路径以绝对路径记录在 orbit.portable 中，移动便携文件夹后不会自动
更新；移动前请先在设置里「恢复便携目录」。也可以直接在 设置 → 数据 中查看当前
目录并打开它。

许可证
------
Orbit 以 GNU 通用公共许可证第 3 版（GPL-3.0-only）发布，
Copyright (c) 2026 Orbit Contributors。
完整许可证文本见同目录的 LICENSE；源代码见项目仓库。

注意
----
- 需要 WebView2 Runtime（Windows 11 自带；Windows 10 通常已随 Edge 安装）。
- 不会创建桌面快捷方式，也不会自动开机自启；Windows 系统通知需要时会在开始菜单
  创建一个带 Orbit 应用标识的快捷方式（用于系统 toast），无需手动操作。
- 产物未做代码签名，Windows 首次运行可能显示 SmartScreen 提示。
- 文件管理器中的图标缓存可能延迟更新；重新登录或重启资源管理器即可刷新。

English
-------
This is the portable build of Orbit. Run pomodoro.exe directly; all user files
live in the data\ folder next to it (settings, history, plugins, plugin data and
logs). Move the whole folder to move Orbit and its data. Keep orbit.portable in
place — it enables portable mode. The bundled example plugins are disabled by
default. A custom absolute data folder can be chosen in Settings → Data → Data
folder; that path is absolute, so reset to the portable folder before moving the
folder again.

Updating a portable copy: quit Orbit, back up data\, then replace only
pomodoro.exe with the new version. Keep orbit.portable and data\ in place. Do not
extract the new archive over the old folder: its empty orbit.portable would drop
a custom data-directory pointer, and data\plugins examples could overwrite yours.
To move to a new folder, copy data\ and orbit.portable into it before launching.

License: GNU General Public License v3.0 (GPL-3.0-only), Copyright (c) 2026
Orbit Contributors. The full license text is in LICENSE next to pomodoro.exe.
Source code is available in the project repository.

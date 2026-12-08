# Session celebration

An **external JavaScript** Orbit plugin that celebrates the moment you finish the
last pomodoro of a plan: Orbit smoothly expands the app to fullscreen for a few
seconds, plays a canvas-confetti animation, then restores the window layout you
were using (normal, mini or fullscreen).

- Hook: `session.completed` (the last segment of the planned session).
- Preview: changing the effect in the gear dialog immediately plays that effect in
  a transparent click-through overlay over the current monitor; the main window keeps
  its normal size and position.
- Setting **庆祝动画** (`effect`): `random` by default. Random picks one of the
  14 effects from the
  [canvas-confetti demo library](https://mofeiss.github.io/background-effects/libs/canvas-confetti/index.html)
  every time; choose a specific entry to always play the same effect.
- API used: `orbit.celebration(preset)` for the real reminder and
  `orbit.previewCelebration(preset)` for the settings preview.

Effects: 爆炸式彩带, 彩带雨, 烟花爆炸, 彩虹庆祝, 金币喷洒, 黑客矩阵,
宇宙虫洞, 龙息火焰, 量子爆炸, 星系漩涡, 糖果雨, 雷电风暴, 极光舞蹈, 像素爆炸.

## Install

1. Copy this folder into the Orbit plugin directory (default Windows:
   `%APPDATA%\com.orbit.pomodoro\plugins\celebration\`; portable: `data/plugins/`).
   Use Plugins → Developers → Open plugin folder to find the active data folder.
2. Restart Orbit.
3. Enable **Session celebration** in Plugins and confirm the security prompt
   (it is executable JavaScript, so Orbit shows the CODE badge).
4. Open its gear dialog to pick a fixed celebration animation or keep 随机;
   selecting a different effect previews it right away.

The celebration never takes clicks, reads the screen, keyboard or clipboard; it
only draws confetti inside the Orbit window and restores the previous window
layout afterwards.

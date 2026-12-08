## 概述

<!-- 简要说明这个 PR 做了什么、为什么这样做。 -->

## 关联 issue

<!-- 例如：Closes #123 -->

## 变更类型

- [ ] Bug 修复（不改变既有行为，仅修正错误）
- [ ] 新功能
- [ ] 重构 / 性能优化（不改变外部行为）
- [ ] 构建 / 工程化 / CI
- [ ] 文档
- [ ] 破坏性变更（请在下方说明迁移方式）

## 验证

<!-- 贴出 `pnpm gate` 的最后几行输出（或说明跳过了哪一侧及原因），不要只写“测试通过”。 -->

- [ ] 在仓库根目录运行 `pnpm gate` 并通过（Prettier / tsc / ESLint / Vitest /
      Vite build / cargo fmt / clippy / test）
- [ ] 只改了前端时使用了 `pnpm gate -SkipRust`，或只改了 Rust 时使用了
      `pnpm gate -SkipFrontend`（请在下方说明）
- [ ] 手动运行 `pnpm tauri:dev` 并验证了改动的界面/行为（文档-only PR 可跳过）

<details>
<summary>单独运行各步骤（排查 CI 或按平台手动执行时使用）</summary>

```powershell
pnpm format:check
pnpm typecheck
pnpm lint
pnpm test
pnpm build

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

</details>

## 检查清单

- [ ] 修改了用户可见文案时，`src/i18n/zh.ts` 与 `src/i18n/en.ts` 同步更新
- [ ] 修改了设置项或 IPC 时，`src/types/contract.ts` 与 `src-tauri/src/` 同步更新
- [ ] 新增设置项在 Rust 侧做了校验/裁剪，并写入 `docs/USER-GUIDE.md` 的设置表
- [ ] 修改插件格式/设置 schema/`code` 校验时，同步更新了 `docs/PLUGINS.md`、`examples/plugins/` 与相关测试
- [ ] 插件设置仍只使用 `select` / `dropdown` / `number` / `toggle` / `text` / `color` / `image` 七种声明式类型，合法值在 Rust 侧校验，没有引入表达式、任意 CSS 或可执行的自定义控件
- [ ] 插件私有存储保持按插件 id 隔离，并保留容量上限（单值 ≤ 64 KiB、单文档 ≤ 256 KiB）与原子写入
- [ ] 没有新增网络请求、遥测或后台常驻服务
- [ ] 新增依赖已说明必要性，且版本与 `pnpm-lock.yaml` / `Cargo.lock` 一致
- [ ] 界面改动附截图（浅色与深色主题各一张更佳）
- [ ] 相关文档（README / docs/）已更新

## 插件安全清单（改动插件系统或可执行插件时必填）

- [ ] 没有在不经过信任提示的情况下执行第三方插件代码；`trustedPlugins` 只能由信任对话框写入，Rust 运行时仍校验「已启用 + 已信任 + 有代码」
- [ ] 新增/修改的 `code` 校验覆盖：相对路径（无 `..` / 绝对路径 / 盘符）、拒绝符号链接、JS ≤ 256 KiB 且为 UTF-8、`interpreter` 为 PATH 命令名、`args` / `hooks` / `heartbeat` 范围
- [ ] JS 沙箱仍只暴露 `orbit` 白名单 API（无 DOM / 无 Tauri IPC / 无应用 store），宿主对 RPC 二次校验并绑定插件 id；CSP 的 `worker-src` 没有放宽到远程源
- [ ] `executable` 插件仍以当前用户权限、插件文件夹工作目录、stdout/stderr 丢弃、15 秒超时运行，`ORBIT_*` 环境变量契约未破坏
- [ ] 插件代码入口 / 图片读取没有引入路径穿越或符号链接绕过
- [ ] 已手动验证信任警告、`CODE` 徽标、事件/心跳投递与私有存储（步骤见 `docs/DEVELOPMENT.md` 第 7 节）
- [ ] 涉及安全边界的变化已同步更新 `SECURITY.md` 与 `docs/PLUGINS.md`

## 破坏性变更 / 迁移说明

<!-- 如果没有可以写“无”。 -->

## 其他说明

<!-- 任何需要 reviewer 特别注意的地方。 -->

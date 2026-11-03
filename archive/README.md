# 归档区：旧版 trellis-card（Tauri + 原生 JS）

**仅作参考，不再维护，不参与新项目构建。**

新项目在 [`../trellis-card-flutter/`](../trellis-card-flutter/)，与这里没有任何代码复用。

## 这里有什么

| 路径 | 原用途 |
|---|---|
| `src/` | 原生 JS + CSS 前端（index.html / app.js / 四份样式变体） |
| `src-tauri/` | Tauri v2 Rust 后端（扫描、WSL、配置、窗口） |
| `scripts/` | 图标与截图生成脚本 |
| `docs/` | 旧版截图与 WSL 支持说明 |
| `package.json` / `package-lock.json` / `tailwind.config.js` | 旧版构建配置 |
| `README-legacy.md` | 旧版项目说明原文 |
| `.github-workflows/release.yml` | 旧版三平台发布流水线 |

## 用途边界

- 可以读，用来对照旧实现的行为与坑。
- 不要从这里复制代码进新项目——新项目是完全重构。
- `node_modules/` 与 `src-tauri/target/` 是旧构建产物（target 约 7.6 GB），确认不再需要后可整体删除以回收磁盘。

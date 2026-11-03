# trellis-card

本仓现在是一个两级结构：

- **[`trellis-card-flutter/`](trellis-card-flutter/)** — 新项目。完全重构，不沿用任何旧代码，同时适配 Trellis 与 mini-trellis 两种生态。
- **[`archive/`](archive/)** — 旧版 Tauri + 原生 JS 实现。只作参考，不再维护。

## 新项目一句话

把 `.trellis` 目录当外部数据源，**只提出结构化事实与指针、不替 AI 总结**。一台机器一个中控，让全机每个 AI 会话用最少的 token 拿到它真正需要的上下文。

设计决议见 [`trellis-card-flutter/DESIGN.md`](trellis-card-flutter/DESIGN.md)。

## 两种被观察生态

| | Trellis | mini-trellis |
|---|---|---|
| 定位 | 有阶段门禁的完整工作流 | 轻量项目记忆层，不驱动任务 |
| 目录 | `.trellis/tasks/` + `spec/` + `workspace/` | `.trellis/spec/` + `research/` + `workspace/` |
| 入口 | `task.py` / `get_context.py` / `trellis` | `mini-trellis mem` / `mini-trellis init` |
| 适配方式 | 适配器 | 适配器 |

新项目定义一层通用的「项目记忆 / 任务」协议，两边各一个适配器；接第三种生态只加适配器，不动核心。

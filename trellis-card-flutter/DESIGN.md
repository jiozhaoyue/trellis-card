# trellis-card-flutter 设计决议

> 2026-10-27，经 10 轮共 41 个设计问答定案；同日追加决议：脱离原项目、完全重构、双生态适配。
> 本文只记录决议与任务拆分，不含任何时间估算。

## 0. 一句话

把 `.trellis` 当外部数据源，**只提出结构化事实与指针、不替 AI 总结**；一台机器一个中控，让全机每个 AI 会话用最少的 token 拿到它真正需要的上下文。

## 1. 项目边界

| 项 | 决议 |
|---|---|
| 项目名 | `trellis-card-flutter` |
| 位置 | 本仓的 `trellis-card-flutter/` 目录 |
| 旧代码 | 全部移到 `archive/`，只作参考，**零复用** |
| 代码来源 | 完全重构，不引入旧版任何文件 |
| 旧仓身份 | 原 `trellis-card` 的 Tauri + 原生 JS 实现退役 |

## 2. 双生态适配

被观察对象有两种形态，共用 `.trellis/` 但结构不同：

| | Trellis | mini-trellis |
|---|---|---|
| 定位 | 有阶段门禁的完整工作流 | 轻量项目记忆层，明确不驱动任务 |
| 关键目录 | `.trellis/tasks/`、`spec/`、`workspace/` | `.trellis/spec/`、`research/`、`workspace/` |
| 采集入口 | `task.py`、`get_context.py`、全局 `trellis` | `mini-trellis mem` / `init` / `doctor`，以及直接读 Markdown |
| 许可证 | 上游自有 | AGPL-3.0 |

**适配模型：通用协议 + 双适配器。**

- 核心只认一套统一实体：`Workspace`（机器）→ `Project`（仓）→ `WorkItem`（任务，可选）→ `MemoryArtifact`（spec / research / workspace 条目）→ `Observation`（状态计数与异常）。
- `Project.ecosystem` 取值 `trellis` / `mini-trellis` / `both`。
- 每种生态一个适配器，负责把各自目录与 CLI 输出映射到统一实体。
- 接入第三种生态只加适配器，不改核心与契约。

**识别规则（可叠加）：**

1. 存在 `.trellis/tasks/` → 挂 Trellis 适配器。
2. 存在 `.trellis/research/` 或 `AGENTS.md` 含 mini-trellis 标记 → 挂 mini-trellis 适配器。
3. 两者都命中 → `both`，两套适配器同时挂载，输出合并。
4. 只有 `.trellis/spec/` → 视为 mini-trellis（保守判定），并在 UI 标注低置信度。

## 3. 定位

| 维度 | 决议 |
|---|---|
| 产品形态 | 平台化四合一：观察台 + 提取器 + 中控 + 模板分发 |
| 首要消费者 | 你本人 + AI 会话，两者并重 |
| 与上游关系 | **契约层**：定义独立的观察协议，三方按契约对接 |
| 核心资产 | 提取契约；UI 与写操作都是它的消费端 |
| 首要交付面 | 提取契约先行 |
| 全机单位 | 一台机器（含本机 WSL 发行版） |
| 提出边界 | 指针 + 结构化事实；不含任何转述与判断 |

## 4. 观察契约

- 载体：JSON Schema 为唯一权威 + Markdown 文档解释设计意图与示例。
- 粒度：三层嵌套 `machine → project → work item / artifact`，AI 按需逐层下钻。
- 演进：核心字段（身份/状态/时间/指针）冻结，扩展字段自由添加。
- 指针：`路径 + 语义锚点`（如 `.../prd.md#Acceptance-Criteria`）。
- 指针稳定性：同时存稳定 ID 与当前路径；重命名/归档后重新解析并标记旧指针失效，不静默指向错误文件。
- 产物归属：中控自己的 SQLite 库 + 按需导出；**不写入任何被观察的 `.trellis` 仓**。
- 生命周期：持久化 + 版本化快照（带时间戳与内容哈希），可回溯。

## 5. 省 token 机制

四项并用：

1. **分层下钻** — 默认只投当前层。
2. **指针化** — 给地址不给正文，AI 需要时再取。
3. **预算封顶** — 分层预算：machine ≈ 500、project ≈ 1500、work item ≈ 800 token；超限自动降级为纯指针。
4. **快照缓存复用** — 同仓同快照不重复计算、不重复投放。

触发时机：会话开始只自动投 `machine` 层（项目列表 + 异常计数），其余按需。

精华判定权：**中控只给候选（PRD 占位、未归档、空规范、缺 research、依赖断链等），排序与取舍归 AI。**

## 6. 数据与索引

| 项 | 决议 |
|---|---|
| 存储 | SQLite 单文件 |
| 仓身份 | 规范化路径 ID（大小写不敏感、解析 Junction、去尾斜杠） |
| 识别门槛 | 对应生态的 CLI 可识别为准（Trellis→`trellis`，mini-trellis→`mini-trellis doctor`） |
| 镜像目录 | 解析 Junction/符号链接后按真实路径去重，并在 UI 标注镜像数量 |
| 采集分工 | CLI 为主，中控只做跨仓聚合；CLI 缺失的能力才直读文件 |
| 复用对象 | `task.py list --json` / `current`、`get_context.py --json`、`mini-trellis mem` |

## 7. 界面

- 形态：**完整仪表盘**，放弃旧版灵动岛 + 单卡结构。
- 全机总览：三层可折叠视图（盘/目录 → 仓 → 任务或记忆条目），默认只展开异常项。
- 信息密度：**卡片网格**。
- 样式：旧版四份样式文件不继承，统一设计 token 系统。

## 8. 技术栈与工具链

| 项 | 决议 |
|---|---|
| GUI | Flutter（Dart），不用 WebView |
| 平台 | Windows / macOS / Linux |
| 分层 | `core` Rust crate；GUI、CLI、MCP 三个壳共用 |
| 渲染分工 | Rust 只做扫描/解析/索引/快照；渲染全在 Flutter 层 |
| 硬需求 | 中文 IME、高 DPI、无障碍、启动与帧率预算 |

### 8.1 GUI 数据通道（2026-10-27 追加）

GUI 与 Rust 之间**不走 FFI**，而是以 JSON-RPC over stdio 连接 `tcard-mcp`：

- GUI 是观察契约的又一个客户端，与 AI 会话看到完全相同的事实与指针。
- 不引入 `flutter_rust_bridge` 或手写 C ABI，避免 A1 的 FFI 风险面。
- 代价是每次查询多一次进程内管道往返（毫秒级），换取零桥接维护成本与单一契约。
- 「扫描整机」由 GUI 直接调用 `tcard scan --all`，完成后刷新 machine 层。
- 打包时 `tcard` / `tcard-mcp` 与 GUI 可执行文件放在同一目录；开发时按 `../target/debug` 查找，可用 `TCARD_BIN_DIR` 覆盖。

工具链现状（2026-10-27）：

- Rust 1.98 / Cargo 1.98 已安装。
- **Flutter / Dart 未安装**。安装 Flutter SDK 属于环境级变更，需单独授权；在此之前的开发集中在 `core` / `cli` / `mcp`，不受阻塞。

## 9. 推广与模板

- 全机接入点：**全局 MCP 注册**一次，本机任何 AI 会话、任何项目都能调用。
- 模板更新链路：本仓为真源 + `trellis update` 拉取。
- 存量项目：**零迁移**，只读观察。
- 上游：**不碰**，不提 PR。

## 10. 安全与隐私

| 项 | 决议 |
|---|---|
| 读取边界 | 默认只读元数据；只有 AI 按指针请求时才读正文 |
| 网络 | 完全离线，仅更新检查 |
| 敏感文件 | `.env` / `*.key` / credentials / token 类默认排除，永不读取、不入库、不显示路径 |
| 写操作 | 逐次授权 + 审计日志（时间/目标/理由/结果） |

## 11. 验收

MVP 必含：

- 契约 v0（schema + 文档）+ SQLite 索引 + 全机扫描 + 双适配器
- MCP 四工具 + CLI：分层列表/过滤、单条目事实、按指针取原文、变更/差异查询

成功标准：

- 同样巡检任务，AI 上下文 token 比逐个读文件下降 ≥ 70%
- 首次全机扫描 ≤ 60s，增量 ≤ 5s，扫描时 UI 不掉帧
- 日常巡检不再需要手动打开 task 目录逐个看

先验风险：Flutter + Rust FFI 的中文 IME、高 DPI、启动速度。

## 12. 任务拆分

不含时间估算，只给依赖关系。

### A. 可行性验证

- **A1** Flutter SDK 安装 + Flutter↔Rust FFI 基线：中文 IME、高 DPI、冷启动、帧率。（安装需授权）
- **A2** 全机扫描基准：Windows 固定盘 + WSL 9P，测首扫与增量耗时、CPU 占用。
- **A3** 双生态契约抽样：从真实 Trellis 仓与 mini-trellis 仓各取异构样本，验证统一实体与指针可用性。
- **A4** 选型闸门：A1–A3 对照验收线，决定 Flutter 是否继续。

### B. 契约与核心

- **B1** 抽取 `core` Rust crate（scan / parse / index / snapshot）。
- **B2** 统一协议 v0：`Workspace / Project / WorkItem / MemoryArtifact / Observation` + JSON Schema + 校验器。
- **B3** Trellis 适配器：`task.py` / `get_context.py` 输出映射。
- **B4** mini-trellis 适配器：`spec/research/workspace` 与 `mini-trellis mem` 映射。
- **B5** SQLite schema 与迁移框架。
- **B6** 项目识别与镜像去重（生态判定 + 规范化路径 ID）。
- **B7** 三层提取器 + 分层预算（500 / 1500 / 800）。
- **B8** 版本化快照 + 差异查询。
- **B9** 候选标记器：PRD 占位、未归档、空规范、缺 research、依赖断链。

依赖：A3 → B2；B1 → B3/B4/B5/B6；B2 → B7 → B8/B9。

### C. AI 入口

- **C1** CLI 壳：`list` / `current` / `fact` / `pointer` / `diff`，按生态分发到适配器。
- **C2** MCP server：四个工具。
- **C3** 全局注册安装器（Claude Code / Codex / 其它宿主）。
- **C4** 写授权门禁 + 审计日志。
- **C5** 会话开始自动投放顶层。

依赖：B7/B8 → C1/C2；C2 → C3。

### D. 仪表盘

- **D1** Flutter 工程骨架 + Rust FFI 桥。
- **D2** 设计 token 系统。
- **D3** 三层总览：盘/目录 → 仓 → 任务或记忆条目。
- **D4** 全机卡片网格。
- **D5** 条目详情：结构化事实 + 指针 + 按需正文。
- **D6** 候选/异常视图。
- **D7** 设置：预算、排除规则、授权、镜像策略、生态判定。
- **D8** 无障碍与键盘操作。

依赖：A4 → D1；B5/B7 → D3/D4；D2 → D3–D7。

### E. 分发与模板

- **E1** 三平台 CI 与产物。
- **E2** 更新机制（旧 Tauri updater 已不适用，需 Flutter 侧替代）。
- **E3** 独立 CLI 二进制打包。
- **E4** npm 包。
- **E5** 模板/规则真源 + `trellis update` 接入。
- **E6** 文档：零迁移说明、契约消费指南、双生态差异表。
- **E7** 收尾：确认 `archive/` 不再被任何构建引用。

依赖：C1 → E3/E4；B2 → E5/E6；D2–D7 → E7。

## 13. 待决问题

1. **Flutter 安装授权**：SDK 未装，安装路径与版本渠道未定。
2. **更新机制**：Tauri 已弃用，需定 Flutter 侧方案（自建 updater / 系统包管理器 / 手动）。
3. ~~**Flutter ↔ Rust 桥**：`flutter_rust_bridge` 还是手写 FFI~~ → 已定：JSON-RPC over `tcard-mcp`，见 8.1。
4. **识别门槛性能**：`mini-trellis doctor` / `trellis` 每仓跑一次代价高，需前置轻量判定 + 缓存。
5. **全局 MCP 注册落点**：各宿主配置路径不同，合并与冲突策略未定。
6. **AGPL 边界**：只读 mini-trellis 的目录格式不构成衍生；若将来复用其代码，本项目需按 AGPL-3.0 处理。
7. **旧任务映射**：`.trellis/tasks/` 下 14 个旧任务需与新拆分做映射，合并或关闭。
8. **无障碍验收**：Flutter 桌面端屏幕阅读器支持需给出可测条目。

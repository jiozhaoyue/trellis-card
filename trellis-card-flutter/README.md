# trellis-card-flutter

完全重构的新项目。不沿用旧版任何代码，旧实现见 [`../archive/`](../archive/)。

**一句话**：把 `.trellis` 当外部数据源，只提出结构化事实与指针、不替 AI 总结；一台机器一个中控，让每个 AI 会话用最少 token 拿到真正需要的上下文。

完整设计见 [`DESIGN.md`](DESIGN.md)，观察契约见 [`contract/README.md`](contract/README.md)。

## 当前结构

```
trellis-card-flutter/
├── Cargo.toml                 # Rust workspace
├── contract/                  # 观察契约：JSON Schema + 文档
├── core/                      # 扫描 / 解析 / 索引 / 快照 / 提取 / 差异
│   └── src/adapters/
│       ├── trellis.rs         # Trellis 适配器（tasks + task.json）
│       └── mini_trellis.rs    # mini-trellis 适配器（spec/research/workspace）
├── cli/                       # tcard 命令行
├── mcp/                       # tcard-mcp，JSON-RPC over stdio
└── app/                       # Flutter 桌面 GUI（JSON-RPC 连接 tcard-mcp）
```

## 构建与测试

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p trellis-card-cli -p trellis-card-mcp
```

## CLI

```bash
# 扫描当前目录
tcard scan

# 扫描整机（固定磁盘 + WSL）
tcard scan --all

# 分层查看
tcard list                       # machine 层，约 500 token
tcard list --layer project --project <path>
tcard fact <task-id>             # 单任务事实，约 800 token
tcard pointer trellis:t1:prd --context 20
tcard diff --project <path>
tcard audit
tcard mcp-config --host claude
```

数据库默认位于 `%APPDATA%/trellis-card/observatory.db`（Linux 为 `$XDG_DATA_HOME/trellis-card/`），可用 `--db` 或 `TRELLIS_CARD_DB` 覆盖。

## 安全迁移（Trellis → mini-trellis）

边界：转换语义属于上游 `mini-trellis migrate`，本项目不重写。本项目只补上游没有的部分——影响预览、强制快照、无损回滚、冲突保全、审计与可视化。

```bash
# 只读预览：调用官方 dry-run，展示删除/替换/任务归并
tcard migrate plan --project <path>

# 迁移：先快照，再调用 mini-trellis migrate -y，再 doctor + 重扫 + 校验
tcard migrate apply --project <path> --yes

# 校验快照与当前树
tcard migrate verify --project <path>

# 回滚：三方比对；迁移后改动移入 conflicts，不静默覆盖
tcard migrate revert --project <path> --yes

# 状态
tcard migrate status --project <path>
tcard migrate list
```

- 快照默认落在 `%APPDATA%/trellis-card/migrations/<project-hash>/<migration-id>/`，包含 `manifest.json`、`pre/`、`reports/`、`conflicts/`。
- 快照覆盖 `.trellis/`、`AGENTS.md`，以及被上游改写/覆盖的宿主配置（`inject-*`、`session-start.*`、`session-utils.js`、`settings.json`、`hooks.json`、`config.toml` 等）。
- `apply` 前会重新 dry-run；计划哈希不一致直接拒绝。
- 回滚不重建 mini 侧新知识到 Trellis 任务语义；这部分按设计是必然损失，但文件会被完整保全到 `conflicts/` 或原位保留。
- GUI：项目卡片的「迁移 / 回滚」按钮，以及底栏「批量迁移」；执行前展示删除清单、快照大小与备份位置。
- 2026-11-03 已在 `MNPDB-website` 与 `Linuxdo-fav` 完成 apply + revert 双向试点，详见 `.trellis/tasks/11-03-trellis-to-mini-migration/research/pilot-report.md`。

## MCP 工具

| 工具 | 作用 |
|---|---|
| `tcard_list` | 分层列表：machine / project / item |
| `tcard_fact` | 单任务结构化事实与指针，不含正文 |
| `tcard_pointer` | 按指针取有界原文片段 |
| `tcard_diff` | 最新快照与上一快照（或指定快照）的差异 |
| `tcard_migrate_plan` | 只读预览官方迁移计划 |
| `tcard_migrate_status` / `tcard_migrate_list` | 迁移状态 |
| `tcard_migrate_apply` | 快照后迁移，必须 `confirm: true` |
| `tcard_migrate_revert` | 三方比对回滚，必须 `confirm: true` |
| `tcard_migrate_verify` | 校验快照与当前树 |

注册示例：

```bash
tcard mcp-config --host claude
```

## 已实现的后端能力

- 全机扫描：固定盘、WSL、剪枝、深度限制、Junction 去重与镜像标注
- 增量扫描：目录 mtime 缓存，未变化的空目录整棵跳过
- 双生态识别：Trellis / mini-trellis / both
- SQLite 索引 + 版本化快照 + 差异查询
- 三层提取与分层预算（500 / 1500 / 800），超限裁剪并标记
- 指针解析：路径 + 语义锚点，按窗口读取而非全文
- 异常候选：PRD 占位、已完成未归档、空规范、失效替代引用
- 安全迁移：官方 dry-run 预览、强制快照、迁移/回滚、三方差分、冲突保全、审计
- 迁移可视化：项目卡徽标与迁移/回滚向导、批量串行迁移、失败即停
- 写操作审计日志

## 实测

| 场景 | 结果 |
|---|---|
| `D:/Repo` 首次扫描 | 5397 目录 / 1.55s / 48 个项目 |
| `D:/Repo` 增量扫描 | 67 目录 / 0.31s / 48 个项目 |
| WSL Ubuntu home | 1890 目录 / 6.9s / 0 个项目 |
| machine 层 | 467 / 500 token，保留 5 个异常仓，其余标记 omitted |
| project 层（env-sync，24 任务） | 1326 / 1500 token；该仓原始任务文件 300 个 / 1.67 MB |
| item 层（真实任务） | 277 / 800 token |
| 单元测试 | 21 项全绿；clippy `-D warnings` 零告警 |

## 尚未开始

- 更新机制
- 发布流水线（三平台 CI 已就绪，产物与分发未做）
- GUI 的 Windows 实机截图与 IME/高 DPI 验收

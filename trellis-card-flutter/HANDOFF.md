# 交接文档（2026-11-03）

> 读完本文应能独立接续，不需要翻聊天记录。

## 1. 当前状态

- `mini-trellis 0.3.2` 已全局安装，`mini-trellis doctor` 可执行。
- `trellis-card-flutter` 已具备「Trellis → mini-trellis」安全迁移：预览、强制快照、调用官方 migrate、校验、三方比对回滚、冲突保全、审计、CLI / MCP / GUI。
- 两个试点仓 `MNPDB-website` 与 `Linuxdo-fav` 已完成 apply + revert 验证，随后在 2026-11-03 全量迁移中正式迁移并推送。
- 放量前回归仓 `bar-qd` 已完成 apply + revert：两次 dry-run 哈希一致（上游 0.3.2 未漂移），回滚后 git 0 差异、0 冲突。
- **全量迁移完成（2026-11-03）**：D:/Repo 下 41 个非镜像 Trellis 项目全部迁移并 verify 通过（0 partial / 0 failed）。其中 23 个已提交并推送，6 个无 origin 已提交未推送，8 个无 `.git` 仅迁移，4 个远端仓库已不存在无法推送。
- 本仓 `trellis-card` 未迁移：它是迁移工具与观察器的宿主仓，保留 Trellis 作为测试样本。
- 本次改动已提交；具体提交见 `git log -1`。

## 2. 能力边界（不要做偏）

| 能力 | 归属 |
|---|---|
| Trellis → mini 的转换语义、删除/重写什么 | 上游 `mini-trellis migrate` |
| Trellis 任务生命周期、spec/research/workspace 语义 | 上游 Trellis / mini-trellis |
| 项目发现、跨仓聚合、可视化 | 本项目 |
| 影响预览、强制快照、无损回滚、冲突保全 | 本项目（上游没有） |
| 批量、审计、CLI/MCP/GUI 暴露 | 本项目（上游没有） |

原则：上游已有的能力只编排不重写；上游做不到的安全能力全部由本项目补齐。

## 3. 代码地图

```
trellis-card-flutter/
├── core/src/migrate/
│   ├── mod.rs           # MigrationPlan / Status / Result / VerifyReport
│   ├── command.rs       # 定位并调用 mini-trellis / trellis / git
│   ├── plan.rs          # dry-run 解析、计划哈希、敏感文件判定
│   ├── snapshot.rs      # 快照范围、逐文件复制与哈希
│   ├── manifest.rs      # 清单、状态机、项目锁、迁移目录
│   └── reconcile.rs     # 三方比对、恢复/删除/冲突保全
├── core/src/service.rs  # migrate_plan / apply / revert / verify / status / list
├── core/src/db.rs       # migrations 表、审计
├── cli/src/main.rs      # tcard migrate ...
├── mcp/src/main.rs      # tcard_migrate_* 工具
└── app/lib/
    ├── models.dart              # 迁移模型
    ├── data/mcp_client.dart     # 迁移 MCP 调用与超时
    ├── state/app_state.dart     # 迁移状态、单仓/批量动作
    └── ui/
        ├── migration_dialog.dart  # 迁移/回滚/批量向导
        ├── project_card.dart      # 徽标与入口
        ├── shell.dart             # 批量迁移按钮
        └── settings_view.dart     # mini-trellis 路径覆盖
```

## 4. 使用方式

### CLI

```bash
tcard migrate plan   --project <path>            # 只读预览
tcard migrate apply  --project <path> --yes      # 快照 + 官方 migrate
tcard migrate verify --project <path>            # 校验
tcard migrate revert --project <path> --yes      # 三方比对回滚
tcard migrate status --project <path>
tcard migrate list
```

- `apply` 前会重新 dry-run；`--plan-hash` 不一致直接拒绝。
- `apply` 无 `--yes` 时退出码 2；上游失败时状态 `partial`、退出码 5。
- 项目有未提交改动时拒绝，确认后加 `--allow-dirty`。
- 锁冲突用 `--force-unlock`，默认不抢锁。

### MCP

新增：`tcard_migrate_plan`、`tcard_migrate_status`、`tcard_migrate_list`、`tcard_migrate_apply`、`tcard_migrate_revert`、`tcard_migrate_verify`。写工具必须 `confirm: true`。

### GUI

- 项目卡：迁移徽标；「迁移」/「回滚」按钮。
- 迁移向导：删除/替换/宿主更新清单、快照大小、敏感排除数、确认、结果。
- 回滚向导：状态、备份路径、冲突报告。
- 底栏：批量迁移，逐仓串行，失败即停。

## 5. 快照与报告位置

```
%APPDATA%/trellis-card/migrations/<project-hash>/<migration-id>/
├── manifest.json
├── dry-run.txt
├── pre/            # 迁移前文件镜像
├── conflicts/      # 回滚时保全的迁移后改动
├── residue/        # 试点 A 隔离的 __pycache__ 残留（一次性）
└── reports/        # apply.json / verify.json / revert-plan.json / revert.json
```

快照覆盖：整个 `.trellis/`、`AGENTS.md`，以及上游会删除/覆盖的宿主文件：

- 路径含 `trellis`
- `inject-*.py` / `inject-*.js`
- `statusline.py` / `session-start.py` / `session-start.js` / `session-utils.js`
- `settings.json` / `settings.local.json` / `hooks.json` / `config.toml`

`.trellis/` 内只排除 `.git` 与敏感文件；宿主目录才做缓存剪枝（`node_modules`、`target`、`__pycache__` 等）。

## 6. 试点结果

| 仓 | apply | revert | 结论 |
|---|---|---|---|
| `MNPDB-website` | 校验 637 项、doctor 通过 | 345 项校验、git 0 差异 | 双向闭环 |
| `Linuxdo-fav` | 修复快照缺口后校验 437 项 | 冲突 1 项被保全、git 0 差异 | 冲突不覆盖 |
| `bar-qd` | 校验 421 项、doctor 通过 | 260 项校验、0 冲突、git 0 差异 | 放量前回归，两次 dry-run 哈希一致 |
| `Display-preset` | 541 项校验、doctor 通过 | 未回滚（放量保留） | 第一批；2 个活跃任务归并进 research/legacy |
| `Fantiadl` | 437 项校验、doctor 通过 | 未回滚（放量保留） | 第一批 |

### 6.1 全量迁移结果（2026-11-03）

范围：`D:/Repo` 下全部非镜像 Trellis 项目，共 41 个；全部 `state=applied`，verify 0 失败。

| 状态 | 数量 | 说明 |
|---|---|---|
| 已迁移 + 提交 + 推送 | 23 | 含 3 个需 fetch+rebase 后推送成功 |
| 已迁移 + 提交，无 origin | 6 | `PD5011`、`BingRewards`、`GithubRegister`、`Pixiv-scanpic`、`Harness-repo`、`ST-Codex-theme` |
| 已迁移，无 `.git` | 8 | `Redmi-note9pro5G-256`、`PI`、`Azure-repo`、`Github-star`、`otakuroom-tools`、`southplus-script`、`xfz1986_usb_graphic_250224_rc_sign`、`TG-ADSkiller_bot` |
| 已迁移 + 提交，远端不存在 | 4 | `Tavern/Project/MNP`、`btr`、`oc`、`tavern`（GitHub 返回 404） |

未迁移：`trellis-card` 本仓（工具宿主，保留 Trellis 作为测试样本）。
已跳过：镜像目录（`Instance/**`、`_plugin-backups-*`、`.archive/**`）；已不存在的 `Paranoia File & Text Encryption`、`ST-zip-converter`。

试点报告见 `.trellis/tasks/archive/2026-11/11-03-trellis-to-mini-migration/research/pilot-report.md`（该目录按仓库策略不入库）。

### 实践中修掉的问题

1. `.codex/hooks/inject-*.py` 文件名不含 `trellis`，最初漏快照。
2. `.opencode/plugins/inject-*.js` 同样漏。
3. mini-trellis 新建 `session-start.js`，回滚需识别。
4. mini-trellis 覆盖 `.opencode/lib/session-utils.js`。
5. `.trellis` 内 `__pycache__` 被剪枝，回滚后残留 45 个 `.pyc`，阻塞下一次迁移。
6. MCP 子进程只传 `TCARD_MINI_TRELLIS` 会覆盖整个环境，已改为合并 `Platform.environment`。
7. `migrate_list` 的 `can_apply` 恒为 false，导致回滚后 UI 迁移入口消失，已修。

## 7. 如何接续批量迁移

推荐分批，不要一次全量：

1. 先 `tcard scan --root <目录>` 建立索引。
2. GUI 底栏「批量迁移」，或逐仓：
   ```bash
   tcard migrate plan --project <path>
   tcard migrate apply --project <path> --yes
   tcard migrate verify --project <path>
   ```
3. 每批完成后检查：
   - 该项目 `git status --porcelain` 是否有意外改动；
   - `tcard migrate status --project <path>` 是否为 `applied`；
   - `mini-trellis doctor --json` 是否通过。
4. 任一失败立即停止，先 `tcard migrate revert --project <path> --yes`，不要继续下一仓。
5. 每仓执行前先确认有 `.git` 且活跃任务数已知（活跃任务会被归并进 `research/legacy/`）。
6. 目录批次建议：`D:/Repo/Github-repo` → `D:/Repo/Tavern-repo` → 其它；排除 `.history`、`Instance/`、`_plugin-backups-*` 等镜像目录。

放量前建议再抽一个仓做 apply + revert 回归，确认上游版本未漂移（当前 0.3.2）。该项已于 2026-11-03 在 `bar-qd` 完成，可直接进入分批放量。

## 8. 验证状态

- Rust：32 项测试全绿；`clippy -D warnings` 通过；CLI/MCP 已重建。
- Flutter：`analyze` 0 issue；14 项测试全绿；Windows debug 构建成功。
- 真实仓：2 个试点各 apply + revert 一次；冲突保全路径已实测。
- 未做：GUI 运行窗口目测（按约定只做自动化测试）；macOS/Linux 实机；WSL 项目迁移。

## 9. 已知限制与风险

- 回滚是文件级恢复，不把 mini 侧新知识重建为 Trellis 任务语义；这部分是设计明示的必然损失，但文件会保留在 `conflicts/` 或原位。
- 上游版本升级可能改变删除/覆盖面；`apply` 前会重新 dry-run 比对哈希，但新增宿主文件类型仍需人工补充快照规则。
- 敏感文件按安全策略不入快照；若迁移后目录里只剩敏感文件，回滚可能留下目录残留，需要人工处理。
- WSL 项目暂不支持一键迁移。
- `.trellis/`、`.claude/`、`.cursor/`、`AGENTS.md` 按仓库策略不入库，任务产物只在本机。

## 10. 环境与常用命令

```bash
# Rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p trellis-card-cli -p trellis-card-mcp

# Flutter（Flutter 在 D:\Tools\flutter，未进 PATH）
export PATH="/d/Tools/flutter/bin:$PATH"
unset HTTPS_PROXY HTTP_PROXY ALL_PROXY
cd app && flutter analyze && flutter test && flutter build windows --debug

# 启动 GUI（必须从 app/ 目录）
cd app
./build/windows/x64/runner/Debug/trellis_card_app.exe
```

- 默认数据库：`%APPDATA%/trellis-card/observatory.db`
- UI 配置：`%APPDATA%/trellis-card/ui.json`
- 迁移快照：`%APPDATA%/trellis-card/migrations/`

## 11. 恢复与排障

- 迁移锁：`%APPDATA%/trellis-card/migrations/<hash>/lock`；确认无进程后 `--force-unlock`。
- 迁移后状态异常：先 `tcard migrate verify`，再 `tcard migrate revert`。
- 回滚后 Trellis 不识别：检查 `.trellis/scripts/task.py`、`.trellis/workflow.md`、`.trellis/.version` 是否恢复；工具已在回滚报告里记录 `task.py list` 结果。
- 冲突文件：`<migration>/conflicts/<原相对路径>`，不会被自动删除。
- 已回滚的 migration 拒绝重复回滚；如需再次迁移，直接 `apply` 会生成新 migration id。

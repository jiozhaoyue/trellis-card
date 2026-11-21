# mini-trellis@0.3.2 框架能力面测绘报告

> 测绘目标：为「必读提示词同步但隔离必须在 mini-trellis 框架下实现、绝对禁自写脚本」提供能力依据。
> 真源：`C:/nvm4w/nodejs/node_modules/mini-trellis/`（npm 全局安装，版本 `0.3.2`，见 `package.json:3`）。
> 测绘方式：只读探查 + 实测 `--help`；所有命令前台 ≤10 秒。未修改、删除任何被盘点文件。
> 测绘日期：2026-11-21。

---

## 0. 执行摘要（必答三问）

1. **mini-trellis 原生能力清单**：一个"轻量项目记忆层 + 多 harness 装配器"，共 9 个 CLI 顶层子命令（`init`/`migrate`/`upgrade`/`uninstall`/`mem`/`doctor`/`refresh`/`platforms`/`help`），知识层为 `.trellis/spec`、`.trellis/research`、`.trellis/workspace`，配合 `mem recall`/`mem read` 做按需检索；支持 6 种 harness 装配（claude/opencode/codex/pi/dsh/cursor）。详见 §2、§3。
2. **多 harness 必读文件同步它原生管不管**：**原生只管"框架自有必读/接线文件"的同步与隔离，不管"用户任意必读提示词文件"的通用同步**。具体说：它同步的是各 harness 的 `settings.json`/`hooks.json`、`.claude/commands`、`.dsh/skills`、以及 `AGENTS.md` 中 `<!-- TRELLIS:START -->…<!-- TRELLIS:END -->` 托管块（出处 `dist/commands/refresh.js:14-19,109-118`；`dist/templates/markdown/agents.md:1-23`）；"用户自定义必读文件写入多个 harness"没有专门 CLI 子命令（--help 全部 9 个命令已实测，无 `sync`/`prompt`/`mandatory` 类命令，见 §2.1）。
3. **不管时框架内最近的扩展点/惯用法（禁自写脚本）**：三条原生惯用法——
   - **托管块 + manifest 哈希隔离**：把必读文本放入 `AGENTS.md` 的 TRELLIS 托管块，用 `mini-trellis refresh` 按 `.trellis/.mini-trellis-manifest.json` 的 SHA-256 哈希判断"框架拥有 vs 本地改动"，冲突即跳过（出处 `dist/utils/managed-manifest.js:5,7-16,37-45`；`dist/commands/refresh.js:76-97,125-158`）；先 `refresh --dry-run --json` 预览再落地（出处 `README.md:226-229`；--help 实测）。
   - **知识层收敛 + 按需召回**：把必读内容收敛为 `.trellis/spec/**/index.md` 指向的短 markdown，由 `mini-trellis mem recall`/`mem read` 按需加载，而不是每 harness 全量注入短引导（出处 `dist/templates/markdown/agents.md:6-10`；`dist/templates/markdown/index.js:12`；`README.md:156-173`）；这是它"0 per-turn injection / 1.1k startup"的设计核心（`README.md:44-48,83-91`）。
   - **harness 装配走 `init`/`refresh` 的 6 色标志**：`--claude/--opencode/--codex/--pi/--dsh/--cursor` 一次装配全部所需 harness 的资产，靠 `getConfiguredPlatforms` 检测已装 harness（出处 `dist/configurators/index.js:35-55`；`dist/commands/refresh.js:46-48`）。
   - 重要边界：`mini-trellis` v0.3.2 **明确不创建/驱动任务**（`agents.md:20`、`spec/guides/mini-memory.md:3`），`update-spec` 不是 CLI 同步命令而是装到各 harness 的 skill 提示（`dist/templates/common/commands/remember.md:17,31`、`dist/configurators/shared.js:177`）。

---

## 1. npm 包面（package.json + README + bin 入口）

### 1.1 package.json 关键字段（出处 `C:/nvm4w/nodejs/node_modules/mini-trellis/package.json`）
- `name`/`version`：`mini-trellis` / `0.3.2`（:2-3）；`type: module`（:13）。
- `main`：`./dist/index.js`；`types`：`./dist/index.d.ts`（:14-15）——**发布物只有 `dist/`，无 `src/`**（`files` 字段 :56-62 只列 dist/bin/README/LICENSE/COPYRIGHT）。
- `bin`：`{"mini-trellis": "./bin/mini-trellis.js"}`（:16-18）。
- 运行时依赖：`chalk`、`commander`、`figlet`、`inquirer`、`mini-trellis-core@0.3.2`（:33-39）。**CLI 解析用 commander，问卷用 inquirer**（说明交互/非交互双模式）。
- `scripts`：`build = clean && tsc && copy-templates`；`start = node ./dist/cli/index.js`；`test = vitest run`；`lint/format/typecheck` 指向 `src/`（:63-79）——印证源码 TS 在发布前编译为 dist，npm 包内不见 src。
- `engines.node >= 18.17.0`（:53-55）。

### 1.2 bin 入口（出处 `C:/nvm4w/nodejs/node_modules/mini-trellis/bin/mini-trellis.js:1-4`）
```
#!/usr/bin/env node
import("../dist/cli/index.js");
```
仅 3 行，动态 import 真正的 CLI 实现，无额外逻辑。

### 1.3 dist/index.js 头注释（出处 `C:/nvm4w/nodejs/node_modules/mini-trellis/dist/index.js:1-9`）
```
/**
 * Trellis - AI-assisted development workflow framework
 * Based on Anthropic's "Effective Harnesses for Long-Running Agents"
 * https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents
 */
```
程序化 API 只导出 `VERSION` 与 `init`（:7-8）——**没有可编程的"通用文件同步"API**。

### 1.4 README 全文要点（出处 `C:/nvm4w/nodejs/node_modules/mini-trellis/README.md`）
- 定位：`Cross-session memory for AI coding agents — without the heavy workflow tax`（:3）；`Local Markdown · Zero Vector DB · On-Demand Recall & Recording · One-Command Migration from Trellis`（:10）。
- 知识层三件套：`spec`（接口契约）/`research`（技术调查）/`workspace`（会话日志）存于版本化 Markdown（:34）；`mem recall` 联合搜索项目文档 + 本地 agent 对话历史（:35）；本地优先、无向量库/无 embedding key/无后台守护（:36）。
- 与 Trellis 的对比表（:42-49）：启动注入约 1.1k 字符、每轮 0 注入；Trellis 约 8.6k + 每轮状态 + 子代理重注入。
- 基准数据（:56-91）：6 组任务 × 3 次 = 27 会话/侧，累计 -38.4% 墙钟时间、-40.1% 处理 token；10 轮任务累计注入字符 -86.9%。**注意：这些是 README 自报数据，本次未复跑基准**。
- 快速开始（:99-115）：`npm install -g mini-trellis` → `mini-trellis init -u <name> --claude`（可组合 `--claude/--cursor/--codex/--opencode/--pi/--dsh`）；给 agent 的迁移提示词明确写 `Do not delete .trellis/spec, .trellis/research, or .trellis/workspace`（:114）。
- 记录/召回（:117-153）：`/mini-trellis:remember` 更新 spec/research 并在 `workspace/<you>/` 写短条目；`mini-trellis mem recall "<topic>"` 返回 `<ref>`，`mem read "<ref>"` 展开全文。
- 知识层分工表（:160-165）：spec→`.trellis/spec/`、research→`.trellis/research/`（旧主题归档 `archive/`）、workspace→`.trellis/workspace/<you>/`、chat history→`mini-trellis mem` 就地搜索。
- 支持工具表（:181-189）：7 个 agent（Claude/Cursor/Codex/OpenCode/Pi/DeepSeek Harness）及其 init 标志、记录命令、知识/历史支持；host 边界说明（:190-203）：Cursor 云 agent 不跑 sessionStart、DeepSeek Harness 无项目级 SessionStart hook 且不解析压缩会话等。
- 迁移/升级/卸载（:207-234）：`migrate --dry-run` 后 `migrate -y`；保留 spec/research/workspace，任务研究收敛到 `.trellis/research/`、其它任务产物默认移到 `legacy/`；`upgrade`/`refresh`/`doctor`/`platforms`；`uninstall --help`（卸载会删 `.trellis/` 含知识文件）。

---

## 2. CLI 能力面（实测 --help）

执行命令（均在 `C:/nvm4w/nodejs` 下，`timeout 8`，返回码 0）：
- `timeout 10 ./mini-trellis --help 2>&1 | head -200` → 退出码 0
- `timeout 8 ./mini-trellis {init,migrate,refresh,doctor,platforms,uninstall} --help 2>&1 | head -60`
- `timeout 8 ./mini-trellis mem help 2>&1 | head -80`

### 2.1 顶层命令（`mini-trellis --help` 原文实测输出）
```
Usage: mini-trellis [options] [command]
mini-trellis — spec, research, journal, and cross-session memory
Options:
  -v, --version        output the version number
  -h, --help           display help for command
Commands:
  init [options]       Initialize mini-trellis in the current project
  migrate [options]    Switch a project set up by Trellis over to mini-trellis
  upgrade [options]    Upgrade the global mini-trellis CLI package
  uninstall [options]  Remove mini-trellis platform files and .trellis/ from this project
  mem [args...]        Recall project documents and AI conversation history
  doctor [options]     Check mini-trellis files, managed instructions, and host hooks
  refresh [options]    Preview or safely refresh installed mini-trellis assets
  platforms [options]  Show which AI platforms are configured (active) in the current project
  help [command]       display help for command
```
→ **无 `sync`/`prompt`/`mandatory`/`spec`/`update-spec`/`task` 顶层命令**（这是"不原生管用户必读文件通用同步"的直接证据）。

### 2.2 各子命令选项（实测 --help 原文归纳）
- `init`：`--claude --opencode --codex --pi --dsh --cursor`（6 harness 标志）；`-y/--yes`；`-u/--user <name>`；`-f/--force`；`-s/--skip-existing`。
- `migrate`：`-y/--yes`（任务文件归档到 `<topic>/legacy/`）；`--dry-run`（列出变更含任务收敛）。
- `refresh`：`--claude --opencode --codex --pi --dsh --cursor`；`--dry-run`（预览不写）；`--json`（机器可读）。
- `doctor`：`--json`。
- `platforms`：`--json`。
- `uninstall`：`-y/--yes`；`--dry-run`。
- `mem`（`mem help` 原文实测子命令）：`recall <query>`（默认 3 命中）、`read <ref...>`（一次批量预算）、`list`、`search <keyword>`、`context <session-id>`、`extract <session-id>`、`projects`；flags：`--platform claude|codex|opencode|pi|all`、`--since/--until`、`--global`、`--cwd <path>`、`--limit N`、`--grep KW`、`--turns N`、`--around N`、`--max-chars N`、`--include-children`、`--json`、`--help`。

---

## 3. 源码/编译产物结构（发布物 dist/ 深度≤3）

> 探测命令：`find "C:/nvm4w/nodejs/node_modules/mini-trellis/dist" -maxdepth 3 -type f | sort`；已确认 **npm 包内无 `src/`**（包根 `ls -la` 仅 COPYRIGHT/LICENSE/README.md/bin/dist/node_modules/package.json）。

### 3.1 目录树（关键文件，出处为绝对路径）
- `dist/cli/index.js` — CLI 装配入口。
- `dist/commands/` — `init.js`、`migrate.js`、`migrate-tasks.js`、`refresh.js`、`doctor.js`、`mem.js`、`upgrade.js`、`uninstall.js`（即 --help 的 9 个命令实现）。
- `dist/configurators/` — `index.js`（平台注册表）、`claude.js`/`codex.js`/`opencode.js`/`pi.js`/`dsh.js`/`cursor.js`（各 harness 装配）、`shared.js`（占位符解析 + 共享技能描述）、`workflow.js`（创建 `.trellis` 骨架）。
- `dist/constants/` — `paths.js`（路径常量）、`version.js`。
- `dist/templates/` — `claude/`（settings.json）、`codex/`（config.toml、hooks.json）、`cursor/`（hooks.json）、`pi/`（settings.json）、`opencode/`（package.json）、`common/`（`commands/remember.md`、`skills/update-spec.md`、`bundled-skills/`、`skills/`）、`markdown/`（`agents.md`、`research-readme.md`、`workspace-index.md`、`index.js`）、`shared-hooks/`（`session-start.py`）、`trellis/`（`config.yaml`、`gitignore.txt`、`gitattributes.txt`）、`extract.js`、`template-utils.js`。
- `dist/types/ai-tools.js` — 平台元数据（含 `getManagedPaths`）。
- `dist/utils/` — `managed-manifest.js`、`managed-merge.js`、`managed-paths.js`、`managed-removal.js`、`uninstall-scrubbers.js`、`atomic-write.js`、`file-writer.js`、`cwd-guard.js`、`posix.js`。
- 独立依赖 `mini-trellis-core@0.3.2`：`node_modules/mini-trellis-core/dist/mem/` 下有 `recall.js`、`read`/`docs.js`、`dialogue.js`、`context.js`、`lineage.js`、`platforms.js`、`projects.js`、`search.js`、`sessions.js`、`filter.js`、`lexical.js`、`phase.js` —— 检索内核独立于 CLI。

### 3.2 关键文件头注释/契约
- `dist/configurators/index.js:1-3`：`/** Platform Registry — mini-trellis v1: claude, codex, opencode, pi. */`。`PLATFORM_FUNCTIONS` 实际含 6 项（:20-30）；`ALL_MANAGED_DIRS = [".trellis", ...平台托管目录]`（:34）；`DETECT_FILES` 给出每 harness 的检测锚文件（:35-45），如 claude 靠 `.claude/commands/mini-trellis/remember.md`，dsh 靠 `.dsh/skills/mini-trellis-remember/SKILL.md`。
- `dist/configurators/shared.js:1-6`：`/** Shared utilities for platform configurators. Extracted here to avoid circular dependencies … */`；:8-19 长注释说明 Windows 下 Python 命令探测（python/python3/py -3）与 `setResolvedPythonCommand`；:64-120 占位符解析（`{{PYTHON_CMD}}`、`{{CMD_REF:name}}`、`{{CLI_FLAG}}`、`AGENT_CAPABLE`/`HAS_HOOKS` 条件块）；:122-144 `resolvePlaceholdersNeutral` 专为 `.agents/skills/` 共享目录做**平台中立化**，消除 "last-writer-wins" 冲突——这是原生"多 harness 共享文件冲突处理"的直接设计证据。
- `dist/utils/managed-manifest.js:1-6`：`MANIFEST_PATH = ".trellis/.mini-trellis-manifest.json"`；`hashContent` 用 SHA-256（:7-9）；`updateManifestForTemplates` 只对"内容等于模板"的文件登记所有权（:37-45）。
- `dist/commands/refresh.js:50-124` `buildRefreshPlan`：逐模板比对——文件不存在→`add`；JSON 路径→`merge`；哈希相同→`unchanged`；命中 manifest 但模板已变→`update`；否则→`conflict`（"local changes kept; refresh skipped"，:94-96）。`AGENTS.md` 用 `mergeManagedBlock(..., "<!-- TRELLIS:START -->", "<!-- TRELLIS:END -->")`（:113），且报告 `ok = items.every(action !== "conflict")`（:120）。
- `dist/templates/markdown/agents.md:1-23`：完整的必读托管块原文（TRELLIS:START/END 包裹），:20「mini-trellis does not create or drive tasks」，:22「Managed by mini-trellis. Edits outside this block are preserved.」
- `dist/templates/common/commands/remember.md:1-37`：`remember` 技能提示词；:17「no CLI `spec` or `update-spec` subcommand is needed」；:31 用 `mini-trellis-update-spec` 把边界提升到 `.trellis/spec/`。
- `dist/templates/claude/settings.json:1-40`：SessionStart hook 数组（matcher: startup/clear/compact）执行 `{{PYTHON_CMD}} .claude/hooks/session-start.py`，`timeout: 30`——证明"必读引导"是通过 host hook 注入短条目，而非全量提示词同步。

---

## 4. 落地对照：本仓 vs 试点仓

### 4.1 本仓（老 Trellis 形态，尚未 mini 化）
路径 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/`（`ls -la` 实测）顶层：
`.developer`、`.gitignore`、`.runtime/`、`.template-hashes.json`、`.version`、`agents/`、`config.yaml`、`scripts/`、`spec/`、`tasks/`、`workflow.md`、`workspace/`。
- 有 `workflow.md`（39 KB）、`config.yaml`（7 KB）、`tasks/`，**无顶层 `research/`**（研究散在 `tasks/<id>/research/`，如本报告所在 `tasks/11-21-unified-agent-workflow/research/`）。
- 根 `AGENTS.md`（`D:/Repo/Github-repo/Pubilc/trellis-card/AGENTS.md:1-21`）是 **Trellis 托管块**（`# Trellis Instructions`，:19「edits inside may be overwritten by a future `trellis update`」），指向 workflow.md/spec/workspace/tasks（:8-11）。这与 mini 的托管块结构同形，但内容曾是 Trellis。
- 本仓任务 `11-21-unified-agent-workflow` 已有兄弟研究 01–12 号（`.../research/` 实测），本报告按任务书落在 15 号。

### 4.2 试点仓 MNPDB-website（已 mini 化）
路径 `D:/Repo/Github-repo/Pubilc/MNPDB-website/.trellis/`（`ls -la` + `find -maxdepth 2` 实测）顶层：
`.backup-2026-09-01T05-51-31/`、`.developer`、`.gitignore`、`.runtime/`、`agents/`、`config.yaml`、`research/`、`scripts/`、`spec/`、`tasks/`、`tmp/`、`workspace/`。
- **有顶层 `research/`**（约 20 个 `<topic>.md` + `README.md`，如 `2026-11-18-full-project-audit-and-backend-plan.md`），保留 `spec/`（backend/database/frontend/guides 分层 + `constitution.md`）、`workspace/`（`index.md` + `jiozhaoyue/journal-1.md`）——符合任务书"保留 spec/research/workspace 形态"。
- `config.yaml`（:1-35）：`session_commit_message`、`max_journal_lines: 2000`、`session_auto_commit: false`（新装默认只写文件不自动提交）、`packages` 注释示例——与 mini 模板 `dist/templates/trellis/config.yaml` 同源。
- `spec/guides/mini-memory.md:1-46`：明确分层契约（Journal/Research/Spec/Recall）、SessionStart contract（:14-20，不枚举 research 主体、按需 recall/read、superseded 血缘）、Remember（:22-36，用 `add_session.py` 写日志链接，`:29-34` 命令示例），:38-45 用 `status: superseded`/`superseded_by` 保留历史。
- 根 `AGENTS.md`：**已是 mini 托管块**（与 `dist/templates/markdown/agents.md` 原文一致），:`# mini-trellis`、:20「does not create or drive tasks」。
- 根还有 `.agents/`、`.claude/`、`.codex/`、`.zcode/`、`GEMINI.md`（295 B）——多 harness 文件并存；注意 `GEMINI.md` 等**非 mini 原生管理的 harness 必读文件**并未被 mini 托管块统一同步（这是"多 harness 必读文件同步缺口"的实物证据）。

### 4.3 试点仓 Linuxdo-fav（已 mini 化、多 harness 最广）
路径 `D:/Repo/Github-repo/Pubilc/Linuxdo-fav/`（`ls -la` 实测）顶层 harness 目录：
`.agent/`、`.agents/`、`.claude/`、`.codebuddy/`、`.codex/`、`.cursor/`、`.devin/`、`.dsh/`、`.factory/`、`.gemini/`、`.grok/`、`.kilocode/`、`.kimi-code/`、`.kiro/`、`.omp/`、`.opencode/`、`.pi/`、`.qoder/`、`.reasonix/`、`.snow/`、`.trae/`、`.zcode/`（22 个 agent 目录）。
- 根 `AGENTS.md` 同为 mini 托管块（:1-23，与 MNPDB 一致）。
- `.trellis/` 顶层：`.developer`、`.gitignore`、`.runtime/`、`agents/`、`config.yaml`、`research/`、`scripts/`、`spec/`、`workspace/`（**无 `tasks/`**，更彻底的 mini 化）。
- 根 `rules.yaml`（`D:/Repo/Github-repo/Pubilc/Linuxdo-fav/rules.yaml:1-76`）是收藏归档规则（L0–L4 生命周期、`never-archive-manual` 等），**属于项目自定义规则文件，mini CLI 不感知、不托管**（--help 无相应同步命令，托管块也只指向 `.trellis/`）。这进一步佐证"用户自定义必读/规则文件的多 harness 同步超出 mini 原生范围"。

> 对照结论：两个试点仓都把"必读知识"收敛到 `.trellis/spec|research|workspace`，把"引导文本"放进 `AGENTS.md` 托管块 + 各 harness 的 settings/hooks；mini CLI 管的是后者（框架资产）的同步与隔离，前者靠按需 recall 而非全量同步。用户自有的 `GEMINI.md`、`rules.yaml`、20+ 个 `.xxx/` 目录中的必读文件，mini 不提供通用同步命令。

---

## 5. 必答结论汇总与"禁自写脚本"下的可行路径

| 问题 | 结论 | 出处 |
| --- | --- | --- |
| 原生能力清单 | 9 个 CLI 命令 + 6 harness 装配 + spec/research/workspace 知识层 + mem 检索内核 + manifest 托管同步 | `mini-trellis --help` 实测；`README.md:34-48,181-189`；`dist/configurators/index.js:20-34` |
| 多 harness 必读文件同步原生管不管 | **只管框架自有资产**（settings/hooks/commands/skills/AGENTS.md 托管块）；不管用户任意必读提示词 | `dist/commands/refresh.js:14-19,109-118`；--help 无 sync 命令；试点仓 `GEMINI.md`/`rules.yaml` 未被托管 |
| 隔离机制 | manifest 记 SHA-256 所有权 + 哈希比对 + 冲突跳过 + `refresh --dry-run` 预览 | `dist/utils/managed-manifest.js:5,7-16,37-45`；`dist/commands/refresh.js:76-97,120,125-158` |
| 禁自写脚本的最近扩展点 | ①AGENTS.md TRELLIS 托管块纳入 `refresh` 同步；②必读内容收敛进 spec 由 `mem recall` 按需加载；③`init/refresh` 6 色标志一次装配多 harness | `dist/templates/markdown/agents.md:1-23`；`dist/commands/refresh.js:46-48`；`README.md:156-173` |
| 任务/spec 边界 | mini 不创建/驱动任务；`update-spec` 是 skill 提示非 CLI 命令；记录靠 `add_session.py`（框架自带脚本，非自写） | `agents.md:20`；`dist/templates/common/commands/remember.md:17,31`；`spec/guides/mini-memory.md:29-34` |

### 落地建议（供决策，不在本次执行）
- 若目标是"同一份必读提示词同步到多 harness 且互不污染"：框架内最贴近的原生形态是 **AGENTS.md 单一托管源 + 各 harness 通过 settings/hooks 读取该源**（Claude/OpenCode/Pi/Codex 的 Asset 均已指向 AGENTS.md，见 `dist/templates/codex/config.toml:9-10` `project_doc_fallback_filenames = ["AGENTS.md"]`）；把必读正文放托管块内，由 `refresh` 统一更新，块外用户内容保持不动。
- 若必读内容体量大：拆到 `.trellis/spec/`（短 markdown + `index.md` 入口），靠 `mem recall` 按需加载，避免多 harness 重复全量注入（这正是 README 宣称省 86.9% 注入字符的机制）。
- 切勿自行写同步脚本：框架没有暴露可编程同步 API（`dist/index.js:7-8` 仅导出 `VERSION`/`init`），自写脚本会绕过 manifest 隔离与冲突检测，违背"框架内实现 + 绝对禁自写脚本"约束。

---

## 6. gaps（未能覆盖 / 需主代理知晓）
- **未复跑基准**：README 的性能数字（§1.4）为作者自报，本次未执行任何 benchmark，不能作为"已验证"结论。
- **未执行写操作命令**：`init`/`migrate`/`refresh`/`uninstall` 只看了 `--help` 与源码实现，未在任何仓实际运行（任务书要求只读探查）；因此对"refresh 实际写盘行为"的结论来自源码阅读而非运行时验证。
- **包内无 `src/`**：任务书 §2 假设 `src/` 目录，实测 npm 发布物不含源码（只有 `dist/` 编译产物与 `.d.ts`），本报告的源码级结论均基于 dist 的 `.js` 与模板原文；TS 源仓库在 GitHub（`https://github.com/Tiger-zzZ/mini-trellis`，`package.json:5-9`），本次未联网拉取其 `src/`。
- **未核对 agy asar / tmp-agy**：本任务书提到的 agy asar 解包例外与本次测绘无关，未进行，也未写任何 tmp 目录。
- **API key/token**：本次探查未接触任何密钥；无脱敏项。
- **update-spec skill 全文**：仅读到其描述行（`dist/configurators/shared.js:177`）与引用（`remember.md`、`session-insight/SKILL.md`），未逐行读 `dist/templates/common/skills/update-spec.md` 全文（对核心结论无影响：已确证它不是 CLI 子命令）。
- **试点仓选择**：任务书点名 MNPDB / Linuxdo，二者均已实测；未穷举 `D:/Repo` 下其它仓。

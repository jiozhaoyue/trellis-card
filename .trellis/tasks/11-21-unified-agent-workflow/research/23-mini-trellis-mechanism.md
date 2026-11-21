# mini-trellis 原生发放机制试点探查报告（23 号）

> 角色：mini-trellis 试点探子（只读 + dry-run）。
> 探查日期：2026-11-22。
> 试点仓：`D:/Repo/Github-repo/Pubilc/MNPDB-website`（已是 mini-trellis 托管形态）。
> 唯一可写产出：本报告文件；全程未执行任何非 dry 的 refresh/apply、未做 git 操作、未碰 API 链接、未写 MNPDB 仓任何文件。
> 核心结论一句话：**mini-trellis 无任何"用户自定义必读内容注入"原生通道——refresh 只同步 CLI 自带资产 + 一个固定英文托管块；L0 真源发放唯一可行的原生路径是"落入各仓 `.trellis/spec/` 由 `mem recall` 按需加载"，绝非"托管块短摘要"也非"config.yaml 配置项"（机制层结论：指写进托管块或必读文件意义上的唯一原生通道；实施可操作性另见 §3 与批次 2 前置缺口）。**

---

## 0. 本次实际执行的命令与读取清单（可复现）

| # | 命令 / 读取 | 结果摘要 |
| :-- | :-- | :-- |
| 1 | `Read D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`（全文 336 行） | 真源声明全文已读 |
| 2 | `command -v mini-trellis; npm root -g; command -v npm` | `/c/nvm4w/nodejs/mini-trellis`；`C:\nvm4w\nodejs\node_modules`；`/c/nvm4w/nodejs/npm` |
| 3 | `mini-trellis --help` | 9 个命令：init/migrate/upgrade/uninstall/mem/doctor/refresh/platforms/help |
| 4 | `mini-trellis refresh --help` | 选项仅平台开关 + `--dry-run`/`--json`，无内容注入项 |
| 5 | `mini-trellis mem --help` | recall/read/list/search/context/extract/projects 子命令 |
| 6 | `mini-trellis upgrade --help` | 仅 `--tag`/`--dry-run`，命令选项层面与内容发放无关；但「upgrade 换 CLI 包→更新自带 agentsMdContent 模板→refresh 发放」的间接潜在链未排除论证（见 §4 缺口与 :233），批次 2 前须补测 |
| 7 | `mini-trellis init --help` | 仅平台开关 + `-u/--user`/`-f`/`-s`，无内容注入项 |
| 8 | `Read .../MNPDB-website/.trellis/config.yaml`（全文 35 行） | 只管 session 录制/max_journal_lines/auto_commit/monorepo |
| 9 | `Read .../MNPDB-website/AGENTS.md`（全文，含 1-23 托管块） | 托管块是固定英文 mini-trellis 记忆层说明 |
| 10 | `cd .../MNPDB-website && mini-trellis refresh --dry-run` | 全部已装资产 `already current`；`AGENTS.md — update only the mini-trellis managed block`；`.codex/config.toml — local changes kept; refresh skipped`；`Dry run: no files changed.`（Exit code 1，见 §2.5） |
| 11 | `cd .../MNPDB-website && mini-trellis mem recall "mini-trellis memory layer spec"` | 命中 `.trellis/spec/guides/mini-memory.md:1`、`AGENTS.md:2`、`.trellis/spec/frontend/testing.md:15`，3 hit(s)，证明确能按 spec 全文召回 |
| 12 | `Read C:/nvm4w/nodejs/node_modules/mini-trellis/README.md`（全文 243 行） | 官方机制说明：spec/research 按需 recall；refresh 只更新 unmodified managed files |
| 13 | `Read .../mini-trellis/package.json`（全文 80 行） | version 0.3.2；files 字段只含 dist/bin/README/LICENSE/COPYRIGHT（无 docs） |
| 14 | `Read .../mini-trellis/dist/commands/refresh.js`（全文 199 行） | refresh 实现：资产来自 `collectTrellisScriptTemplates()` + `collectPlatformTemplates()`，托管块来自固定 `agentsMdContent` |
| 15 | `Read .../mini-trellis/dist/templates/markdown/agents.md`（全文 24 行） | 托管块唯一模板，内容 = 固定英文记忆层说明，无 L0/R/M/T 任何字眼 |
| 16 | `Read .../mini-trellis/dist/utils/managed-merge.js`（全文 101 行） | `mergeManagedBlock` 从固定模板 slice 出 block 覆盖；用户块外文本保留 |
| 17 | `Read .../mini-trellis/dist/utils/managed-paths.js`（全文 51 行） | 托管块标记常量 `<!-- TRELLIS:START/END -->` |
| 18 | `Read .../mini-trellis/dist/utils/managed-manifest.js`（全文 48 行） | SHA-256 manifest 是通用哈希归属记录器（updateManifestForTemplates :37-45 按传入 templates 记录归属），「自家资产」边界来自 refresh.js:51-52 调用传参而非 manifest 本身，非 L0 真源校验 |
| 19 | `ls .../MNPDB-website/.trellis/spec/guides/iron-rules.md` 与 trellis-card 同名文件 | 两仓均 `No such file or directory` |
| 20 | `ls .../MNPDB-website/.trellis/spec/guides/` | 实存 7 个 guide 文件，无 iron-rules.md |
| 21 | `Read .../research/v2/21-tavern-system-final.md`（差异来源对照补注，见 §0 末「与 21 号报告差异来源说明」） | 21 号 :223 哈希表述为 startup source+hash 去重，与本报告 manifest 机制不同；补注交叉标注 |

### 与 21 号报告差异来源说明

「SHA-256 manifest 冲突跳过即隔离」表述实出真源旧版第 6 行（`absolute-general-rules.md:6`）；21 号报告 `21-tavern-system-final.md:223` 实为 `content_hash=sha256(...)[:24]` 的 startup source+hash 去重（`session-start.py:690,700-719`），两者是不同机制。本报告对真源旧表述为明示纠正（`:41`/`:95`/`:207`），非默默推翻；本报告初稿未引用 21 号报告属流程缺口，已在此补注。

---

## 1. L0 真源声明的治理方式（读自真源原文）

- `absolute-general-rules.md:5`：本文件是唯一内容真源；各仓 `.trellis/spec/guides/iron-rules.md`、各 harness 原生必读文件中的通用规则块、tavern-harness generic 层均为发放副本/派生层，冲突以本文件为准。
- `absolute-general-rules.md:6`（**关键声明，待实测证伪/证实**）：「由 Harness-repo 维护，经 mini-trellis 托管块机制（`<!-- TRELLIS:START/END -->` + SHA-256 manifest，冲突跳过即隔离）发放到各 harness 原生必读文件。改本文件 → `mini-trellis refresh` 发放 → 各 harness 读回校验」。
- `absolute-general-rules.md:7`：真源唯一指向本文件，不设第二份。
- `absolute-general-rules.md:284-300`（正文四）：三层体系——L0 真源唯一；L1 仓群层派生基线；L2 各仓 `.trellis/spec/**` **由 `mem recall` 按需加载、不复制正文只引用入口**；`:298-300` 明确 iron-rules.md 是发放层/派生副本，由托管块机制发放补齐短摘要+真源入口，且坦承「原『该文件实测缺位』问题…以托管块发放补齐处置」。
- `absolute-general-rules.md:302-311`：6 harness 落位表（zcode/Claude/Codex-OpenCode/WorkBuddy/agy/Gemini），机制栏写「原生加载」。

**真源的核心主张 = 「改真源 → mini-trellis refresh → 托管块发放到各 harness 必读文件」。本报告实测的目的即验证这条主张是否成立。**

---

## 2. mini-trellis 原生能力实测（逐条取证）

### 2.1 安装路径（先实测定位，未猜）

- `command -v mini-trellis` → `/c/nvm4w/nodejs/mini-trellis`
- `npm root -g` → `C:\nvm4w\nodejs\node_modules`
- `command -v npm` → `/c/nvm4w/nodejs/npm`
- 包目录 `ls` 实测 → `C:/nvm4w/nodejs/node_modules/mini-trellis`，内含 `dist/`、`bin/`、`node_modules/`、`README.md`、`package.json`。
- `mini-trellis-core` 实际位于 `C:/nvm4w/nodejs/node_modules/mini-trellis/node_modules/mini-trellis-core`（外层 `node_modules/mini-trellis-core` 不存在，实测确认）。

### 2.2 refresh 到底同步什么（决定性证据）

`mini-trellis refresh --help` 输出（完整）：

```
Usage: mini-trellis refresh [options]

Preview or safely refresh installed mini-trellis assets

Options:
  --claude    Refresh Claude Code assets
  --codex     Refresh Codex assets
  --opencode  Refresh OpenCode assets
  --pi        Refresh Pi Agent assets
  --dsh       Refresh DeepSeek Harness skills
  --cursor    Refresh Cursor skills and local sessionStart
  --dry-run   Preview changes without writing files
  --json      Output machine-readable JSON
  -h, --help  display help for command
```

→ **无任何 `--spec` / `--content` / `--source` / `--rules` / `--config` 选项**，无法把外部文件路径喂给 refresh。

`dist/commands/refresh.js:50-118`（buildRefreshPlan）实现证实：
- `:51` `collectTrellisScriptTemplates()` —— 资产来源是 CLI 自带模板（`.trellis/scripts/**`）；
- `:52` `addPlatformTemplates(templates, platforms)` —— 平台资产来自 `collectPlatformTemplates(platform)`（CLI 自带）；
- `:109-118` AGENTS.md 处置：`mergeManagedBlock(existingAgents, agentsMdContent, "<!-- TRELLIS:START -->", "<!-- TRELLIS:END -->")`，detail 固定字符串 `"update only the mini-trellis managed block"`。
- `:163-164` `if (!options.dryRun && report.ok) applyRefresh(...)` —— dry-run 确实不写盘。

`dist/templates/markdown/agents.md:1-24`（托管块唯一模板）内容 = §2.4 所读的固定英文段落（`# mini-trellis`、`.trellis/spec/` / `research/` / `workspace/` 说明、`mem recall`、`add_session.py`、`mini-trellis does not create or drive tasks`）。**全文无 L0 / 绝对通用规则 / R-01 / M-01 / T-01 等字眼，且无任何插值变量占位符（{{/${/<% 均无匹配），仅 `<topic>`/`<topic or path>`/`<ref>`/`<actual-topic-path>` 4 处命令参数示例记号（:7/:10/:16）。**

`dist/utils/managed-merge.js:11-28`（mergeManagedBlock）：`:17-19` 把传入的 `managed` 文本按 marker slice 出 block；`:22-25` 用该 block 覆盖目标文件两 marker 之间内容、块外用户文本原样保留。**传入的 managed 恒为固定 `agentsMdContent`，故 block 内容不可由用户配置。**

结论 ①：**refresh 只同步 CLI 自家模板资产 + 一个内容写死的托管块；它没有任何"读取某个外部真源文件、把其摘要/入口写进托管块"的机制。真源 :6 声称的"改真源 → refresh 发放"在 mini-trellis 0.3.2 原生能力里不存在对应实现。**

### 2.3 SHA-256 manifest 的真实用途（纠正真源表述）

`dist/utils/managed-manifest.js:5` `MANIFEST_PATH = ".trellis/.mini-trellis-manifest.json"`；`:7-17` `hashContent/hashFile` 用 sha256；`:37-45` `updateManifestForTemplates` 是通用哈希归属记录器，按传入 templates 逐项记录归属，「自家资产」边界来自 `refresh.js:51-52` 调用传参而非 manifest 本身。
`refresh.js:76-97`：hash 比对用于判断自家资产是 `unchanged`（hash 相同）/ `update`（hash 变且 manifest 里认领）/ `conflict`（本地改过、manifest 认领的 hash 也对不上 → 跳过保留本地）。

结论 ②：**SHA-256 manifest 是通用哈希归属记录器（updateManifestForTemplates :37-45 按传入 templates 记录归属），「自家资产」边界来自 refresh.js:51-52 调用传参而非 manifest 本身；它与 L0 真源内容校验无关。真源 :6 把这套自家资产防护误述成了 L0 发放通道。**

### 2.4 MNPDB config.yaml 与 AGENTS.md 托管块现状（全读）

`.trellis/config.yaml:1-35`：仅 4 类配置——`session_commit_message`(:10)、`max_journal_lines`(:13)、`session_auto_commit`(:23)、注释态的 `packages/default_package`(:31-34)。**没有任何"必读内容/额外规则/真源路径/托管块摘要"配置项。**

`AGENTS.md:1-23` 托管块：与 `dist/templates/markdown/agents.md:1-24` 字节级一致（固定英文模板）。`AGENTS.md:25-30` 块外是 MNPDB 项目自己的中文入口说明（spec 唯一真源 `.trellis/spec/index.md` 等），按 `mergeManagedBlock` 语义这些块外文本 refresh 时会保留。

结论 ③：**config.yaml 配置项路径 = 不存在（无此配置项）；托管块短摘要路径 = 不存在（托管块内容写死且 refresh 只覆盖该块）。**

### 2.5 MNPDB 仓根 `refresh --dry-run` 完整输出（实测，未写盘）

执行命令：`cd "D:/Repo/Github-repo/Pubilc/MNPDB-website" && mini-trellis refresh --dry-run 2>&1`
cwd 实测输出：`/d/Repo/Github-repo/Pubilc/MNPDB-website`。
完整输出：

```
mini-trellis refresh

= .trellis/scripts/add_session.py — already current
= .trellis/scripts/common/active_task.py — already current
= .trellis/scripts/common/config.py — already current
= .trellis/scripts/common/developer.py — already current
= .trellis/scripts/common/git.py — already current
= .trellis/scripts/common/git_context.py — already current
= .trellis/scripts/common/io.py — already current
= .trellis/scripts/common/log.py — already current
= .trellis/scripts/common/packages_context.py — already current
= .trellis/scripts/common/paths.py — already current
= .trellis/scripts/common/safe_commit.py — already current
= .trellis/scripts/common/session_context.py — already current
= .trellis/scripts/common/tasks.py — already current
= .trellis/scripts/common/trellis_config.py — already current
= .trellis/scripts/common/types.py — already current
= .trellis/scripts/common/workflow_phase.py — already current
= .trellis/scripts/common/__init__.py — already current
= .trellis/scripts/get_context.py — already current
= .trellis/scripts/init_developer.py — already current
= .trellis/scripts/__init__.py — already current
= .agents/skills/mini-trellis-remember/SKILL.md — already current
= .agents/skills/mini-trellis-update-spec/SKILL.md — already current
= .agents/skills/mini-trellis-session-insight/references/cli-quick-reference.md — already current
= .agents/skills/mini-trellis-session-insight/references/triggering-patterns.md — already current
= .agents/skills/mini-trellis-session-insight/SKILL.md — already current
= .codex/hooks/session-start.py — already current
= .codex/hooks.json — merge mini-trellis entries
! .codex/config.toml — local changes kept; refresh skipped
~ AGENTS.md — update only the mini-trellis managed block

Dry run: no files changed.
```

判定分布：add 0、update 0、unchanged 27（`=`）、conflict 1（`!` `.codex/config.toml`，本地改动被保留/跳过）、merge 1（`~` `AGENTS.md` 托管块）、remove 0。（:145 `.codex/hooks.json` 符号为 `=` 却含 merge 语义，曾重复计入 merge 2，已修正；合计 29 项）

注：该 Bash 调用 Exit code = 1，但输出完整且末行明确 `Dry run: no files changed.`；dry-run 未写任何文件（已由 `refresh.js:163` 的 `!options.dryRun` 守卫从代码层佐证）。Exit code 1 的原因已确证：conflict 项（`.codex/config.toml`）→ `report.ok=false` → CLI `exitCode=1`（`refresh.js:120` `ok=every(action!=conflict)`、`:163` `!dryRun` 守卫、`cli/index.js:153-154` `process.exitCode=1`；实测 `--json` 输出 `ok:false` + `EXITCODE=1`），与 dry-run 无关，属正常冲突提示而非缺陷，不影响"refresh 只碰自家资产"的结论。

结论 ④：**dry-run 判定清单里没有任何 `.trellis/spec/**`、iron-rules.md、L0 真源相关条目——refresh 的作用域与 L0 发放完全不相交。**

### 2.6 mem recall 实测（L2 加载路径）

执行：`cd .../MNPDB-website && mini-trellis mem recall "mini-trellis memory layer spec" 2>&1`
命中（3 hit(s) of 18）：
- `[doc] .trellis/spec/guides/mini-memory.md:1 § Mini-Trellis Memory Layer strong`（含 ref 与正文摘录）
- `[doc] AGENTS.md:2 § mini-trellis strong`
- `[doc] .trellis/spec/frontend/testing.md:15 § 一、测试分层 weak`
警告：`warning: unsupported OpenCode session schema (…opencode.db): missing table: session`；`(search incomplete — see warnings)`；`(results limited by count or output budget)`。

README.md:35/45/128-152 与 `.trellis/spec/guides/mini-memory.md:5-19` 的官方说明一致：**spec 全文存 `.trellis/spec/**`，靠 `mem recall` 按需返回短摘录 + ref，需要时 `mem read <ref>` 展开；SessionStart 只注入短入口、不注入 spec 正文（`mini-memory.md:16`）。** 这正是真源 :294「L2 由 mem recall 按需加载」的原生实现。

补充：mem recall 无需前置建索引（`recall.js:358` 每次实时 `discoverDocs`）；默认 3-hit 上限并伴 search incomplete 警告（本次实测 `3 hit(s) of 18` + `(search incomplete — see warnings)`），发放后验证须用 `--limit` 或精确 query 确保命中。

结论 ⑤：**`spec 全文 + mem recall` 是 mini-trellis 在写进托管块或必读文件意义上的唯一原生路径。**另存在 packages name/path/type 经 `packages_context.py:148`→`session_context.py:707-709`→stdout 的自定义值输出链路（仅 stdout 不写文件，不满足必读文件注入，不改变本结论）。

### 2.7 npm 包内官方说明边界

- README.md:222-229（Upgrading refresh）：「`mini-trellis refresh` — Update unmodified managed files while preserving knowledge」——refresh 的定位是"更新未改动的托管资产"，非"发放用户内容"。
- README.md:183-188（Supported tools）：各 harness 的 SessionStart 只注入 short entry；DSH 甚至无项目级 SessionStart hook，靠模型需要时调 `mem recall`/`mem read`。
- package.json:56-62 `files` 仅 `dist/bin/README.md/LICENSE/COPYRIGHT`；实测 `ls .../mini-trellis/docs` → `No such file or directory`。README 里链接的 `docs/using.md`、`docs/migration.md` 未随 npm 包发布，**包内无更多可查的"自定义内容注入"官方文档**。

结论 ⑥：**官方包内文档（README + 实现代码）通篇没有"把用户自有必读内容经 refresh 注入托管块/必读文件"的说明或开关；该功能不存在。**

### 2.8 iron-rules.md 发放层现状（实测缺位）

- `ls .../MNPDB-website/.trellis/spec/guides/iron-rules.md` → `No such file or directory`
- `ls .../trellis-card/.trellis/spec/guides/iron-rules.md` → `No such file or directory`
- MNPDB guides 目录实存 7 文件：`code-reuse-thinking-guide.md`、`content-style.md`、`cross-layer-thinking-guide.md`、`index.md`、`mini-memory.md`、`naming.md`、`privacy.md`——无 iron-rules.md。

与真源 :300 自述的"实测缺位，按裁决③以托管块发放补齐处置"吻合，但本次实测证明**托管块机制并不能补齐它**（托管块内容写死）。真源 :298-300 设想的"iron-rules.md 由托管块机制发放补齐短摘要+真源入口"目前既无文件、也无可生成它的 mini-trellis 原生能力。

---

## 3. 核心问题回答：L0 真源发放到 16 仓 + 6 harness 必读文件，走哪条 mini-trellis 原生路径？

### 逐路径判定（每条带证据）

**路径 A：托管块短摘要** —— ✗ 不可行。
证据：refresh.js:113 固定用 `agentsMdContent`；templates/markdown/agents.md:1-24 全文无 L0 内容且无任何插值变量占位符（{{/${/<% 均无匹配），仅 `<topic>`/`<topic or path>`/`<ref>`/`<actual-topic-path>` 4 处命令参数示例记号（:7/:10/:16）；managed-merge.js:17-19 只 slice 固定模板；refresh --help 无内容参数；dry-run 输出 `AGENTS.md — update only the mini-trellis managed block`。mini-trellis 会把托管块**覆盖回固定模板**，任何塞进块内的 L0 摘要都会被下次 refresh 抹掉；塞在块外则不受 refresh 管理、但不是"发放"而是"各仓手写"。

**路径 B：config.yaml 配置项** —— ✗ 不可行。
证据：config.yaml 全文（35 行）只有 session录制/max_journal_lines/auto_commit/monorepo 四类键；refresh.js:46-49 平台解析只读 `options` 与 `getConfiguredPlatforms`，不读任何"必读内容"配置；mini-trellis 全命令 help 无相关选项。

**路径 C：spec 全文 + mem recall（真源 :294 的 L2 路径）** —— ✓ 在写进托管块或必读文件意义上的唯一原生可行路径。另存在 packages name/path/type 经 `packages_context.py:148`→`session_context.py:707-709`→stdout 的自定义值输出链路（仅 stdout 不写文件，不满足必读文件注入，不改变本结论）。
证据：`mini-trellis mem recall` 实测能从 `.trellis/spec/guides/mini-memory.md` 等返回带 ref 的摘录；mini-memory.md:11-12 明确 Spec/Recall 分层；README.md:34-35/162-171 明确"spec 存 Markdown、按需 recall"；真源 :294 自己就把 L2 定为"不复制正文只引用入口 + mem recall 加载"。
落地形态：把 L0 真源的**短摘要 + 真源入口（路径 `D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`）**作为一份 spec 主题文件（例如各仓 `.trellis/spec/guides/absolute-general-rules.md`），并在各仓实际索引层发放（按仓实际索引层：B 组 8 仓 Dark-viewer/Display-preset/EAappEmulater/Hanime1-improve/Linuxdo-fav/southplus-script/bar-qd/ALL-SUB-HUB 实测无 `.trellis/spec/index.md`、只有 `guides/index.md`，应改 `guides/index.md` 或新建 `spec/index.md`，MNPDB 两者皆有）加一行指向它；各 harness 会话中靠 `mem recall`/SessionStart 短入口按需加载。这正是 mini-trellis 的原生使用范式（记录决策到 spec → recall 检索）。

### 对真源 :6 主张的裁决

> 真源 :6 称"经 mini-trellis 托管块机制发放到各 harness 原生必读文件，改本文件 → mini-trellis refresh 发放"。

**该主张与 mini-trellis 0.3.2 实测能力不符，需修正**：
1. refresh 的"托管块机制"只维护 CLI 自家固定英文模板，不承载任何用户自定义必读内容（路径 A 证据）；
2. refresh 的 SHA-256 manifest 只保护自家资产、与 L0 内容无关（§2.3）；
3. mini-trellis 没有"改一个外部真源文件就自动分发到 16 仓"的任一原生命令/配置项（help 全集 + refresh 实现证据）；
4. 能落地的只是"逐仓把 L0 短摘要+入口写进 spec（+索引）+ 逐 harness 靠各自原生必读文件/记忆层加载"，其中"写进 spec"这一步 mini-trellis 也不提供批量发放命令，仍需逐仓操作（可用 `mini-trellis-update-spec` skill 单仓执行，但它不是跨仓分发器）。

### 给批次 2 全量发放的建议形态（基于证据，非臆测）

- **主张下发内容**：L0 的 R/M/T 三系"短摘要 + 真源入口指针"，不复制 336 行正文（符合真源 :294 "不复制正文只引用入口"）。
- **16 仓**：逐仓在 `.trellis/spec/guides/` 新建 absolute-general-rules 主题文件 + 按仓实际索引层更新（B 组 8 仓 Dark-viewer/Display-preset/EAappEmulater/Hanime1-improve/Linuxdo-fav/southplus-script/bar-qd/ALL-SUB-HUB 实测无 `.trellis/spec/index.md`、只有 `guides/index.md`，应改 `guides/index.md` 或新建 `spec/index.md`，MNPDB 两者皆有）；这是 `mem recall` 可命中的原生位置（实测命中 spec/guides 文件）。**注意**：此步为逐仓文件写入，mini-trellis 无批量发放命令；是否用脚本批量（受 M-02 禁自写脚本约束）需主人裁定——本报告不擅自决定。
- **6 harness 必读文件**：真源 :302-311 列的 zcode/Claude/Codex-OpenCode/WorkBuddy/agy/Gemini 落位，加载机制是各 harness 原生（SessionStart/原生必读文件）；refresh 的 6 个平台开关实为资产刷新范围选择器（refresh.js:48），平台探测靠 getConfiguredPlatforms 查已装文件；实测 MNPDB platforms --json 仅 codex——开关列表不等于平台覆盖面，不能据 refresh --help 的开关列表推断各 harness 的实际装配/发放能力。这部分只能按各 harness 原生方式单独落地，不属于 mini-trellis 发放路径。
- **托管块**：保持原样（固定模板），不要把 L0 摘要塞进去——会被 refresh 覆盖，且违反真源 :6 "禁手改派生副本的托管块"。

---

## 4. 未能查清 / 缺口（如实披露）

1. **dry-run Exit code = 1 的原因已查明**：输出完整且 `Dry run: no files changed.`，但进程返回 1；确证为 conflict 项（`.codex/config.toml`）→ `report.ok=false` → CLI `exitCode=1`（`refresh.js:120 ok=every(action!=conflict)`、`:163 !dryRun` 守卫、`cli/index.js:153-154 process.exitCode=1`，实测 `--json` 输出 `ok:false`+`EXITCODE=1`），与 dry-run 无关，属正常冲突提示非缺陷。
2. **npm 包 docs/ 目录不存在**：README 引用的 `docs/using.md`/`docs/migration.md` 未随 npm 包发布（package.json files 字段也未列），故"用户自定义内容进托管块"的官方文档只能在 README + dist 实现代码层面查证；结论已基于实现代码（refresh.js/managed-merge.js）给出，属强证据。
3. **未验证非 MNPDB 仓的 refresh 行为**（只读+dry-run 授权范围内只测了试点仓 MNPDB）；16 仓其余仓未逐一跑 dry-run，建议批次 2 前按同法抽查。另 doctor/platforms/uninstall/migrate 四子命令未实测（批次 2 前补测）；upgrade 换包→更新自带模板→refresh 的潜在链未排除论证。
4. **真源 :5 提到的 tavern `rules_sync.py` render→dry-run→apply→verify 管线**属于 tavern-harness 自有机制（真源 :280 明确"机制保留"），本次任务锁定 mini-trellis 原生能力，未勘察 tavern 侧；若最终发放决定走 tavern 管线，需另派探查。
5. **WorkBuddy/agy/Gemini 的"原生加载"落位细节**未逐一实测文件（真源 :302-311 仅列表）；本报告只判定"mini-trellis refresh 不覆盖这些 harness"，不展开其原生加载实现。
6. **M-02 禁自写脚本与"逐仓写入 spec"的冲突未裁决**：mini-trellis 无批量发放命令，而 M-02 禁自写脚本；两者如何调和需主人决策，本报告不臆断。

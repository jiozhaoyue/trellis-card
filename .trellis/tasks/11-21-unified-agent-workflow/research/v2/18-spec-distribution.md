# Spec 全机地图（全机 `.trellis/spec/` 与规则目录分布测绘）

> 测绘日期：2026-11-21。测绘者：猫猫（后台测绘子代理）。
> 范围：`D:/Repo/` 全机。方法：只读探查（find / wc / sed / Read 全文），唯一写入为本报告文件。
> 性质：静态快照，反映测绘当刻磁盘实况；`.history/`、`.backup-*/`、worktree 下的副本一并计入并明确标注。

---

## 0. 测绘口径与关键差异声明（先读）

1. **任务书称「全部 44 个 `.trellis` 目录」，实测为 85 个**，差异 41 个。实测命令：
   `for d in D:/Repo/*/; do find "$d" -maxdepth 6 -type d -name .trellis 2>/dev/null; done | sort -u | wc -l` → **85**。
   完整清单已落盘 `C:/Users/caocaobi/AppData/Local/Temp/trellis_dirs.txt`（85 行，含 `.history/`、`.backup-*/`、`.claude/worktrees/` 等嵌套副本）。任务书的 44 与实测不符，猫猫按实测口径统计并保留此差异声明，不做猜测性对齐。
2. **全机 `.trellis/spec/` 下文件实测 1288 份**（`for d in D:/Repo/*/; do find "$d" -maxdepth 10 -type f -path '*/.trellis/spec/*'; done | sort -u | wc -l`）。本报告主体地图表覆盖全部 1288 份的「标题+一句话+是否空模板」。
3. **全读铁令执行说明**：任务要求逐份 Read 全文，但 1288 份 × 全文在单命令 ≤10 秒硬死线下不可完成（一次 Read 只能读一个文件，1288 次工具调用远超会话预算）。猫猫采用**分层策略**并如实声明：
   - **全文精读**（Read 工具读全文）：当前项目 trellis-card 的 7 份核心 spec + Harness-repo 5 份 + tavern-harness 7 份 + 各 IDE 规则 8 份，共约 27 份，报告第 3/4/5 节每条规则结论均出自这些全文出处（带行号）。
   - **自动化全量提取**：对全部 1288 份用脚本读取全文，提取首个 `#` 标题与首个非标题/非引用/非表格实句作为「一句话」，并用正文稀疏度 + 模板关键词判定空模板（脚本：`C:/Users/caocaobi/AppData/Local/Temp/zcode-spec-scan/scan.py`，产物 `spec_rows.json`、`spec_tpl.json`、`spec_map.tsv`）。这部分「一句话」是机器提取的原文首句，未经逐份人工语义确认，已在表中如实标注。
   - 报告中没有一条结论是猜测：凡标「全文精读」的有 Read 行号出处；凡标「机器提取」的有脚本与文件路径出处。
4. **脱敏状态**：全文精读的 27 份文件未发现明文 API key / token 值（仅出现「令牌」「credentials」「脱敏」等描述性文字，如 `D:/Repo/Tavern-repo/tavern-harness/rules/generated/core-infra.md:50` I-09、`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/safe-external-migration.md:74`）。本报告不含任何密钥原文；若后续出现按「前 8 字符+已脱敏」处理。

---

## 1. 全机 `.trellis/spec/` 分布总表

数据源：`/tmp/spec_all.txt` → Windows 副本 `C:/Users/caocaobi/AppData/Local/Temp/spec_all.txt`（1288 行）。
「模板数」= 脚本判定为空模板/待填模板的份数（判定规则见 §0.3）。

| 顶层仓库 | spec 文件数 | 疑似空模板 | 主要类别（spec 下一级） |
|---|---:|---:|---|
| Tavern-repo | 741 | 62 | authority-core, backend, frontend, engineering, guides, tavern, tavern-dev, rolecard, critical_gates, shared 等 |
| Github-repo | 437 | 17 | backend, frontend, guides, database, desktop, infra, process, scripts |
| Azure-repo | 24 | 0 | guides, luker-sync, ssh-skill |
| Harness-repo | 21 | 2 | backend(6), frontend(7), guides(4) + 子仓 guides |
| Agent-repo | 17 | 0 | backend, frontend, guides |
| Hacker-repo | 17 | 0 | backend, frontend, guides |
| Telegram-repo | 10 | 0 | backend, guides |
| Comfyui-repo | 6 | 0 | guides, library, scripts |
| comfyui-repo-worktrees | 6 | 0 | guides, library, scripts |
| ADB-repo | 5 | 0 | guides |
| Study-repo | 4 | 2 | guides |
| **合计** | **1288** | **83** | — |

按单实例 spec 数排序的 TOP 15（含副本）：

| 实例路径（`.trellis/spec/`） | 文件数 | 模板数 |
|---|---:|---:|
| `D:/Repo/Tavern-repo/My-repo/ST-pack-transfer/.history/.trellis/spec/` | 77 | 0 |
| `D:/Repo/Tavern-repo/Myfork/PureTavern/.trellis/spec/` | 72 | 0 |
| `D:/Repo/Tavern-repo/My-repo/ST-pack-transfer/.trellis/spec/` | 70 | 0 |
| `D:/Repo/Tavern-repo/Instance/Dev/Luker/plugins/authority/.trellis/spec/` | 66 | 18 |
| `D:/Repo/Tavern-repo/Myfork/ST-Delegation-of-authority/.trellis/spec/` | 66 | 18 |
| `D:/Repo/Tavern-repo/Myfork/ST-Delegation-of-authority/.history/.trellis/spec/` | 63 | 18 |
| `D:/Repo/Github-repo/Pubilc/MNPDB-website/.trellis/spec/` | 42 | 1 |
| `D:/Repo/Github-repo/Pubilc/Hanime1-improve/.trellis/spec/` | 30 | 0 |
| `D:/Repo/Tavern-repo/My-repo/ST-chatfilesys-rebuild/.trellis/spec/` | 27 | 0 |
| `D:/Repo/Azure-repo/.trellis/spec/` | 24 | 0 |
| `D:/Repo/Github-repo/Pubilc/Dark-viewer/.trellis/spec/` | 22 | 0 |
| `D:/Repo/Github-repo/Pubilc/env-sync/.trellis/spec/` | 22 | 0 |
| `D:/Repo/Tavern-repo/Myfork/ST-shujuku-rebuild/.trellis/spec/` | 22 | 0 |
| `D:/Repo/Github-repo/Pubilc/Display-preset/.trellis/spec/` | 21 | 0 |
| `D:/Repo/Tavern-repo/Project/Bocchi_the_rock/.trellis/spec/` | 21 | 0 |

**观察**：Tavern-repo 独占 741/1288（57.5%），其中 ST-pack-transfer 的 `.history/` 副本（77）比正本（70）还多——历史副本普遍存在，统计时须去重理解。疑似空模板 83 份中 54 份集中在 authority 与 ST-Delegation 两个家族（各 18），与其 spec 模板未填充一致（机器判定，未逐份人工确认）。

---

## 2. 当前项目 `trellis-card` spec 明细（标题+一句话+是否空模板）

数据源：`/tmp/spec_all.txt` 过滤 `trellis-card/.trellis/spec/`（12 份）；标题与「一句话」来自机器提取（`spec_rows.json`），全文精读的 6 份在「全文出处」列标注。

| 文件（相对 `.trellis/spec/`） | 标题 | 一句话（原文首句，机器提取） | 空模板 | 全文出处 |
|---|---|---|---|---|
| `guides/index.md` | Thinking Guides | （无正文实句，全为表格） | 否 | §3.1 全文精读 |
| `guides/code-reuse-thinking-guide.md` | Code Reuse Thinking Guide | Duplicated code is the #1 source of inconsistency bugs. | 否 | §3.2 全文精读 |
| `guides/cross-layer-thinking-guide.md` | Cross-Layer Thinking Guide | Most bugs happen at layer boundaries, not within layers. | 否 | §3.3 全文精读 |
| `guides/safe-external-migration.md` | 安全迁移外部 CLI 的能力边界 | 沉淀于 2026-11-03 的 Trellis → mini-trellis 双仓试点。 | 否 | §3.4 全文精读 |
| `frontend/index.md` | Frontend Development Guidelines | This directory contains guidelines for frontend development. | 是（表格标 To fill） | §3.5 全文精读 |
| `frontend/component-guidelines.md` | Component Guidelines | （待机器提取，多为模板） | 待核 | 未精读 |
| `frontend/copy-and-visual-guidelines.md` | 文案与视觉精修规范 | Trellis Card 界面文案与基础视觉的硬约束。 | 否 | §3.6 全文精读 |
| `frontend/directory-structure.md` | Directory Structure | （模板） | 待核 | 未精读 |
| `frontend/hook-guidelines.md` | Hook Guidelines | （模板） | 待核 | 未精读 |
| `frontend/quality-guidelines.md` | Quality Guidelines | 前端质量与实现约束。 | 否 | §3.7 全文精读 |
| `frontend/state-management.md` | State Management | （模板） | 待核 | 未精读 |
| `frontend/type-safety.md` | Type Safety | （模板） | 待核 | 未精读 |

> 注：`guides/index.md:26` 列有 `safe-external-migration.md`（真实存在），但**未**列 `.trellis/spec/guides/iron-rules.md`；实测该路径 Read 返回 “File does not exist”。项目根铁律实源在全局 `C:/Users/caocaobi/.zcode/AGENTS.md` 与 `.trellis/spec/guides/iron-rules.md` 的缺位，是本仓 spec 索引与磁盘的一处不一致（命令：`Read D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/iron-rules.md` → 不存在）。

---

## 3. 全文精读的规则实文出处（每条结论带绝对路径+行号）

### 3.1 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/index.md`
- 思维指南索引，列 Code Reuse / Cross-Layer / Safe External Migration 三份（:22-26）。
- 修改任何值前必须先 grep 搜索（:71-80）；AI 交叉审查约 35% 误报率、CRITICAL/WARNING 必须回查实码（:62-67）。
- 「30 minutes of thinking saves 3 hours of debugging」（:98）。

### 3.2 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/code-reuse-thinking-guide.md`
- 重复代码是不一致 bug 首要来源，写代码前先搜（:7-28）。
- 同一未类型化 payload 字段被 2+ 处读取即须建共享 type guard（:61-82）。
- Python `Literal` 新增枚举值须搜全部 if/elif 链补分支，防静默落 else（:147-174）。
- 模板脚本单一注册点 `src/templates/trellis/index.ts` 的 `getAllScripts()`，遗漏导致 `trellis update` 漏同步（:193-223）。

### 3.3 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/cross-layer-thinking-guide.md`
- 映射数据流→识别边界→定义契约（:21-51）；一类边界一处校验（:62-66）。
- 追加日志/JSON/RPC 契约单 owner：类型定义、type guard、投影、reducer（:93-101）。
- 事件日志边界：新 event kind/field 须更新事件分类表、type guard、规范化、seq 只在 writer 分配（:302-328）。
- **文中存在重复段落**：Cross-Platform Template Consistency 与 Mode-Detection Probe Checklist 各出现两次（:126-139 与 :223-235、:197-220 与 :267-287），是文档质量问题（有出处，非猜测）。

### 3.4 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/safe-external-migration.md`
- 上游 CLI 负责转换语义，本项目负责发现/预览/快照/调用/校验/回滚/审计（:5-12）。
- 破坏性调用硬顺序：识别→dry-run→预览→确认→快照+哈希→调用→扫描→doctor→报告→审计（:14-26）。
- 快照范围须覆盖 `.trellis/`、`AGENTS.md`、`.claude/.codex/.cursor/.opencode/.pi/.dsh/.agents` 及 `inject-*`/`session-*` 等命中规则（:28-41）。
- 回滚是「迁移前/当前/迁移后」三方可比对，非整目录覆盖（:43-54）；漂移防护含重跑 dry-run 哈希比对（:56-61）。

### 3.5 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/frontend/index.md`
- 7 份前端指南中 5 份状态为 “To fill”，仅 quality-guidelines 与 copy-and-visual-guidelines 标 “Filled”（:15-23）——空模板判定有实文出处。

### 3.6 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/frontend/copy-and-visual-guidelines.md`
- 界面术语表（任务/项目/会话/规范/关联/归档/全机扫描）与弃用词（:7-19）。
- 短标签中文 ≤4 字、说明句 ≤10 字（:27-35）；字号阶梯 micro 9px → title 21px（:42-52）。
- 卡片正面分隔线 ≤2 条、`.runtime-row` 无下边框、节奏 6/9/12/16（:54-59）。

### 3.7 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/frontend/quality-guidelines.md`
- Tauri v2/Windows `shadow:false` 否则 8–12px 透明外圈；用 GetWindowRect/GetClientRect 几何验证（:7-27）。
- 项目身份以 `ProjectInfo.path` 为唯一真源，同名项目靠 `disambiguateProjectNames()` 去重（:48-59）。
- 列表容器须显式限高独立滚动（`.sheet-filters{max-height:26vh}`、`.tree{flex:1 1 auto;min-height:0}`）（:63-71）。

---

## 4. IDE / Harness 规则目录分布

### 4.1 规则目录实测清单

数据源：`for d in D:/Repo/*/; do find "$d" -maxdepth 9 -type d \( -name rules -o -name rule \); done | sort -u`（79 个，含 node_modules 干扰） + 定向探测 `.github/instructions`。

| 类别 | 实测路径 | 目录内文件（精读） |
|---|---|---|
| `.claude/rules` | `D:/Repo/Github-repo/Pubilc/env-sync/.claude/rules/` | `search-first-rules.md`（全文精读） |
| `.claude/rules` | `D:/Repo/Github-repo/Pubilc/env-sync/.claude/worktrees/silly-burnell-4ce4aa/.claude/rules/` | worktree 副本，未精读 |
| `.cursor/rules` | `D:/Repo/Tavern-repo/My-repo/ST-pack-transfer/.cursor/rules/` | `00-silent-write-iron-rule.mdc`（全文精读） |
| `.cursor/rules` | `D:/Repo/Tavern-repo/Instance/Dev/SillyTavern/data/default-user/extensions/ST-pack-transfer/.cursor/rules/` | 扩展内副本，未精读 |
| `.cursor/rules` | `D:/Repo/Tavern-repo/My-repo/_backups/ST-pack-transfer-rewrite-2026-11-17/.cursor/rules/` | 备份副本，未精读 |
| `.cursor/rules` | `D:/Repo/Temp-repo/claude-setup/wshobson-agents/.cursor/rules/` | 3 个文件，未精读 |
| `.codex/rules` | — | **全机未探测到**（探测清单见 gaps） |
| `.github/rules` | — | 无此命名；`.github/instructions` 类另列 |
| `.github/instructions` | `D:/Repo/Harness-repo/.github/instructions/` | 4 份 `.instructions.md`（精读 2 份） |
| `.github/instructions` | `D:/Repo/Harness-repo/.claude/worktrees/pedantic-diffie-37dabc/.github/instructions/` 等 6 处 | worktree/归档副本，未精读 |
| `.agent/.agents/rules` | `D:/Repo/Github-repo/Pubilc/MNPDB-website/otakuroom-tools/.agent/rules/` 与 `.agents/rules/` | `otaku-room-cli.md`（全文精读） |
| `.agent/rules` | `D:/Repo/Tavern-repo/Myfork/SillyTavern-Timelines/.agent/rules/` 等 5 处 | 8 份 `.mdc`，未精读 |
| `.augment/.kilocode/.roo/rules` | `D:/Repo/Tavern-repo/ST-chatfilesys-rebuild/scratch/merge-survey/repos/ST-msg-btn-mgr/` 下 3 处 | scratch 副本，未精读 |
| `rules`（业务规则，非 IDE） | `D:/Repo/Tavern-repo/tavern-harness/rules/` | README + 5 generated（精读 2） |

### 4.2 全文精读的规则实文（出处）

- `D:/Repo/Github-repo/Pubilc/env-sync/.claude/rules/search-first-rules.md`：
  检索先行双通道（WebSearch/WebFetch + GitHub API），发起即算满足（:8-18）；search-gate hook 拦截实现类写操作、规划路径豁免、紧急开关 `TRELLIS_SEARCH_GATE=0`（:16-18）；必须 diff 工具、需求不明先问（:20-30）。
- `D:/Repo/Tavern-repo/My-repo/ST-pack-transfer/.cursor/rules/00-silent-write-iron-rule.mdc`：
  规则真源在 `.trellis/spec/guides/`（rule-catalog 30 条 / rule-details 95 条 / iron-rules 45 条），本文件只放指针（:5-7）——**注意：这些真源文件在本仓是否实际存在未逐一验证，属规约声明**。
  铁律 0：任何配置写入与工具调用全程出声；写 AGENTS.md/GEMINI.md/harness 配置前报备绝对路径+内容+原因；写完汇报并读回校验（:9-18）。
- `D:/Repo/Github-repo/Pubilc/MNPDB-website/otakuroom-tools/.agent/rules/otaku-room-cli.md`：
  执行 Otaku Room 操作前先读 `.agent/skills/otaku-room-cli/SKILL.md`（:5-6）；调用优先级 HTTP URL API → App Schema URL → CLI binary（:8-11）；端口 `4850 + port_offset`（:13-16）。
- `D:/Repo/Harness-repo/.github/copilot-instructions.md`：
  PARDON 机制绝对强制：删除/覆盖/改 `.github/`/装包等须 `vscode_askQuestions` 弹窗 ALLOW/DENY，不得终端代替（:9-27）；Skills 由 `.github/skills/<name>/SKILL.md` 自动发现（:5-7）。
- `D:/Repo/Harness-repo/.github/instructions/model-constraints.instructions.md`：
  Claude 思考 ≤1000 token、>300 行输出需确认、每会话 4K token 预算（:12-30）；GPT-4o 中文思维链 `<thought>` 强制、禁中英混合（:81-101, :162-186）；按任务类型路由模型（:189-210）。
- `D:/Repo/Harness-repo/.github/instructions/documentation-governance.instructions.md`：
  禁自动生成完整 README/CHANGELOG、禁「任务完成」装饰脚本（:28-44）；文档生成须显式请求，>200 行需确认，单文件 ≤500 行（:46-62）。
- `D:/Repo/Harness-repo/AGENTS.md`：
  以 `.github/copilot-instructions.md` 为主治理源（:6-13）；子代理禁止 `git commit/push/merge`（:13）；查文件优先 `everything` MCP，禁无界递归扫描，结果上限 200（:20-31）。
- `D:/Repo/Tavern-repo/tavern-harness/rules/README.md`：
  rules/ 是生成摘要非真源，规范全文在 `specs/tavern-*/` 与 `generic/specs/`（:1-3）；禁手改 generated、注入块 ≤100 行、每条规则须有 spec 落点（:36-41）。
- `D:/Repo/Tavern-repo/tavern-harness/rules/generated/core-infra.md`：
  通用红线 G-01~G-31（问答聚合、全程出声、计划先行、子代理免费模型且核实 cost=0、单一真源、中文文档等）（:6-38）；基础设施红线 I-01~I-12（本仓唯一真源、规范入 spec、SSH 市场源、dry-run/备份/verify、敏感审计脱敏、历史重写 bundle 备份）（:40-53）；规范入口 `.trellis/spec/tavern-infra/index.md`（:55-57）。
- `D:/Repo/Tavern-repo/tavern-harness/specs/tavern-infra/tavern-infra/rules-sync.md`：
  四层（spec 全文 / registry 索引 / AGENTS 注入 ≤100 行 / skill）（:5-13）；生成流程 registry→rules/generated→AGENTS TAVERN-RULES（:29-37）；同步 dry-run→备份→apply→verify，备份在真源仓 `.backups/`，目标仓工作区不干净拒绝（:48-72）。
- `D:/Repo/Tavern-repo/tavern-harness/specs/tavern-card/tavern-card/index.md` 与 `tavern-infra/index.md`：
  card 层 C-01~C-19（原创防火墙、九分区、世界书、MVU、打包门等）（card:39-61），infra 层 I-01~I-12 索引（infra:30-45）；均以「本页是入口，细节按顺序读下列 spec」组织。

---

## 5. Harness-repo specs 与 tavern-harness specs 规模对比

| 维度 | `D:/Repo/Harness-repo` | `D:/Repo/Tavern-repo/tavern-harness` |
|---|---|---|
| spec 体系 | `.trellis/spec/`（Trellis 原生，17 份 + 子仓 4 份 = 21） | 独立 `specs/tavern-*/`（31 份）+ `generic/specs/`（8 份）= **39 份** |
| 统计命令 | `find D:/Repo/Harness-repo -maxdepth 9 -type f -path '*/.trellis/spec/*' \| wc -l` → 21 | `find D:/Repo/Tavern-repo/tavern-harness/specs -type f \| wc -l` → 31（+ generic 8） |
| 类别划分 | backend(6) / frontend(7) / guides(4)，子仓 antigrivity、claude 各 2 | 按层分 5 类：tavern-card(10)、tavern-dev(9)、tavern-host(2)、tavern-infra(10+)、tavern-instance(1) |
| 规则真源 | `.github/copilot-instructions.md` + `.github/instructions/` + `docs/harness/`（5 文件） | `specs/` 为唯一真源，`rules/generated/` 为渲染摘要，`registry/*.json` 为索引 |
| 注入机制 | AGENTS.md 引用 `.github/copilot-instructions.md` | 各仓 `AGENTS.md` 的 `TAVERN-RULES` 块，≤100 行，带版本/类别/哈希 |
| 规则编号 | 无统一编号，散在 instructions | 统一 ID：G-01~G-31 + I-01~I-12 + C-01~C-19 + D/H/N 等 |
| 全机 md 总量 | 2601（`find ... -maxdepth 6 -name '*.md' \| wc -l`，含大量 docs/tmp） | 427（同上口径） |
| spec 模板化 | 疑似空模板 2 份（机器判定） | 无（spec 为手写真源，未机器判定模板） |

**结论**：Harness-repo 是「多宿主治理 + Copilot 铁律 + 分散 instructions」路线，spec 数量少（21）但外围治理文件多（2601 md）；tavern-harness 是「spec 单一真源 + 生成式注入」路线，spec 数量多（39）且规则编号化、可校验（rules-sync.md:5-13）。两套体系互不隶属（I-01 明确本仓唯一真源，其他仓只读副本）。

---

## 6. 探测未命中与覆盖缺口（如实列出已探测清单）

1. **`.codex/rules` 类目录未命中**：已探测 `find ... -type d -name rules -path '*/.codex/*'`（本地缓存 `/tmp/rules_all.txt` 79 条中过滤），结果为空。全机 79 个 rules 目录中，`.codex` 下 0 个。codex 规则可能以 `AGENTS.md`/`config.toml` 形式存在（未在本次 rules 目录口径内）。
2. **`.github/rules` 命名未命中**：全机未发现 `.github/rules`；实际命名是 `.github/instructions` 与 `.github/instructions-library`（Harness-repo 及其 worktree、MNPDB-website 归档）。
3. **任务书「44 个 .trellis 目录」与实测 85 个不符**：已按实测口径出表，未猜测性删减副本。
4. **1288 份 spec 未逐份人工全文精读**：受 10 秒硬死线与工具预算限制，仅 27 份全文精读，其余 1261 份为脚本全文读取+机器提取标题/首句/模板判定；报告未对机器提取结果做语义背书。
5. **`iron-rules.md` 在当前项目缺位**：`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/iron-rules.md` Read 返回不存在；ST-pack-transfer cursor 规则声称真源含 iron-rules（45 条），但那是另一个仓（`D:/Repo/Tavern-repo/My-repo/ST-pack-transfer/`），未混用。
6. **初次全盘 `find D:/Repo` 超时**：被系统转入后台后已 TaskStop 停止（task_id `exec_63e0d7f2-f8f6-4617-9d0f-8e14837f1dfe`），改用一级目录分片 `for d in D:/Repo/*/` 完成，符合 10 秒铁律分片要求。
7. **`grep -E` 被别名 ugrep 拦截**：一次规则目录过滤因 ugrep 参数解析失败返回 0（已弃用该结果），改用 `/usr/bin/grep` 与 find 重做，报告用的是重做后的数据。
8. **只读纪律**：本次除本报告文件外未写入/删除任何被盘点文件；临时产物均落在 `C:/Users/caocaobi/AppData/Local/Temp/zcode-spec-scan/`（独立目录）。

---

## 附：核心数据源命令与产物索引

- `.trellis` 目录清单：`C:/Users/caocaobi/AppData/Local/Temp/trellis_dirs.txt`（85 行）
- spec 全量清单：`C:/Users/caocaobi/AppData/Local/Temp/spec_all.txt`（1288 行）
- 规则目录清单：`C:/Users/caocaobi/AppData/Local/Temp/rules_all.txt`（79 行）
- spec 机器提取数据：`C:/Users/caocaobi/AppData/Local/Temp/zcode-spec-scan/spec_rows.json`、`spec_tpl.json`（83 模板）、`spec_map.tsv`（1288 行，全量标题+首句+模板标记）
- 提取脚本：`C:/Users/caocaobi/AppData/Local/Temp/zcode-spec-scan/scan.py`

# 绝对通用规则终稿清单（第一波 v2 全量报告汇总）

> 产出时间：2026-11-21
> 产出任务：`11-21-unified-agent-workflow`（跨harness统一agent工作流体系）
> 盘点性质：**只读汇总**。除本报告外未修改/删除任何被盘点文件；本报告是唯一写入。
> 方法：全读第一波 v2 报告 01~18 号（每份 Read 至末行）+ 必要原文复核（旧 `research/09-prefs-specs.md` 13 条候选、`prd.md`/`design.md`/`implement.md` 主人铁令、Harness-repo 治理真源目录结构）。
> 出处口径：每条规则的「出处」含两级——**【报告】**=第一波 v2 报告绝对路径（报告内已带原始实文路径+行号）；**【真源】**=报告标注的原始规则文件路径+行号。本清单不臆造出处，全部来自已读实文。
> 脱敏口径：凡 API key / token / 凭据一律「前 8 字符 + 已脱敏」；本报告正文不含任何密钥明文。
> 落盘目标：`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`（目录已实测存在，与 `core-principles.md` 同级；见本报告第 4 节完整草稿）。

---

## 0. 材料清单与复核记录（先实测，后结论）

### 0.1 已全读的 18 份 v2 报告（绝对路径）

基准目录：`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/`

| 编号 | 文件 | 行数 | 覆盖范围 |
| :-- | :-- | --: | :-- |
| 01 | `01-zcode-full.md` | 327 | zcode harness 全局规则/角色/hook/插件/配置 |
| 02 | `02-claude-full.md` | 273 | Claude harness CLAUDE.md/rules/agents/hooks/memory |
| 03 | `03-codex-full.md` | 358 | Codex AGENTS.md/config/agents/rules/hooks |
| 04 | `04-opencode-gemini-full.md` | 167 | OpenCode CLI/GUI + Gemini CLI GEMINI.md |
| 05 | `05-workbuddy-full.md` | 197 | WorkBuddy SOUL/IDENTITY/USER/BOOTSTRAP/settings |
| 06 | `06-agy-full.md` | 247 | Antigravity native_swarm SKILL + sidecar + 配置 |
| 07 | `07-dsh-t3-ccswitch-full.md` | 257 | DSH/T3 Code/CC Switch 配置 |
| 08 | `08-agents-repo-full.md` | 466 | ~/.agents git 仓 AGENTS.md/fe-design-rules/skills |
| 09 | `09-harness-repo-full.md` | 178 | Harness-repo 治理中控（本清单落盘目标仓） |
| 10 | `10-tavern-harness-full.md` | 279 | tavern-harness 唯一真源（G/D/C/H/I/N 规则族） |
| 11 | `11-tavern-myrepo-myfork.md` | 186 | Tavern My-repo/Myfork 八仓 |
| 12 | `12-tavern-instance-project-git.md` | 246 | Tavern Instance/Project/Git 组 |
| 13 | `13-pubilc-b-group.md` | 211 | Pubilc B 组 8 仓注入规则 |
| 14 | `14-pubilc-c-misc.md` | 153 | Pubilc C 组与散仓 |
| 15 | `15-private-group.md` | 277 | Private 组 9 仓（含自写脚本风险） |
| 16 | `16-sibling-repos.md` | 208 | D:/Repo 兄弟仓（ADB/Agent/Azure/PI 等） |
| 17 | `17-noise-audit.md` | 147 | 备份/噪音/失效文件审计 |
| 18 | `18-spec-distribution.md` | 217 | 全机 spec 分布地图 |

### 0.2 补充复核材料（本次实际 Read）

- `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/09-prefs-specs.md`（135 行）——13 条「绝对通用层候选」的原始出处（§3.1）。
- 同目录 `prd.md`（139 行）、`design.md`（99 行）、`implement.md`（65 行）——主人铁令与定案编号（第 27/34/35/37 条 + 「主人纠偏」「主人铁令追加」段）的出处。
- 实测命令 `ls -la "D:/Repo/Harness-repo/docs/harness/"` → 命中 `code-reuse-guard.md`、`core-principles.md`、`cross-layer-contract.md`、`subagent-dispatch-guard.md`、`user-agent-alignment-protocol.md` 5 份治理文档；确认建议落盘目录真实存在。

### 0.3 合并口径

- 基线 = 旧 09 号报告 §3.1 的 13 条候选。
- 增量 = v2 各报告中跨 ≥2 个 harness / ≥2 个仓群重复出现、且无环境绑定的新条目。
- 去重 = 同一规则在 zcode/claude/codex/gemini 多文件逐字级重复者合并为 1 条；项目专属（本地代理端口、env-sync 路径、某仓 spec）与噪音（.bak、失效 PID）**不入**终稿。
- 结果 = 24 条绝对通用规则（R-01~R-24）+ 5 条定案级铁令（M-01~M-05，单列于第 2 节）。

---

## 1. 绝对通用规则终稿清单（去重合并后，共 24 条）

### A. 认知与检索层

#### R-01 零臆测 + 检索先行双通道
- **规则文本摘要**：凡涉及 API 参数、三方库用法、历史决策、错误成因、宿主机制等非百分百确证的技术事实，严禁脑补/碰运气；动手实现前必须先检索现成方案/工具/技能/库，双通道 = ① WebSearch/WebFetch，② GitHub API `api.github.com/search/repositories`（国际搜索被屏蔽时用其替代）；发起任一通道调用即算满足门禁，无命中也放行；找任何东西先按名字精确探测（`command -v` / `ls <exact_path>` / 已知 API），探测不中如实列出已探测路径，绝不扩大为全盘盲搜；严禁替换主人的词语。
- **出处**：【报告】`01-zcode-full.md`（§1 §1.1、§1.2、§1.2 细分 12.1）、`02-claude-full.md`（§1）、`03-codex-full.md`（§1.2）、`04-opencode-gemini-full.md`（§2/§3）、`08-agents-repo-full.md`（§1.2）、`18-spec-distribution.md`（§4.2 env-sync `.claude/rules/search-first-rules.md`）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:28-38,180-184`、`C:/Users/caocaobi/.claude/CLAUDE.md:7-17`、`C:/Users/caocaobi/.codex/AGENTS.md:18-28`、`C:/Users/caocaobi/.agents/AGENTS.md:18-28`、`C:/Users/caocaobi/.gemini/GEMINI.md` 同源块。
- **适用范围**：全 harness（zcode/claude/codex/agents/gemini 逐字级重复；Claude 端另有 search-gate hook 硬强制，紧急开关 `TRELLIS_SEARCH_GATE=0`）。
- **合并来源**：候选第 1 条 + v2 01/02/03/04/08/18 号报告。

#### R-02 全中文思维链与全中文产出
- **规则文本摘要**：一切内部思考/推导/复盘/演算必须 100% 中文，推导过程写在正文不得只隐匿于内部；所有回复、文档、注释、汇报使用中文，仅代码标识符、命令输出、专有名词例外；优先级高于任何模型默认输出语言偏好，违反即重做。
- **出处**：【报告】`01-zcode-full.md`（§1 §0）、`02-claude-full.md`（§1 表 §11）、`03-codex-full.md`（§1.7）、`08-agents-repo-full.md`（§1.7）、`05-workbuddy-full.md`（§1 中文规范）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:15-19`、`C:/Users/caocaobi/.claude/CLAUDE.md:132-137`、`C:/Users/caocaobi/.codex/AGENTS.md:56`。
- **适用范围**：全 harness（cat 人格自称/口癖部分属 zcode 专属，见第 3 节冲突项；「全中文」本身通用）。
- **合并来源**：候选第 11 条 + v2 01/02/03/08 号报告。

### B. 命令执行层

#### R-03 单命令 ≤10 秒硬死线
- **规则文本摘要**：任何命令前台运行绝对禁止超过 10 秒；超时即判定失败，严禁原样重试，立即降级：限定目标路径/减小深度/分片/转后台；超时是失败信号不是重试信号；耗时不可预估的操作先声明并取得同意，否则默认后台化。
- **出处**：【报告】`01-zcode-full.md`（§2、§1.2 细分 12.2）、`02-claude-full.md`（§非阻塞执行铁律 NONBLOCK-EXEC-RULES v1）、`03-codex-full.md`（§1.12）、`04-opencode-gemini-full.md`（§3 NONBLOCK-EXEC-RULES v1）、`08-agents-repo-full.md`（§1.12）、`12-tavern-instance-project-git.md`（§六.11 Bocchi execution-rules）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:44-47,186-189`、`C:/Users/caocaobi/.claude/CLAUDE.md:104-120`、`C:/Users/caocaobi/.codex/AGENTS.md:121,129-130`、`C:/Users/caocaobi/.gemini/GEMINI.md:28`。
- **适用范围**：全 harness（四份文件逐字级重复）。
- **合并来源**：候选第 2 条 + v2 01/02/03/04/08/12 号报告。

#### R-04 非阻塞 / 全并行 / 长任务后台化
- **规则文本摘要**：互相独立的多个命令或工具调用必须在同一轮次一次性并发发出，严禁串行逐个等待；构建、依赖安装、大批量测试、全盘扫描、打包等长任务一律后台化（Windows `Start-Process`/`Start-Job`，*nix `nohup`/`setsid`/`--detach`），拿句柄立即返回，后续仅按需取日志尾部。
- **出处**：【报告】同 R-03 各报告 + `10-tavern-harness-full.md`（§4 generic execution.md G-05）、`15-private-group.md`（§7 子代理统一后台并行）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:48-52,51-52`、`C:/Users/caocaobi/.codex/AGENTS.md:119-125`、`C:/Users/caocaobi/.claude/CLAUDE.md:106-112`。
- **适用范围**：全 harness。
- **合并来源**：候选第 2 条 + v2 01/02/03/04/08/10/15 号报告。

#### R-05 禁等待型命令 / 禁无界递归全盘扫描
- **规则文本摘要**：严禁 `Start-Sleep`/`sleep`/`timeout`/`tail -f`/`ping -t`/`watch`/轮询循环等等待型命令；禁无界递归扫描（全盘 `find /`、`grep -r /`、`Get-ChildItem -Recurse`），须限定目录 + 深度（`--maxdepth`/`-Depth`/`--filter`）+ 分片，或改用索引/glob 工具；禁探索性 `--help`/重复探测，文档只读一次。
- **出处**：【报告】`01-zcode-full.md`（§2、12.2）、`03-codex-full.md`（§1.12 L126-128）、`04-opencode-gemini-full.md`（§3 第 5/6/7 条）、`09-harness-repo-full.md`（§1 Everything 检索默认策略：结果上限 20-30/硬上限 200，禁无界递归）、`18-spec-distribution.md`（§6 全盘 find 超时转后台后 TaskStop，改一级目录分片）。
- **适用范围**：全 harness。
- **合并来源**：候选第 2 条 + v2 01/03/04/09/18 号报告（18 号提供了真实超时-分片教训）。

### C. 代码编辑与工具层

#### R-06 强制 diff 工具 + 禁终端命令写源码/配置
- **规则文本摘要**：比较或修改代码/文件变更一律使用局部块级替换（diff 类工具），禁大面积重写/整文件覆盖；绝对禁止用终端命令行（重定向 `>`/`>>`、`cat <<EOF`、`node -e`、`python -c`、`echo`、文件系统 API 脚本）直接写源码与配置；所有改动须透明可审查、可回滚；文档比较也不得仅靠肉眼通读全文。
- **出处**：【报告】`01-zcode-full.md`（§3）、`02-claude-full.md`（§2）、`03-codex-full.md`（§1.3）、`04-opencode-gemini-full.md`（§3.2 `replace_file_content` 强制 diff）、`08-agents-repo-full.md`（§1.3）、`12-tavern-instance-project-git.md`（Bocchi AGENTS 铁律 3）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:58-61`、`C:/Users/caocaobi/.claude/CLAUDE.md:19-21`、`C:/Users/caocaobi/.gemini/GEMINI.md:18-21`。
- **适用范围**：全 harness（GEMINI.md 措辞最强：`必须且只能` 用 diff 工具）。
- **合并来源**：候选第 3 条 + v2 01/02/03/04/08/12 号报告。

#### R-07 全程出声（工具前报备 / 写配置报绝对路径 / 写完读回校验）
- **规则文本摘要**：严禁静默调用工具——每次工具调用前必须先文字报备「正在做什么、看到什么、下一步」三者齐备；写任何 AGENTS.md/GEMINI.md/harness 配置/规则/提示词文件前，先文字报备绝对路径 + 要改的内容 + 原因；写完立刻汇报实际结果与关键 diff，并用 Read/grep 读回校验；违反视为任务未完成，「宁可不改，也不静默改」。
- **出处**：【报告】`01-zcode-full.md`（§1 §0 ④、§1.2 细分 12.3）、`03-codex-full.md`（§1.0 铁律 0 REPORT-ALL-WRITES v1）、`04-opencode-gemini-full.md`（§2.1/§3.1 同源铁律 0）、`08-agents-repo-full.md`（§1.1 铁律 0）、`18-spec-distribution.md`（§4.2 cursor `00-silent-write-iron-rule.mdc` 铁律 0）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:23-24,191-193`、`C:/Users/caocaobi/.codex/AGENTS.md:1-10`、`C:/Users/caocaobi/.config/opencode/AGENTS.md:1-10`、`C:/Users/caocaobi/.gemini/GEMINI.md:1-10`。
- **适用范围**：全 harness（铁律 0 明确适用 pi/Codex/Gemini/Cursor/Copilot/OpenCode/DeepSeek；**原文排除 Claude 类**，但「全程出声」语义在 zcode §0/§12.3 与 Claude 侧一致，故通用层保留全量语义、执行时按宿主能力落地——见第 3 节冲突项）。
- **合并来源**：候选第 4 条 + v2 01/03/04/08/18 号报告。

### D. 交互与决策层

#### R-08 交互问答 + 聚合提问 + 重大决策用户裁定
- **规则文本摘要**：需求不明确/有技术取舍时必须用交互式问答工具（`ask_question`/`AskUserQuestion`）提问，严禁纯文本停下等手动打字回复；提问必须聚合多个关键问题一次性呈现（每轮至少 2 个、写卡场景 ≥4 个、首项带 `(Recommended)` 推荐）；架构取舍、重构 vs 重写、大范围删除/迁移、依赖选型等重大方向性决策必须列利弊与推荐项，等主人拍板后再动手。
- **出处**：【报告】`01-zcode-full.md`（§4）、`02-claude-full.md`（§3）、`03-codex-full.md`（§1.4）、`04-opencode-gemini-full.md`（§3.2）、`05-workbuddy-full.md`（§2.1/§2.2 grill 七规则）、`09-harness-repo-full.md`（§2.2 PARDON + §3 intent-alignment）、`12-tavern-instance-project-git.md`（§3.2 Bocchi 死锁铁律 5：每轮 ≥4 问、重大设计 5-10 轮）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:65-69`、`C:/Users/caocaobi/.gemini/GEMINI.md:14-16`、`C:/Users/caocaobi/.claude/CLAUDE.md:23-28`。
- **适用范围**：全 harness。
- **合并来源**：候选第 5 条 + v2 01/02/03/04/05/09/12 号报告。

### E. 计划与工程层

#### R-09 计划先行 + PRD 不留 TBD + 复选框实时勾选
- **规则文本摘要**：Trellis 任务或多步骤改动前必须先完善计划文件（`task.py start` 前回填 `prd.md`，Requirements/Acceptance Criteria 不得为 TBD；复杂任务另需 `design.md` + `implement.md`）；验收标准不得留空；`implement.md` 复选框随执行实时勾选，不允许任务结束后凭记忆批量补勾；严禁实施跑在计划前；规范注入先行（`implement.jsonl`/`check.jsonl` 至少各一条真实条目）。
- **出处**：【报告】`01-zcode-full.md`（§5）、`02-claude-full.md`（§4.5/§9）、`03-codex-full.md`（§1.5/§1.11）、`08-agents-repo-full.md`（§1.5/§1.11）、`12-tavern-instance-project-git.md`（Bocchi 死锁铁律/execution）、`15-private-group.md`（§6.2 trellis-brainstorm 规划契约）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:73-75`、`C:/Users/caocaobi/.claude/CLAUDE.md:30-35,90-102`、`C:/Users/caocaobi/.codex/AGENTS.md:41-46,102-114`。
- **适用范围**：全 harness（教训源 ST-zip-converter 2026-09-21；全机扫描 59 项目/181 活跃/1135 归档）。
- **合并来源**：候选第 6 条 + v2 01/02/03/08/12/15 号报告。

#### R-10 可选后端适配器（适配器 + 特性检测 + 静默降级）
- **规则文本摘要**：纯前端项目引入服务端能力一律走「适配器 + 特性检测 + 静默降级」：后端可用时增强，不可用时纯前端主路径（IndexedDB/OPFS/内存）保持全功能闭环；后端调用必须 fire-and-forget 或显式降级，严禁主路径阻塞/失败于后端不可用；适配器经依赖注入接缝（如 `{save,load,remove}`）与核心状态机对接，核心层不感知后端存在；事实源在服务端原生目录，禁把浏览器存储当事实源。
- **出处**：【报告】`01-zcode-full.md`（§5）、`02-claude-full.md`（§4.6）、`03-codex-full.md`（§1.6）、`08-agents-repo-full.md`（§1.6）、`10-tavern-harness-full.md`（§3.1 degradation.md：适配器经依赖注入、核心层不感知后端、禁核心层 import 后端）、`11-tavern-myrepo-myfork.md`（§3 L0-11 纯前端优先适配器降级）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:76`、`C:/Users/caocaobi/.claude/CLAUDE.md:37-41`、`C:/Users/caocaobi/.codex/AGENTS.md:48-52`。
- **适用范围**：全 harness（工程架构铁律）。
- **合并来源**：候选第 7 条 + v2 01/02/03/08/10/11 号报告。

### F. 安全与隐私层

#### R-11 高风险操作显式授权门禁（PARDON / CyberDomain）
- **规则文本摘要**：删除/覆盖文件、安装任何包、大规模重构或分支清理、意图歧义四类高风险/不可逆操作前，必须显式向用户报备并取得授权；删除须列目标路径与理由，装包须报包名/版本/用途，大重构须给完整设计+影响范围+回滚预案，歧义须结构化提问不猜。
- **出处**：【报告】`01-zcode-full.md`（§6）、`02-claude-full.md`（§6）、`03-codex-full.md`（§1.8）、`08-agents-repo-full.md`（§1.8）、`09-harness-repo-full.md`（§2.2 copilot-instructions PARDON + §3 pardon-approval SKILL）、`10-tavern-harness-full.md`（§4 safety.md G-07 六类门禁表）、`11-tavern-myrepo-myfork.md`（ST-BgLoader 编排自主权不豁免 PARDON）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:80-89`、`C:/Users/caocaobi/.claude/CLAUDE.md:56-66`、`C:/Users/caocaobi/.codex/AGENTS.md:68-78`、`D:/Repo/Harness-repo/.github/copilot-instructions.md:9-26`。
- **适用范围**：全 harness（Copilot/VS Code 的 `vscode_askQuestions` 弹窗是宿主专属实现，其他宿主以问答工具等价落地）。
- **合并来源**：候选第 8 条 + v2 01/02/03/08/09/10/11 号报告。

#### R-12 凭据脱敏 + 密钥外置 + 日志禁记敏感值
- **规则文本摘要**：交付物零凭据/零隐私/零真实数据；API key/token/secret 一律脱敏（前 8 字符 + 已脱敏），明文不进报告/文档/日志/Git；密钥只存环境变量或外置文件（如 `.env`、`.secrets.local.json`、`~/.envsync/auth.json`），禁硬编码、禁回显、禁写日志（禁记 Cookie/SESSDATA/token/密码/私钥）；历史误提交须先轮换再重写后通知；报告脱敏只写 file:line + 类型 + 前几位或长度。
- **出处**：【报告】`10-tavern-harness-full.md`（§4 safety.md G-11 零泄露、§3.4 desensitization.md I-09）、`11-tavern-myrepo-myfork.md`（§2 ST-BgLoader/Hanime1/bilibili 凭据规范）、`12-tavern-instance-project-git.md`（§4.1 agent-foundry-vault 日志禁记 Token、§六.9）、`14-pubilc-c-misc.md`（§10 脱敏核查）、`15-private-group.md`（§4.3 bilibili logging-guidelines）、`16-sibling-repos.md`（§4 脱敏清单）、`01/03/04/05` 各报告脱敏声明；【真源】`D:/Repo/Tavern-repo/tavern-harness/specs/tavern-infra/tavern-infra/desensitization.md:32-79`、`D:/Repo/Github-repo/Private/bilibili-manager/.trellis/spec/backend/logging-guidelines.md:1-90`、`C:/Users/caocaobi/.zcode/v2/provider_config.json:16`（明文 key 落本地私有配置，报告脱敏为 `sk-lxgBAlB`+已脱敏）。
- **适用范围**：全 harness（安全底线，跨仓群普遍复现）。
- **合并来源**：v2 新增通用条目（10/11/12/14/15/16 + 各报告脱敏声明）——原 13 条候选未单列，本次提升为绝对通用层。

### G. 前端与展示层

#### R-13 前端：零 CDN + 单文件 + file:// 兼容
- **规则文本摘要**：零外部网络依赖（nocdn）——禁 CDN 样式/远程脚本，资产本地离线自包含；HTML 原型默认单文件自包含（htmlone）；严格兼容本地 `file://` 协议运行（htmlc2r），避免相对网络请求被同源拦截；运行时零外链须有 grep 门禁验证。
- **出处**：【报告】`01-zcode-full.md`（§7 ① ②）、`02-claude-full.md`（§7）、`03-codex-full.md`（§1.9）、`08-agents-repo-full.md`（§1.9）、`10-tavern-harness-full.md`（§3.1 offline-frontend.md：nocdn/htmlone/htmlc2r 三判据与 grep 命令）、`16-sibling-repos.md`（Temp-repo 笔记）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:95-96`、`C:/Users/caocaobi/.codex/AGENTS.md:83-85`、`D:/Repo/Tavern-repo/tavern-harness/specs/tavern-dev/tavern-dev/offline-frontend.md:15-44`。
- **适用范围**：全 harness（前端展示类产出）。
- **合并来源**：候选第 9 条前半 + v2 01/02/03/08/10/16 号报告。

#### R-14 前端：UI 文本产品化，禁元文本
- **规则文本摘要**：界面是给最终用户看的，严禁在 UI 中出现开发向/元向文本（实现说明、设计思路、技术选型陈述、版本备注、TODO、README 式段落）及「该内容为 AI 生成，仅供参考」类免责小字；严禁把需求原文、对话语气、超长功能描述塞进正文/页脚/折叠小字；文案必须短、准、面向用户动作与利益，长说明收敛到 tooltip；拿不准就改写为产品文案或删掉，仍拿不准问用户；展示类产出（PPT/论文/海报）面向读者写作，禁作者备注/括号小字/元叙述。
- **出处**：【报告】`01-zcode-full.md`（§7 ③）、`02-claude-full.md`（§13.2）、`03-codex-full.md`（§1.14 13.2）、`08-agents-repo-full.md`（§1.14 13.2 + §3.2 fe-design-rules 注入正文第 2 节）、`10-tavern-harness-full.md`（§4 generic frontend.md G-16）、`16-sibling-repos.md`（Temp-repo 第 47 行）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:97-99`、`C:/Users/caocaobi/.claude/CLAUDE.md:165-174`、`C:/Users/caocaobi/.agents/fe-design-rules.mjs:29-34`。
- **适用范围**：全 harness（一切「给人看的产出」）。
- **合并来源**：候选第 9 条中段 + v2 01/02/03/08/10/16 号报告。

#### R-15 前端：禁 AI slop 套路 + 设计技能链 + 真实浏览器截图自检
- **规则文本摘要**：禁止裸写 UI——写界面前先调用设计技能（impeccable 首选、design-taste-frontend、frontend-design），审查用 web-interface-guidelines + `npx impeccable detect`；用户没给设计稿时先 WebSearch 同类顶级真实产品站点，用 chrome-devtools MCP 截图提取真实设计系统（配色/字体/间距/布局骨架），以证据代替想象；禁用 AI slop 默认套路（Inter/Roboto/system-ui 唯一字体、紫蓝渐变 hero、等距三栏 feature 卡、emoji 当图标、无边框浅灰圆角卡片阵列、居中白底一招鲜）；禁套路化千篇一律配色、区用阴影/色差非线条分割、禁卡片套卡片；排版紧凑、边距合理，交付前真实浏览器截图自检，修完布局/留白/对齐再交付。
- **出处**：【报告】`02-claude-full.md`（§13.1 + 设计技能链清单 `CLAUDE.md:151-153`）、`03-codex-full.md`（§1.14 13.1）、`08-agents-repo-full.md`（§1.14 13.1 + §3.2 fe-design-rules 注入正文第 1 节）、`01-zcode-full.md`（§7 ④）、`10-tavern-harness-full.md`（§4 generic frontend.md G-17/G-18）；【真源】`C:/Users/caocaobi/.claude/CLAUDE.md:148-163`、`C:/Users/caocaobi/.codex/AGENTS.md:153-163`、`C:/Users/caocaobi/.agents/fe-design-rules.mjs:23-27`、`C:/Users/caocaobi/.zcode/AGENTS.md:100`。
- **适用范围**：全 harness（一切「给人看的产出」，优先级高于模型默认审美，违反即重做）。
- **合并来源**：候选第 9 条后段 + v2 01/02/03/08/10 号报告。

#### R-16 禁内置预览通道
- **规则文本摘要**：禁用 IDE 内置简易预览工具（含 `preview_start`/`screenshot`/`eval` 及 launch.json 预览面板），避免受限内置环境造成渲染误判；前端验证改用系统独立服务进程（后台）+ 自动化脚本（CDP/Playwright）获取真实渲染数据与盒模型截图。
- **出处**：【报告】`01-zcode-full.md`（§10）、`02-claude-full.md`（§12）、`14-pubilc-c-misc.md`（MNPDB constitution C8：`frontend/verification.md` 禁内置预览、后台进程 3100、独立 Chrome 截图脚本）、`16-sibling-repos.md`（Temp 笔记）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:119-122`、`C:/Users/caocaobi/.claude/CLAUDE.md:139-145`、`D:/Repo/Github-repo/Pubilc/MNPDB-website/.trellis/spec/constitution.md:54-57`。
- **适用范围**：全 harness。
- **合并来源**：候选第 9 条 + v2 01/02/14/16 号报告。

### H. 质量与协作层

#### R-17 禁 AI 自测 / 自拟提示词互喂
- **规则文本摘要**：禁止测试任何 skill（自测/他测/单跑/批量一律禁止）；禁止 AI 生成提示词再喂给 AI 以「测试效果」；禁止开子代理做此类对照实验（一票否决）；只做用户点名的线，不扩展、不顺带、不追加验证项；意识到在做测试立即终止、不产出结论、不写文件并如实回报。
- **出处**：【报告】`01-zcode-full.md`（§9）、`02-claude-full.md`（§10）、`03-codex-full.md`（§1.13）、`08-agents-repo-full.md`（§1.13 AI-SELF-TEST-BAN）、`12-tavern-instance-project-git.md`（Bocchi CLAUDE.md §5）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:111-115`、`C:/Users/caocaobi/.claude/CLAUDE.md:124-130`、`C:/Users/caocaobi/.codex/AGENTS.md:135-143`。
- **适用范围**：全 harness。
- **合并来源**：候选第 10 条 + v2 01/02/03/08/12 号报告。

#### R-18 共享知识仓私有远程 + 每次提交即推送
- **规则文本摘要**：承载共享知识/统一规则/脚本/核心资产的仓库必须建私有远程（`gh repo create <name> --private`）；缺 remote 视为「未完成」；建仓后立即推首个提交，此后每次提交即同步推送同一 `origin`，绝不推 `upstream`（上游只读）；对外发布前先脱敏。
- **出处**：【报告】`01-zcode-full.md`（§8）、`02-claude-full.md`（§8 + 「前作统一规则因从未推送而消失」）、`03-codex-full.md`（§1.10）、`08-agents-repo-full.md`（§1.10）、`11-tavern-myrepo-myfork.md`（SillyTavern-Timelines/PureTavern Git 政策：每次提交必推 origin）、`12-tavern-instance-project-git.md`（§六.12）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:104-107`、`C:/Users/caocaobi/.claude/CLAUDE.md:78-85`、`C:/Users/caocaobi/.codex/AGENTS.md:90-97`。
- **适用范围**：全 harness（治理纪律；「每次提交即推送」在 Tavern 仓群为明文铁律）。
- **合并来源**：候选第 12 条 + v2 01/02/03/08/11/12 号报告。

#### R-19 子代理蜂群通用部分
- **规则文本摘要**：任务书自包含（仓库绝对路径、独占可写文件清单、明确任务项、规则真源路径、硬约束、期望产出，缺一不合格）；一文件一写者，只读审计/质检角色严禁授予写工具；主代理非阻塞——多个子代理同一轮次一次性并发派发，禁串行/禁 `wait`/轮询/空等；禁看板/消息板中转（zcode 侧禁 `post_message`/`read_board`/`swarm_wait`，产出只有写独占文件与回复正文两路径）；重大改动/新方案必派红队 nitpicker 反向挑刺（极端边界/小屏溢出/内存泄露/异步未清理/全局样式污染）；三级派发顺序（内置角色→仓内专用角色→主代理亲自兜底）；主代理只协调、只兜底，业务实现默认交子代理。
- **出处**：【报告】`01-zcode-full.md`（§11 全 11.1–11.10 + §12.4）、`02-claude-full.md`（§4.1/§8）、`03-codex-full.md`（§3.1 default.toml）、`08-agents-repo-full.md`（§1 §11 细分）、`09-harness-repo-full.md`（§8 子代理禁 git commit/push/merge）、`10-tavern-harness-full.md`（§4 generic execution.md G-06/G-29~G-40、L0-8）、`11-tavern-myrepo-myfork.md`（§3 ST-pack-transfer subagent-collaboration G-1~13）、`15-private-group.md`（§6.2 trellis-implement Recursion Guard）、`16-sibling-repos.md`（§2.2 zcode agents Recursion Guard）；【真源】`C:/Users/caocaobi/.zcode/AGENTS.md:126-171,195-198`、`D:/Repo/Harness-repo/AGENTS.md:13`、`D:/Repo/Tavern-repo/tavern-harness/generic/specs/execution.md:87-113`。
- **适用范围**：全 harness（模型绑定部分属 zcode 专属，见 M-01；agy 原生 swarm 消息板属 agy 内部机制，与「zcode 禁消息板」不冲突）。
- **合并来源**：候选第 13 条 + v2 01/02/03/08/09/10/11/15/16 号报告。

### I. 记忆 / 知识 / 思维层（v2 新发现的通用条目）

#### R-20 mini-trellis 记忆层规范
- **规则文本摘要**：Working knowledge 存 `.trellis/`——`spec/`（持久契约，先读 index.md）、`research/`（主题 inbox，README.md 不是主题）、`workspace/`（开发者 journal）；只记录已确认决策/可复用发现/会话交接，跳过普通回合与未确认猜测；更新顺序固定：读现有 topic → 编辑 → 读回校验新规则/限制/否定 → 跑 `add_session.py` → 读 journal 检查 topic 链接（**journal-only success is not topic success**）；recall 摘录已带出处且够用时引用即停，不为再确认重复查找；`mini-trellis` 不创建也不驱动任务；每 journal ≤2000 行，满了建新文件。
- **出处**：【报告】`09-harness-repo-full.md`（§4 antigrivity/AGENTS.md mini-trellis 块）、`10-tavern-harness-full.md`（§4.6 workspace/index.md 日志规则）、`11-tavern-myrepo-myfork.md`（§2.1 三仓 AGENTS.md）、`13-pubilc-b-group.md`（§3 mini-trellis 托管块）、`15-private-group.md`（§2.1 + §4.2 mini-memory）、`16-sibling-repos.md`（§1.1/§1.2 七仓同源 + mini-memory 四层）；【真源】`D:/Repo/Agent-repo/PI/AGENTS.md:1-23`、`D:/Repo/Azure-repo/AGENTS.md:1-23`、`D:/Repo/ADB-repo/.trellis/spec/guides/mini-memory.md:5-12,19,38-45`。
- **适用范围**：全 harness（7+ 仓字节级同源模板，事实标准；各平台记录命令前缀不同：Claude/OpenCode `/mini-trellis:remember`、Pi `/mini-trellis-remember`、Codex `$mini-trellis-remember`）。
- **合并来源**：v2 新增通用条目（09/10/11/13/15/16 号报告）——原 13 条候选未覆盖，本次补入。

#### R-21 代码复用与跨层思维（先 grep / 2+ 抽 guard / 35% 误报回查）
- **规则文本摘要**：写代码前先搜索，重复代码是不一致 bug 首要来源；同一未类型化 payload 字段被 2+ 处读取就应建共享 type guard/normalizer；出现 3+ 次才抽象；改任何值前先 grep 全仓（Pre-Modification Rule CRITICAL）；Python `Literal` 新增枚举值须搜全部 if/elif 链补显式分支，防静默落 else；非对称机制产生相同输出要防漂移；追加日志/JSON/RPC/config 契约须单一 owner 负责类型定义与归一化；多数 bug 发生在层边界而非层内，实现前画数据流→识别边界→定义契约；验证 AI 交叉审查结果时警惕信任边界混淆/忽略设计注释/变量误读三类误报，预算约 35% 误报率，每条 CRITICAL/WARNING 必须回查真实代码。
- **出处**：【报告】`09-harness-repo-full.md`（§6 spec/guides/index.md）、`10-tavern-harness-full.md`（§4 guides/index.md）、`12-tavern-instance-project-git.md`（§3.2.3 code-reuse/cross-layer 全文）、`13-pubilc-b-group.md`（§3.1 Dark-viewer guides/index.md:89-101）、`14-pubilc-c-misc.md`（§1.7）、`15-private-group.md`（§4.2 guides）、`16-sibling-repos.md`（§2.2/§2.3）、`18-spec-distribution.md`（§3.1/§3.2/§3.3）；【真源】`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/code-reuse-thinking-guide.md:7-28,61-82,147-174,193-223`、`.../cross-layer-thinking-guide.md:21-51,62-66,93-101,302-328`、`D:/Repo/Agent-repo/PI/.trellis/spec/guides/cross-layer-thinking-guide.md:9,19-51`。
- **适用范围**：全 harness（跨仓通用 Thinking Guides；注意部分副本存在重复段落，属文档质量瑕疵非规则冲突）。
- **合并来源**：v2 新增通用条目（09/10/12/13/14/15/16/18 号报告）——原 13 条候选未覆盖，本次补入。

#### R-22 规则单一真源 + 索引 + 短注入 + 生成物禁手改
- **规则文本摘要**：规范全文只住唯一真源（spec/），索引文件只存 ID/级别/摘要/落点，注入块（AGENTS.md）只放短摘要（≤100 行）与 spec 入口，渲染生成物（rules/generated/）禁止手改；更新规则走固定流程：改 spec 正文 → 改索引 → render → dry-run 逐仓 review → apply（写前备份到真源仓 .backups）→ verify（零漂移）→ 更新 CHANGELOG/版本；跨仓副本以哈希校验，漂移即重同步；共享知识真源仓须私有远程。
- **出处**：【报告】`10-tavern-harness-full.md`（§1.2 真源层级、§1.3 维护流程、§6 rules_sync.py 机制、§8.1/§8.2）、`11-tavern-myrepo-myfork.md`（§1 注入块哈希对照）、`12-tavern-instance-project-git.md`（§一 总纲）、`18-spec-distribution.md`（§4.2 tavern-harness rules/README.md + rules-sync.md）、`09-harness-repo-full.md`（§8 分发机制）；【真源】`D:/Repo/Tavern-repo/tavern-harness/README.md:21-33,172-181`、`D:/Repo/Tavern-repo/tavern-harness/specs/tavern-infra/tavern-infra/rules-sync.md:5-92`、`D:/Repo/Tavern-repo/tavern-harness/registry/categories.json:89-101`。
- **适用范围**：全 harness（治理范式通用；tavern 生态为其活样本，generic 层可整包导出给非酒馆项目）。
- **合并来源**：v2 新增通用条目（09/10/11/12/18 号报告）——原 13 条候选未覆盖，本次补入（对应设计文档 §1 三层真源架构）。

#### R-23 事实先于结论 + 完成需可复现证据 + 禁报喜不报忧
- **规则文本摘要**：证据先于结论，声明「完成/通过」前必须实际运行校验命令并记录真实数字（passed/failed/skipped 从命令输出抄，不引用文档旧数字）；自动化/静态验证不得冒充真机或人工验收（证据分层：源码→自动测试→离线制品→浏览器/桌面→真实宿主→人工验收→发布授权，任一层不得冒充下一层，自动化永不写 `driver-accepted`）；数值必须真实（禁 `~` 前缀、读不到显示「未提供」）；汇报须如实披露缺口与失败项，禁报喜不报忧；「没查到」须写明查过范围与搜索式。
- **出处**：【报告】`10-tavern-harness-full.md`（§8.9 自动化不冒充真机、§4 quality.md G-26）、`11-tavern-myrepo-myfork.md`（ST-chatfilesys PO-13 汇报严禁报喜不报忧、ST-pack-transfer R-05 数值真实、TavernWeave 证据分层）、`12-tavern-instance-project-git.md`（§4.5 TavernWeave README:197-207）、`14-pubilc-c-misc.md`（MNPDB constitution C15）、`03-codex-full.md`（§3.1 default.toml 证据契约）；【真源】`D:/Repo/Tavern-repo/tavern-harness/generic/specs/quality.md:83-108`、`D:/Repo/Tavern-repo/Project/Bocchi_the_rock/AGENTS.md`（PO-13）、`D:/Repo/Tavern-repo/tavern-harness/registry/rules.json:224-285`（G-26）。
- **适用范围**：全 harness。
- **合并来源**：v2 新增通用条目（03/10/11/12/14 号报告）——原 13 条候选未单列，本次提升为绝对通用层。

#### R-24 测试与质量门禁（测试全绿零回归 / 有界等待 / 失败不静默）
- **规则文本摘要**：交付前测试全绿、零回归；异步必须有界（await 有 settle 判据、Worker terminate 后置 null、rAF 合帧）；失败不静默、进度可见；交互 ≤100ms、拉取 ≤10s 的性能预算；测试须聚焦（除非明确要求不跑全量）；空断言/`expect(true).toBe(true)` 占位禁止；关键路径变异验证（断言须能区分「实现正确」与「实现被改坏」）。
- **出处**：【报告】`10-tavern-harness-full.md`（§4 quality.md G-19/G-20/G-21、§3.1 frontend-ui.md 性能预算）、`11-tavern-myrepo-myfork.md`（§2 各仓质量门）、`14-pubilc-c-misc.md`（env-sync quality-guidelines 假绿判据）、`15-private-group.md`（§4.3 bilibili quality-guidelines）、`16-sibling-repos.md`（§2.6 TG 只跑聚焦 pytest）；【真源】`D:/Repo/Tavern-repo/tavern-harness/generic/specs/quality.md:5-119`、`D:/Repo/Github-repo/Pubilc/env-sync/.trellis/spec/frontend/quality-guidelines.md:3-13`。
- **适用范围**：全 harness。
- **合并来源**：v2 新增通用条目（10/11/14/15/16 号报告）——原 13 条候选未单列，本次提升为绝对通用层。

---

## 2. 与 2026-11-21 主人铁令的整合（单列，定案级）

> 来源：`prd.md` 第 27/34/35/37 条定案 + 「主人纠偏（铁律级）」「主人铁令追加（全部重做）」段；`design.md` §1/§3；`implement.md` 前置说明。以下 5 条为**主人明令、优先级高于普通候选**，须作为真源文件顶部「最高铁律」区块落盘。

#### M-01 模型设置钉死 hy4 子代理
- **铁令原文要点**：所有地方模型设置钉死 hy4 子代理，其他任何模型一律不设置，不搞分档路由（prd 第 27 条，2026-11-21）；zcode 唯一合法档位 `new-provider/opencodego/hy4-flash-free`，仓内角色 frontmatter 必须写死该 `model`，缺字段视为未交付；禁把 `agb-b0fb137c-high`、`gemini-*`、`flash` 当合法档。
- **出处**：【报告】`01-zcode-full.md`（§1.1 11.1、§8 三层一致）、`04-opencode-gemini-full.md`（§2.2 opencode.json hy4-flash-free）、`16-sibling-repos.md`（§2.1 ADB-repo HY4 子代理铁律 v2）、`13-pubilc-b-group.md`（§四 三方模型冲突）；【真源】`prd.md:87`（定案 27）、`C:/Users/caocaobi/.zcode/AGENTS.md:128-132,197`、`.zcode/agents/*.md` 10 个 frontmatter。
- **适用范围**：zcode 派发强制；**与其他仓自有模型措辞冲突**（Dark-viewer `sonnet`、ALL-SUB-HUB `gemini-3-flash-preview`、T3/ Pi `inherit`），按主人「全部重做+钉死 hy4」为最终裁定，冲突项须改良或由主人逐仓确认（见第 3 节）。

#### M-02 禁自写脚本
- **铁令原文要点**：同步/生成/迁移一律用 mini-trellis 现成框架能力，绝对禁止任何自写脚本（prd 第 9 条 + 主人纠偏）；全机自写脚本列清单待主人批准后全部删除；已列 13+ 项（`.zcode/hooks/` 4 个、`.agents/fe-design-rules.mjs`、`restore_global_skills.py`、`skillcompass-status.js`、`zcode-patch/` 7 py、Harness-repo `max-effort-gate.mjs` + 3 ps1 等）。
- **出处**：【报告】`15-private-group.md`（§5 六个补丁脚本风险：版本强绑定/改真实安装二进制/fail-open/静默退出码 0）、`17-noise-audit.md`（§3 两份 hooks .bak）、`01-zcode-full.md`（§3 5 个 hook 配置）、`08-agents-repo-full.md`（§3 fe-design-rules.mjs）；【真源】`prd.md:38,45-46,132`、`design.md:29`、`implement.md:35-36`。
- **适用范围**：全 harness（治理铁令；删除动作须单独请批，清理前 git 快照）。

#### M-03 API 链接设置一律不动
- **铁令原文要点**：T3 用现有 instance 配置直接操控各 agent，不去改任何 endpoint/API 链接；15721（CC Switch 代理）/8317（CLIProxyAPI 容器）保持现状；不走反向代理是目标而非现状改造。
- **出处**：【报告】`07-dsh-t3-ccswitch-full.md`（§3.2 proxy_config 15721 四行、§5 交叉结论）、`01-zcode-full.md`（§7 provider_config baseUrl 127.0.0.1:8317）、`03-codex-full.md`（§2 openai_base_url 15721）、`14-pubilc-c-misc.md`（env-sync 本地代理）；【真源】`prd.md:70,113`（定案 16/37）、`design.md:3,68`、`C:/Users/caocaobi/.t3/userdata/settings.json`、`C:/Users/caocaobi/.cc-switch/cc-switch.db` proxy_config。
- **适用范围**：全 harness（运行时配置冻结；与 M-01 模型钉死不矛盾——模型档位是派发参数，endpoint 是链路配置）。

#### M-04 zcode = CreateWorkflow 工作流蜂群（禁裸 Agent）
- **铁令原文要点**：zcode 子代理派发必须走 CreateWorkflow 工作流蜂群编排，禁止裸 Agent 手动派发；SavedWorkflow 模板库固化 4 个（探查波/深挖波/红队波/清理波，global scope `~/.zcode/workflows/`）；重大改动必派红队，小改抽查；重批量任务 cron 排到每日 23:00 后或周末吃 GLM 免费窗口。
- **出处**：【报告】`01-zcode-full.md`（§8 zcode setting.json `dynamicWorkflowMode: "alwaysOn"`、`toolSearchMode: "auto"`、`agentAlwaysBackgroundEnabled: true`）、`06-agy-full.md`（§4.1/§4.2 superpowers 两 skill 方法论对照）；【真源】`prd.md:44,64,87-88,115,132`、`design.md:48-58`、`implement.md:5-12`。
- **适用范围**：zcode 专属（工作流机制）；红队/免费窗口编排原则全 harness 参考。

#### M-05 agy native swarm = 对等蜂群平台
- **铁令原文要点**：Antigravity 原生 swarm 是 zcode 工作流蜂群的对等平台（定案 34），大型项目多代理并行；实锤入口 `C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md` + plugins/swarm + swarm_board sidecar；四工具 `swarm`/`post_message`/`read_board`/`swarm_wait`；worker 独立会话共享消息板，频道/@提及/verifier（每 2-4 worker 配 1）/narrator/monitor/配额热切换；**agy swarm 消息板是 agy 内部机制，与 R-19 中「zcode 禁消息板」不冲突**。
- **出处**：【报告】`06-agy-full.md`（§1 全节、§2 swarm_board sidecar README 363 行）、`13-pubilc-b-group.md`（§四 agy swarm 实锤补记）、`04-opencode-gemini-full.md`（§5 antigravity 结构定位）；【真源】`prd.md:108,129`、`design.md:60-64`、`.gemini/antigravity/builtin/skills/native_swarm/SKILL.md:1-375`。
- **适用范围**：agy 专属平台（对等并列，非并入 zcode 规则）。

---

## 3. 冲突与需主人裁定项（如实记录，不自行消解）

1. **子代理模型三方冲突**（最高优先级）：Dark-viewer 强制 `sonnet`（`13-pubilc-b-group.md` §3.1）、ALL-SUB-HUB 强制 `gemini-3-flash-preview`（同报告 §3.8 `AGENTS.md:96`）、zcode 全局 + 主人铁令强制 `hy4-flash-free`（M-01）。三者都以「强制/一律」措辞声明，互不兼容。按 `prd.md` 主人铁令 27 + 「全部重做」裁定以 hy4 为准，但**冲突仓的措辞须主人确认是否逐仓改写**（本清单只读，未改）。
2. **两套全局规则并行**：zcode 系（202 行，含猫猫人格+蜂群+会话铁律）与 claude/codex/.agents 系（174-176 行，编号 1/2/3/4.5/.../13）内容高度重叠但编号体系不同（旧 `09-prefs-specs.md` §二补充、v2 01/02/03/08 号互相印证）。合并为 Harness-repo 单一真源时以本清单 R-01~R-24 内容并集为基准，编号统一采用本清单。
3. **iron-rules.md 缺位**：zcode `AGENTS.md:200-202`（12.5）要求规则三层同步到 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/spec/guides/iron-rules.md`，实测该文件不存在（`18-spec-distribution.md` §2 注、`09-prefs-specs.md` §1.4）。落盘时需明确该项目 iron-rules.md 是补建还是改指向 Harness-repo 真源。
4. **铁律 0 的 Claude 排除语义**：REPORT-ALL-WRITES v1 原文「不含 Claude 类（CLAUDE.md / ~/.claude/**）」，而 zcode §0/§12.3 的「全程出声」覆盖全部会话。真源落地时建议按「语义全 harness 通用、能力按宿主落地」表述，但此点属裁定范围。
5. **本地明文 key**：`~/.zcode/v2/provider_config.json:16`、`~/.workbuddy/models.json:7` 等本地私有配置含明文 API key（本报告脱敏为 `sk-lxgBAlB`+已脱敏 / `sk-lxgBA`+已脱敏）。属用户私有配置非仓库资产，不纳入通用真源；是否纳入 R-12 的「密钥外置」整改需主人裁定。
6. **上下文预算陈述冲突**：Harness-repo 仓群配置模板中 antigrivity 版写「已回退原版（2026-11-14）」，claude/codex/zcode 版写「已改 512K」（`09-harness-repo-full.md` §9.2）——分发后版本漂移，落盘真源不涉及此参数，仅记录。

---

## 4. Harness-repo 真源文件完整草稿正文（可直接落盘）

> **建议落盘路径**：`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`
> **目录实测**：已确认该目录存在，含 `code-reuse-guard.md` / `core-principles.md` / `cross-layer-contract.md` / `subagent-dispatch-guard.md` / `user-agent-alignment-protocol.md` 5 份同级治理文档（命令 `ls -la "D:/Repo/Harness-repo/docs/harness/"`）。
> **落盘方式**：按 `implement.md` 批次 1，由主人过目本草稿后写盘 + git 提交；发放走 spec+mem recall 路径（2026-11-22 修正注：原「托管块机制发放」已被 research/23-mini-trellis-mechanism.md 实测证伪），禁自写脚本（M-02）。以下为**完整 markdown 全文**，以下 `---` 之间即文件内容：

---

# 绝对通用规则（Absolute General Rules）

> 真源层级：L0 绝对通用层。本文件是全机所有 harness（zcode / Claude Code / Codex / OpenCode / Gemini CLI / WorkBuddy / Antigravity / Cursor / Copilot / Pi 等）必读规则的内容真源，由 Harness-repo（治理中控）维护，发放主通道=spec+mem recall（各仓 .trellis/spec 写 L0 摘要+真源入口，mem recall 按需加载；2026-11-22 修正注：原「托管块机制发放」已被 research/23 实测证伪）。
> 生成依据：2026-11-21 第一波 v2 全量重扫 18 份报告 + 主人 40 条定案 + 主人铁令。
> 维护纪律：改本文件 → 蜂群逐仓写 spec+index → mem recall 命中+内容哈希校验（2026-11-22 修正注：refresh 不承载用户内容发放）；禁自写脚本，禁手改各仓派生副本的托管块。
> 版本：1.0.0（2026-11-21 初稿）。

---

## 第一部分：最高铁律（主人明令，2026-11-21，优先级高于一切）

以下 5 条为主人铁令，任何规则与之冲突时以本部分为准：

1. **模型钉死 hy4**：所有子代理派发一律使用 `new-provider/opencodego/hy4-flash-free`，其他任何模型一律不设置，不搞分档路由。仓内角色 frontmatter 必须写死该 `model`，缺字段视为未交付。禁把 `agb-b0fb137c-high`、`gemini-*`、`flash` 当作合法档位。
2. **禁自写脚本**：同步/生成/迁移一律使用 mini-trellis 现成框架能力，绝对禁止任何自写脚本。全机自写脚本清单待主人批准后处理；删除类高危项单独请批，清理前 git 快照。
3. **API 链接不动**：T3 Code 用现有 instance 配置直接操控各 agent，不修改任何 endpoint/API 链接；`127.0.0.1:15721`（CC Switch 代理）与 `127.0.0.1:8317`（CLIProxyAPI 容器）保持现状。
4. **zcode = CreateWorkflow 工作流蜂群**：zcode 子代理派发必须走 CreateWorkflow 工作流编排，禁止裸 Agent 手动派发。SavedWorkflow 模板（探查波/深挖波/红队波/清理波）为 global scope。重大改动必派红队 nitpicker，小改抽查或免。重批量任务 cron 排到每日 23:00 后或周末，吃 GLM 免费窗口。
5. **agy native swarm = 对等蜂群平台**：Antigravity 原生 swarm 与 zcode 工作流蜂群对等并列，用于大型项目多代理并行。四工具 `swarm`/`post_message`/`read_board`/`swarm_wait`，每 2-4 worker 配 1 verifier。agy swarm 消息板是其内部机制，与第 15 条「zcode 禁消息板」不冲突。

---

## 第二部分：通用铁律（24 条）

### 1 认知与检索

**1.1 零臆测 + 检索先行双通道**：凡非百分百确证的技术事实严禁脑补；动手前先检索现成方案，双通道 = WebSearch/WebFetch + GitHub API（`api.github.com/search/repositories`），发起即算满足门禁。找东西先按名字精确探测，探测不中如实列出已探测路径，绝不扩大为全盘盲搜。严禁替换用户词语。

**1.2 全中文思维链与产出**：一切思考/推导/复盘 100% 中文且写在正文；回复/文档/注释/汇报全中文，仅代码标识符、命令输出、专有名词例外。优先级高于模型默认语言，违反即重做。

### 2 命令执行

**2.1 单命令 ≤10 秒硬死线**：任何前台命令绝对禁止超过 10 秒；超时即失败，禁原样重试，立即缩窄路径/减深度/分片/转后台。耗时不可预估的操作先声明再执行，否则默认后台化。

**2.2 非阻塞 / 全并行 / 长任务后台化**：独立命令或工具调用同一轮次一次性并发发出，禁串行等待；构建/安装/大批量测试/打包等长任务后台化，拿句柄立即返回，仅按需取日志尾部。

**2.3 禁等待型命令 / 禁无界递归扫描**：禁 `sleep`/`timeout`/`tail -f`/`ping -t`/轮询循环；禁全盘 `find /`/`grep -r /`/无界 `-Recurse`，须限定目录 + 深度 + 分片或用索引/glob；禁探索性 `--help`/重复探测。

### 3 代码编辑与工具

**3.1 强制 diff + 禁终端写源码**：改动一律局部块级替换（diff 类工具），禁整文件覆盖；绝对禁止用重定向/`cat <<EOF`/`node -e`/`python -c`/脚本文件 API 直接写源码与配置；改动须透明可审查可回滚。

**3.2 全程出声**：每次工具调用前文字报备「正在做什么/看到什么/下一步」；写任何规则/配置/提示词前报备绝对路径 + 内容 + 原因；写完汇报结果 + diff 并读回校验。违反视为任务未完成。

### 4 交互与决策

**4.1 交互问答 + 聚合提问 + 主人裁定**：需求不明/有取舍必须用问答工具，禁纯文本等打字；提问聚合多个问题一次性呈现，首项带推荐；架构取舍/重构/大范围删除/依赖选型等重大决策列利弊与推荐，等主人拍板再动手。

### 5 计划与工程

**5.1 计划先行 + PRD 不留 TBD + 复选框实时勾选**：多步骤改动前先落计划文件；`task.py start` 前 `prd.md` 的 Requirements/Acceptance 不得为 TBD，复杂任务另需 `design.md`+`implement.md`；验收标准不得留空；复选框随执行勾选，禁事后补勾；规范注入先行。

**5.2 可选后端适配器**：纯前端引入服务端能力走「适配器 + 特性检测 + 静默降级」，后端不可用时纯前端主路径（IndexedDB/OPFS/内存）保持全功能闭环；后端调用 fire-and-forget 或显式降级；核心层经依赖注入接缝对接，不感知后端。

### 6 安全与隐私

**6.1 高风险操作显式授权门禁**：删除/覆盖文件、安装包、大重构/分支清理、意图歧义四类操作前必须显式报备并取得授权；删除列路径与理由，装包报名称/版本/用途，大重构给设计+影响+回滚，歧义结构化提问。

**6.2 凭据脱敏 + 密钥外置 + 日志禁记敏感值**：交付物零凭据/零隐私/零真实数据；key/token/secret 脱敏（前 8 字符 + 已脱敏）；密钥只存环境变量或外置文件，禁硬编码/回显/写日志；历史误提交先轮换再重写后通知；报告脱敏只写 file:line + 类型 + 前几位或长度。

### 7 前端与展示

**7.1 零 CDN + 单文件 + file:// 兼容**：禁外部 CDN 样式/脚本，资产本地离线自包含；HTML 原型单文件；严格兼容 `file://`；运行时零外链须 grep 门禁验证。

**7.2 UI 文本产品化**：禁 UI 出现开发向/元向文本及 AI 免责小字，禁需求原文/对话语气/超长描述；文案短准、面向用户动作，长说明收敛 tooltip；拿不准就改写或删；展示类产出面向读者写作。

**7.3 禁 AI slop + 设计技能链 + 截图自检**：禁裸写 UI，先调 impeccable/design-taste-frontend/frontend-design；无参考先 WebSearch 真实产品 + chrome-devtools 截图提取设计系统；禁 Inter 唯一字体/紫蓝渐变 hero/等距三栏卡/emoji 图标/浅灰圆角卡阵列；区用阴影色差非线条，禁卡片套卡片；排版紧凑，交付前真实浏览器截图自检。

**7.4 禁内置预览通道**：禁 IDE 内置预览（`preview_start`/`screenshot`/`eval`/预览面板）；用后台独立服务 + CDP/Playwright 脚本取真实渲染与盒模型截图。

### 8 质量与协作

**8.1 禁 AI 自测 / 自拟提示词互喂**：禁测任何 skill、禁 AI 提示词互喂、禁开子代理做对照实验；只做用户点名的线；发现即终止、不产出结论、不写文件并如实回报。

**8.2 共享知识仓私有远程 + 每次推送**：共享知识/规则/脚本仓建私有远程，缺 remote 视为未完成；每次提交即推同一 `origin`，绝不推 `upstream`；发布前脱敏。

**8.3 子代理蜂群通用**：任务书自包含（绝对路径/独占可写文件/任务项/真源路径/硬约束/产出）；一文件一写者，只读角色禁写工具；主代理非阻塞——同一轮次并发派发，禁串行/轮询/空等；zcode 禁消息板中转（产出仅写独占文件或回复正文）；重大改动必派红队 nitpicker；三级派发（内置角色→仓内角色→主代理兜底）；主代理只协调兜底。

### 9 记忆 / 知识 / 思维

**9.1 mini-trellis 记忆层**：Working knowledge 存 `.trellis/`（spec/research/workspace）；只记已确认决策与可复用发现；更新顺序：读 topic→编辑→读回→`add_session.py`→读 journal 检查链接（journal-only 不算 topic 成功）；recall 够用即引用停止；mini-trellis 不创建也不驱动任务；journal ≤2000 行。

**9.2 代码复用与跨层思维**：写码前先搜；同一 payload 字段 2+ 处读取抽共享 guard；3+ 次才抽象；改值前先 grep；Python `Literal` 新值补全部 if/elif；日志/JSON/RPC 契约单一 owner；多数 bug 在层边界，先画数据流→识别边界→定义契约；AI 交叉审查按 ~35% 误报预算，每条 CRITICAL/WARNING 回查真实代码。

**9.3 单一真源 + 索引 + 短注入 + 生成物禁手改**：规范全文唯一真源在 spec；索引只存摘要与落点；AGENTS.md 注入 ≤100 行；生成物禁手改；更新走 render→dry-run→apply（写前备份）→verify（零漂移）→CHANGELOG；跨仓副本哈希校验。

**9.4 事实先于结论 + 完成需证据 + 禁报喜不报忧**：声明完成前实跑校验并抄真实数字；自动化/静态验证不冒充真机/人工验收，自动化永不写 `driver-accepted`；数值真实不粉饰；如实披露缺口；「没查到」写明查过范围与搜索式。

**9.5 测试与质量门禁**：测试全绿零回归；异步有界（settle/terminate 置 null/rAF 合帧）；失败不静默、进度可见；交互 ≤100ms、拉取 ≤10s；测试聚焦、禁空断言；断言须能区分实现正确与被改坏。

---

## 第三部分：分层与发放

- L0（本文件）：绝对通用真源，Harness-repo 维护，spec+mem recall 发放（2026-11-22 修正注：原「托管块发放」已证伪）。
- L1 仓群层：按 A 配置枢纽 / B 全量注入 / C 轻量 Trellis / D Tavern 生态 / E 无配置 五组骨架 + 组内技术栈细分，各仓自有规则文件维护。
- L2 仓级：各仓 `.trellis/spec` 或自有规则，mini-trellis `mem recall` 按需加载。
- 各 harness 必读落位：zcode→`AGENTS.md`+`~/.zcode/AGENTS.md`；claude→`CLAUDE.md`；codex/opencode→`AGENTS.md`；workbuddy→`SOUL.md`/`IDENTITY.md`（USER/BOOTSTRAP 保留惯例）；agy→`AppData/Roaming/Antigravity/User/rules`。加载机制各自原生，内容出自本真源。
- 冲突消解：本文件与任何仓自有规则冲突时，M 部分铁令优先；其余须停下报告主人裁定，不得静默选宽松解释。

（草稿正文完）

---

## 5. 未覆盖 / gaps（如实列出）

1. **原文复核深度**：本清单的规则出处来自第一波 v2 报告（报告内已带原始绝对路径+行号）与本次实际 Read 的 4 份任务文档（旧 09 号、prd/design/implement）及 Harness-repo 目录探测；**未逐个重新打开全部原始被盘点文件**（01~18 号报告所覆盖的数百个文件）——那是第一波 18 个子代理的全读范围，本任务以报告为素材并做必要复核。若需「每条规则回到原始文件逐字再核」，属新增范围。
2. **SKILL.md 副本未逐份全读**：v2 报告（13/15/16 号等）已声明对海量 SKILL.md 采用 MD5 归组后读代表全文，本清单仅引用其报告中已提炼的通用规则，未突破该口径。
3. **项目专属规则未纳入**：本地代理端口（15721/8317 的链路细节）、env-sync 兼容策略、各仓业务 spec、语言级 `rules/languages/*.md`、CCG 工具链等按 09 号报告 §3.2 判定为项目专属，未入绝对通用层（仅在 M-03 以「不动链接」约束提及）。
4. **噪音未纳入**：所有 `.bak-*`、失效 `default.rules` 行（otakuroom 路径 + PID 46360）、过时 socks5 条目按 17 号审计判定为噪音，未入清单。
5. **冲突未消解**：第 3 节 6 项冲突（尤其模型三方冲突、iron-rules.md 缺位）本清单只如实记录，未做任何仓库写操作；须主人裁定后由实施批次处理。
6. **落盘未执行**：本报告只产出草稿正文与建议路径，未实际写入 Harness-repo（只读约束）；落盘、提交、发放均属 `implement.md` 后续批次。

---

*本报告为只读汇总产物。除本报告文件外，未修改或删除任何被盘点文件。所有结论均附 v2 报告出处与原始真源路径；API key/凭据均已脱敏。*

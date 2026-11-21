# 13 · Google Antigravity Swarm / 多代理编排深度探查

- 探查日期：2026-11-21
- 探查对象：本机并存的两套 Antigravity（`antigravity` 主机运行时 + `Antigravity IDE`）
- 性质：只读探查；唯一写入为目标目录内解包的 asar 内容与本报告
- 结论一句话：主人是对的——agy 确实原生内置 swarm 多代理编排；本机 `.gemini/antigravity/builtin/` 下存在完整的原生 swarm 实现（skill + 插件 + sidecar 看板），此前配置层探查只命中开关键（`agentOrchestrationLimits`、`searchSubagent`、`hydraFusion`、`ensemble`），故未命中真正实现体。

---

## 0. 版本与安装体事实（实测）

| 项 | 值 | 出处 |
|---|---|---|
| 主机运行时安装目录 | `C:/Users/caocaobi/AppData/Local/Programs/antigravity/` | `ls -la` 实测 |
| 主机运行时 `version` 文件内容 | `44.9.1` | `cat .../antigravity/version` |
| IDE 安装目录 | `C:/Users/caocaobi/AppData/Local/Programs/Antigravity IDE/` | `ls -la` 实测 |
| IDE `package.json` version | `1.107.0` | `.../Antigravity IDE/resources/app/package.json:3` |
| IDE `product.json` 中的版本号 | 含 `2.7.0`（与任务描述「IDE 2.7.0」相符） | `grep -oE '"version"...\|2\.7\.0'` 命中 `.../product.json` |
| 全局配置根 | `C:/Users/caocaobi/.gemini/antigravity/` | `ls` 实测 |

> 说明：任务描述里的「Antigravity 2.34.0」在本机未找到同名版本文件；主机安装体 `version` 标记为 `44.9.1`，IDE `product.json` 含 `2.7.0`。此处如实列出，不做猜测性对齐。

---

## 1. 决定性证据：本机内置原生 swarm 实现（此前探查未命中的部分）

此前探查只查了 Roaming 配置层，没查 `.gemini/antigravity/builtin/`，所以漏掉了实现体。实测目录清单：

```
C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md
C:/Users/caocaobi/.gemini/antigravity/builtin/skills/swarm_monitor/SKILL.md
C:/Users/caocaobi/.gemini/antigravity/builtin/skills/swarm_narrator/SKILL.md
C:/Users/caocaobi/.gemini/antigravity/builtin/skills/swarm_pane/SKILL.md
C:/Users/caocaobi/.gemini/antigravity/builtin/plugins/swarm/plugin.json
C:/Users/caocaobi/.gemini/antigravity/builtin/plugins/swarm/README.md
C:/Users/caocaobi/.gemini/antigravity/builtin/plugins/swarm/sidecars/swarm_board/{app.js,channels.mjs,hive.js,main.mjs,index.html,sidecar.json,...}
```

（出处：命令 `find "C:/Users/caocaobi/.gemini/antigravity/builtin/skills" -maxdepth 2 -iname "*swarm*"` 与 `find .../builtin/plugins/swarm -maxdepth 3 -type f`）

### 1.1 `native_swarm` SKILL.md 全文要点（出处：`C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md`，行号如下）

- `:2-8` frontmatter：`name: swarm`，描述 "(Preview & Quota Heavy) Run a swarm: several agents working in parallel on one task, each in its own conversation, collaborating through a shared message board."，且 `disable-model-invocation: true`（只能由用户显式触发，模型不能自作主张开 swarm）。
- `:14-19` 角色定义：coordinator（用户只跟协调者说话），workers 各自独立会话，通过共享消息板协作。
- `:21-28` 四个原生工具：`swarm`（status/models/add/model/kill/title）、`post_message`（派活）、`read_board`（读板）、`swarm_wait`（无成本休眠等待，禁止轮询）。
- `:30-44` 纪律：协调者不做技术活；调查、研究、构建/测试、同步、上传、审查修复都交给 worker。
- `:48-56` 规模规则：先按"不冲突"拆分（一文件/一目标/一问题一个 worker），每 2–4 个 worker 配 1 个 verifier；并明确 "every worker costs tokens"。
- `:84-114` 可选 narrator（叙述者，维护用户 Overview）与 monitor（停滞监视器）worker，分别对应 `swarm_narrator` / `swarm_monitor` skill，协调者自己不加载这两个 skill。
- `:122-129` worker 命名与批量：`add` 支持 `tasks`（一片一个 worker）或 `n`（同构副本），一次生成 `<name>-1..<name>-k`。
- `:140-151` worker 状态机：`waiting`（休眠零成本）/ `working` / `stopped`（重启后未加载，点名可唤醒）/ `killed`（永久）。
- `:214-218` verifier 模式：专职检查他人工作、点名报告给作者；verifier 自己不改代码（避免两个 worker 改同一文件）。
- `:234-249` 上下文与工作区：`fork:"<member>"` 继承已热上下文；`workspace:"share"` 给作者独立工作副本，`"branch"` 是全隔离 clone；`kill` 会删除工作区，须先落地变更。
- `:254-282` Channels：超过约 8 个 worker 或 2+ 独立工作区时按区域分频道（`#parser`、`#ui`），`@#channel` 唤整个频道，`main` 只放跨区信息。
- `:284-312` @提及语义：`@name` 是唤醒门铃（每次唤醒消耗一个 turn），`@all` 广播，`@#channel` 唤频道；点对点交接只 @ 下一个需行动者。
- `:326-375` 陷阱清单：kill 永久、看板工具晚一轮到达、worker 可自行 add/kill/换模型、配额耗尽可 `swarm{action:"model"}` 热切换（保留对话）、`swarm_wait` 优于轮询。

### 1.2 swarm 插件与 sidecar（出处：`.../builtin/plugins/swarm/plugin.json` 与 `sidecars/swarm_board/sidecar.json`）

- `plugin.json`：`name: swarm`、`description: "Unlock the power of agent swarms."`。
- `sidecar.json`：`description: "Live view of the native swarm board, roster and @mention graph for the current conversation's swarm."`；`has_web_ui: true`；命令 `node main.mjs`，`restart_policy: always`；三个特性开关：`enable-swarm-overview`、`enable-swarm-graph-tab`、`enable-swarm-raw-tab`。
- 辅助 skill 头部（`:1-7` 各文件）明确写着 `ONLY for the native-swarm worker...`，即它们是 swarm 专用 worker 角色，不属于普通会话。

### 1.3 反编译得到的原生子代理工具契约（主机运行时 app.asar）

- 解包命令（在指定临时目录内执行）：
  `npx --yes @electron/asar list "C:/Users/caocaobi/AppData/Local/Programs/antigravity/resources/app.asar" > asy-list.txt`（1334 行，0 错误）
  `npx --yes @electron/asar extract "C:/Users/caocaobi/AppData/Local/Programs/antigravity/resources/app.asar" extracted`
  产物位置：`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/tmp-agy/{asy-list.txt,extracted/}`
- `extracted/dist/meter-enhance.js` 内含原生系统提示词（python 精确切片 offset 1200–4200 原文）：
  - `Parallel Reads, Sequential Edits`: "Batch independent `read_file` or read-only `run_command` calls in one turn..."
  - `Reactive Wakeup (No Polling)`: "**Background `run_command` and `invoke_subagent` tasks wake you on completion. NEVER run shell `sleep` or polling loops.**"
  - `Subagents`: "Give `invoke_subagent` open, neutral prompts with clear completion checks, and verify cited paths/lines directly."
  - 原生工具集：`read_file`、`edit_file`、`write_file`、`run_command`、`invoke_subagent`、`ask_question`、`manage_task`、`schedule`、visual Artifacts（后者见联网证据 §4）。
- IDE 内置扩展 `C:/Users/caocaobi/AppData/Local/Programs/Antigravity IDE/resources/app/extensions/agy/dist/extension.js` 是单行压缩 bundle，grep -o 命中 protobuf 枚举：
  - `E[E.INVOKE_SUBAGENT=127]="INVOKE_SUBAGENT"`（原生工具枚举）
  - `E[E.SUBAGENT=16]="SUBAGENT"`、`E[E.BROWSER_SUBAGENT=85]="BROWSER_SUBAGENT"`
  - `E[E.SUBAGENT_FORK=6]="SUBAGENT_FORK"`，与同枚举里的 `PRUNE=1`/`FORK=2`/`BATTLE_MODE=3`/`THOUGHT_REWRITE=4`/`BATTLE_MODE_REFERENCE_BACKUP=5` 并列（分叉/战斗模式策略）
  - `E[E.SUBAGENTS=6]="SUBAGENTS"`，与 `SKILLS=5`、`WORKFLOWS=8`、`PLUGINS=9`、`FLOWS=10` 同属资源类型枚举。

---

## 2. 配置层证据（解释"此前探查未命中"的原因）

文件（两套用户配置内容完全一致，`diff -q` 无输出）：
- `C:/Users/caocaobi/AppData/Roaming/Antigravity/User/globalStorage/agent-host-config.json`（11109 字节）
- `C:/Users/caocaobi/AppData/Roaming/Antigravity IDE/User/globalStorage/agent-host-config.json`（11109 字节）

> 注意：任务给的路径 `.../User/agent-host-config.json` 实测不存在；`find "C:/Users/caocaobi/AppData/Roaming" -maxdepth 5 -iname "*agent-host-config*"` 定位到上述两个 `globalStorage/` 下的真实路径及 `C:/Users/caocaobi/AppData/Roaming/Code/User/globalStorage/agent-host-config.json`。

编排相关键（grep -inE 实测）：

| 键 | 值 | 行号 | 解读 |
|---|---|---|---|
| `agentOrchestrationLimits` | `"on"` | `:23` | 代理编排限制开关已开启（名称直指 orchestration） |
| `searchSubagent` | `false` | `:79` | 搜索型子代理关闭（但主子代理能力独立于它） |
| `hydraFusion` | `true` | `:85` | 实验特性开关（Hydrа 融合） |
| `hydraFusionV2` | `true` | `:86` | 同上 V2 |
| `ensemble` | `false` | `:87` | 集成/多模型投票式编排，未开启 |
| `ensembleIntelligenceUsesHydraFusion` | `false` | `:88` | 集成智能是否用 HydraFusion |
| `agentMerge.*` 一组 | 多项 true | `:97-104` | 代理合并工作流（addressReviews/fixCI/resolveConflicts 等） |
| `claudeAdvisor` | `false` | `:77` | 顾问型代理（未开启） |

`settings.json`（两套）用 `grep -inE "orchestrat|swarm|subagent|delegat|parallel|multi.?agent|agentHost|agent.?team|manager"` 检索：**无任何命中**——这也解释了为何只看配置层会得出"未命中"的结论。

敏感信息检查：`grep -inE "token|key|secret|apiKey|auth"` 仅命中 `:47 authenticateGit: true`、`:48 authenticateGh: true` 两个布尔开关，无明文 API key/token，无需脱敏项（若后续出现，按"前 8 字符+已脱敏"规则处理）。

---

## 3. 联网检索结果（2026-11-21 访问）

**必须如实说明的限制**：
- 本机 `WebSearch` 工具不可用（工具清单中无此工具）；改用 `WebFetch` + `curl` + GitHub API。
- `antigravity.google` 全域名对本机网络不可达：WebFetch 返回 "no text"/404，`curl -o /dev/null -w "%{http_code}"` 对 `https://antigravity.google/docs/agent-manager`、`/docs/subagents`、`/docs/agents`、`/docs/swarm`、`/blog`、`/blog/agent-manager`、`/blog/swarm` 全部返回 `000`（连接超时）。
- `developers.googleblog.com` 同样 `000`（curl 连接超时 / WebFetch Connect Timeout）。`docs.antigravity.google` DNS 不存在（ENOTFOUND）。Google 搜索页 curl 也 Connect Timeout（10000ms）。
- 因此**无法直接引用官方文档/发布说明原文**；以下为可达来源：

### 3.1 可达的官方/一手线索（带 URL）
- WebFetch `https://antigravity.google/docs` 返回："Redirecting from /docs/ to /docs/getting-started"（说明官方站点存在且文档入口为 `/docs/getting-started`，但该域后续请求超时）。访问日期 2026-11-21。
- GitHub API `https://api.github.com/search/repositories?q=antigravity+swarm+orchestration`：total_count=24；关键条目：
  - `jtaroreh/agystack` — "Closed-loop engineering workflow and agentic swarm orchestration plugin for Google Antigravity" — https://github.com/jtaroreh/agystack
  - `N3wbie123/agent-swarm-director` — "Zero-dependency universal multi-agent orchestration harness across Claude Code, OpenCode, Codex CLI, and Antigravity" — https://github.com/N3wbie123/agent-swarm-director
  - `Zedan2552000/skill-ai_swarm_orchestration` — "Antigravity 2.0 AI Agent Skill: ai_swarm_orchestration" — https://github.com/Zedan2552000/skill-ai_swarm_orchestration
  - `lingnianjing-lab/lingnian-skills` — 含 "hive-swarm (Queen-Worker-Auditor multi-agent orchestration) for Antigravity" — https://github.com/lingnianjing-lab/lingnian-skills
- GitHub API `...q=antigravity+agent+manager+orchestration`：total_count=7，含 `menma4ever/agentic-team-mcp`（CEO→Manager→Workers 层级多智能体）、`amartelr/antigravity-workspace-manager` 等（访问 2026-11-21）。
- 后续 GitHub 搜索触发 API rate limit（`API rate limit exceeded for 223.167.175.38`），未继续调用。

### 3.2 第三方一手原文（raw.githubusercontent，2026-11-21 访问）
`https://raw.githubusercontent.com/jtaroreh/agystack/main/README.md` 原文摘录：
- "Native Antigravity tools (`invoke_subagent`, `run_command`, `manage_task`, `schedule`, `ask_question`, and visual Artifacts) are documented in skills/poteto-mode/references/antigravity-tools.md."
- "**Upgrade Note for 0.17.0:** `/swarm` is now Google Antigravity's built-in collaborative swarm skill. agystack's Cloud Run fleet skill is now `/cloud-swarm`. If upgrading via zip archive over an existing installation, remove the legacy `skills/swarm/` directory."
- "local subagents work great for up to 8 workers. but when you want massive parallel exploration ... agystack fans out across Google Cloud Run instead."
- "Subagent Context Isolation ... delegating code modifications over 50 lines to isolated subagents..."

这与本机 `builtin/skills/native_swarm/SKILL.md` 的"约 8 个 worker 后分频道/精简 swarm"以及内置工具完全互相印证——第三方社区也确认 `/swarm` 是 agy **内置**能力。

---

## 4. superpowers 扩展与原生 swarm 的差别

### 4.1 路径纠正（实测）
任务给的路径 `dwaintr.superpowers-vscode-1.0.0/skills/...` 未直接位于 Programs 下；实测存在三份镜像：
- `C:/Users/caocaobi/.antigravity/extensions/dwaintr.superpowers-vscode-1.0.0/skills/{dispatching-parallel-agents,subagent-driven-development}/SKILL.md`
- `C:/Users/caocaobi/.antigravity-ide/extensions/dwaintr.superpowers-vscode-1.0.0/...`（同版本）
- `C:/Users/caocaobi/.vscode/extensions/dwaintr.superpowers-vscode-1.0.0/...`（同版本）
另 `C:/Users/caocaobi/AppData/Roaming/Code/agentPlugins/.../superpowers/19d7cac8f92/skills/` 下有另一份（内容体系相同）。两个目标 skill 全文已读（6623 与 12416 字节）。

### 4.2 `dispatching-parallel-agents/SKILL.md` 要点
- `:10` 核心：委派给有隔离上下文的专用代理；子代理从不继承会话上下文，由控制者精确构造输入。
- `:14` 一个独立问题域一个代理，并发工作。
- `:66-74` 派发方式：`Task("...")` 伪代码（Claude Code/AI 环境通用写法），三个 Task 同时运行。
- `:84-110` prompt 结构：专注、自包含、明确输出。
- `:126-131` 禁用场景：故障相关、需要全局状态、探索性调试、共享状态（会互相干扰）。
- `:167-183` 验证：读摘要、查冲突、跑全量测试；示例为 3 个测试文件 3 个 agent，零冲突。

### 4.3 `subagent-driven-development/SKILL.md` 要点
- `:8` 每个任务派发一个全新子代理，每个任务后两阶段审查：先 spec compliance，再 code quality。
- `:10` 子代理隔离上下文，不继承会话历史。
- `:48-58` 每任务流水线：implementer → spec reviewer → code quality reviewer → TodoWrite 完成。
- `:87-100` 模型选择：机械任务用便宜快模型，集成判断用标准模型，架构/设计/审查用最强模型（按角色分层）。
- `:102-118` 处理 4 种状态：DONE / DONE_WITH_CONCERNS / NEEDS_CONTEXT / BLOCKED；BLOCKED 时要换模型/拆任务/升级给人类。
- `:236-249` 红线：未经同意不在 main/master 开工、不跳过任一阶段审查、**禁止并行派发多个实现子代理（会冲突）**、先 spec 后 quality、问题未修复不进下一任务。
- `:265-278` 依赖 `using-git-worktrees`、`writing-plans`、`requesting-code-review` 等兄弟 skill。

### 4.4 与原生 swarm 的本质差别（对照表）

| 维度 | 原生 swarm（`native_swarm` + 插件） | superpowers 两 skill |
|---|---|---|
| 载体 | 平台内置：builtin skill + 插件 + sidecar 看板 UI，`swarm`/`post_message`/`read_board`/`swarm_wait` 是平台级工具 | 纯 prompt/方法论（两个 SKILL.md），`Task()` 只是伪代码示意，无平台工具 |
| 会话模型 | 每个 worker 是**独立会话**的 agent，长期存活、休眠零成本；coordinator 常驻 | 临时派发的一次性子代理，任务完成即返回；无长期会话 |
| 通信 | 共享消息板 + @提及 + 频道（channels） + 序号引用（`#4`）+ narrator/monitor 角色 | 无消息板；结果由子代理一次性返回给控制者，控制者串行整合 |
| 状态流转 | `waiting/working/stopped/killed` 状态机；点名唤醒；服务重启后点名复活 | 无状态机；派发-返回-审查三轮闭环 |
| 工作区隔离 | 原生 `workspace:"share"`（独立副本）/ `"branch"`（全隔离 clone）/ `fork` 继承热上下文 | 依赖 `using-git-worktrees` skill 手工建隔离 worktree |
| 并发策略 | 允许 8+ worker 并发，配 verifier，按区域分频道 | `dispatching-parallel-agents` 允许并行（仅独立域）；`subagent-driven-development` **明确禁止并行实现子代理**，只能串行逐任务 + 两阶段审查 |
| 质量门 | 专设 verifier worker（每 2–4 个 worker 一个），只报告不修改 | spec reviewer + code quality reviewer 两阶段强制审查（顺序不可颠倒） |
| 配额/成本 | 内建配额感知：`swarm models` 看 `quota_remaining`，可热切换模型续跑；worker 休眠零成本；skills 标注 "(Preview & Quota Heavy)" | 按角色选模型的建议（便宜/标准/最强），无运行时配额 API |
| 触发方式 | `disable-model-invocation: true`，只能用户显式 `/swarm` 触发 | 描述里 "Use when..." 由模型按场景自行激活 |
| 可视化 | Swarm UI sidecar（Overview/Graph/Raw 三个 tab、@提及关系图、截图时间线） | 无 UI |

一句话：superpowers 是"怎么把任务拆给子代理并严格审查"的**通用方法论文本**，可在任何 agent 平台用；原生 swarm 是 agy 平台自带的**多会话、常驻、可通信、有看板、感知配额**的编排运行时。两者可叠加（swarm worker 的 brief 里要求子代理遵循 superpowers 流程），但不是同一层东西。

---

## 5. 未命中 / 未能覆盖项（gaps）

1. 官方文档与发布说明未能直接抓取：`antigravity.google` / `developers.googleblog.com` 在本机网络下全部超时（HTTP 000），`docs.antigravity.google` DNS 不存在；Google 搜索页也超时。任务要求的"官方文档与发布说明优先、每条结论带 URL（2026-11-21 访问）"仅部分达成——URL 与访问日期已记录，但只能给出重定向提示与第三方佐证，无法引用官方正文。
2. 任务给出的 `.../User/agent-host-config.json` 路径不存在，真实路径在 `globalStorage/` 子目录（已定位并读取）；superpowers 路径也不在 Program 安装体下，而在 `~/.antigravity*` 等扩展目录（已定位并读取）。
3. `Antigravity IDE/resources/app/node_modules.asar` 仅 28 字节（占位），其编排代码在展开的 `resources/app/extensions/agy/dist/extension.js` 与 `product.json` 中；主机运行时的 `app.asar` 解包后未发现名为 swarm 的文件，编排提示词藏在 `meter-enhance.js` 内。
4. agy 2.34.0 版本号未在本机找到对应版本文件（主机 `version`=`44.9.1`，IDE `product.json` 含 `2.7.0`）；未做猜测性对齐。
5. `swarm` 插件 sidecar 的运行时数据目录 `sidecar_data/swarm`、`plugin_data/swarm` 在本机为空（无历史会话数据可分析）；仅从内置代码与文档层面确认能力。
6. 本次未运行 swarm 实机演练（只读探查约束），worker 状态机、`swarm_wait` 休眠成本等描述来自内置 SKILL.md 文本，未经运行时验证。

---

## 6. 已执行命令清单（关键项）

| 命令（简述） | 结果 |
|---|---|
| `ls -la` 两套安装根、Roaming User 目录、research 目录 | 路径确认 |
| `find .../Programs -maxdepth 6 -type d -iname "*superpowers*"` | 定位扩展三处 |
| `find "C:/Users/caocaobi/AppData/Roaming" -maxdepth 5 -iname "*agent-host-config*"` | 定位 3 个真实配置路径 |
| `grep -inE "orchestrat\|swarm\|subagent\|..." agent-host-config.json`（两套） | 命中 §2 表格全部键 |
| `grep -inE ... settings.json`（两套） | 无命中 |
| `npx --yes @electron/asar list .../app.asar > asy-list.txt`（后台） | 1334 行，exit 0 |
| `npx --yes @electron/asar extract .../app.asar extracted`（后台） | exit 0 |
| `python -I -c "..."` 切片 `extracted/dist/meter-enhance.js` | 取得原生工具契约提示词（§1.3） |
| `grep -oE ".{80}subagent.{120}" .../extensions/agy/dist/extension.js` | 取得 INVOKE_SUBAGENT/SUBAGENT_FORK 枚举（§1.3） |
| `find "C:/Users/caocaobi/.gemini/antigravity/builtin" -iname "*swarm*"` | 发现内置 swarm 全套实现 |
| `Read .../native_swarm/SKILL.md`、`.../swarm/README.md`、两 superpowers SKILL.md | 全文读取 |
| `curl -s --max-time 8 "https://api.github.com/search/repositories?q=..."` ×2 | total_count 24 / 7，见 §3.1 |
| `curl -s --max-time 8 https://raw.githubusercontent.com/jtaroreh/agystack/main/README.md` | 内置 swarm 第三方佐证 |
| `curl -o /dev/null -w "%{http_code}"` 官方 URL 探测 ×7 | 全 000（超时），见 §5 |

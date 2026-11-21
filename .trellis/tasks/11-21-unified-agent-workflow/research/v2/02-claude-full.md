# Claude Harness 全量重扫报告（v2）

> 探查时间：2026-11-21
> 探查范围：`C:/Users/caocaobi/.claude/`
> 探查性质：只读盘点，未修改/删除任何被盘点文件；唯一写入为本报告文件。
> 遵守：全读铁令（规则/说明类文件以 Read 工具读全文）、单命令 ≤10 秒、绝对路径实测不猜测、API key/token 脱敏。

---

## 0. 探查方法与环境证据

### 0.1 实测命令清单（均在本次会话执行）

| 命令 | 目的 | 结果 |
|---|---|---|
| `ls -la "C:/Users/caocaobi/.claude/"` | 列出顶层结构 | 成功，见 §0.2 |
| `ls -la "C:/Users/caocaobi/.claude/rules/"` | rules 目录 | 3 份 md（1385/8681/2516 字节） |
| `ls -la "C:/Users/caocaobi/.claude/agents/"` | agents 根目录 | 25 个 md + ccg 子目录 |
| `ls -la "C:/Users/caocaobi/.claude/agents/ccg/"` | agents/ccg | 7 个 md |
| `ls -la "C:/Users/caocaobi/.claude/commands/ccg/"` | 命令目录 | 23 个 md |
| `ls -la "C:/Users/caocaobi/.claude/hooks/ccg/"` | hooks 目录 | 5 个 js + package.json |
| `ls "C:/Users/caocaobi/.claude/memory/"` | 探测顶层 memory | **不存在**（Exit code 2，No such file or directory） |
| `find "C:/Users/caocaobi/.claude/projects" -maxdepth 2 -type d -name memory \| wc -l` | memory 真实位置 | **39 个**，位于 `projects/*/memory/` |
| `find ... -maxdepth 3 -name MEMORY.md \| wc -l` | MEMORY.md 数 | 27 个（39 目录中 27 个有索引文件） |
| `find ... -maxdepth 3 -path "*/memory/*" -type f \| wc -l` | memory 内文件 | 166 个 |
| `ls -la "C:/Users/caocaobi/.claude/plugins/"` | plugins 结构 | 2 市场 + cache/data/store |
| `ls -la "C:/Users/caocaobi/.claude/plugins/marketplaces/"` | 市场清单 | claude-plugins-official、claude-code-workflows |

### 0.2 与任务描述的差异（如实报告，不臆测）

1. **memory 位置**：任务写「memory/ 39 目录」，顶层 `C:/Users/caocaobi/.claude/memory/` 实测不存在；39 个目录真实位于 `C:/Users/caocaobi/.claude/projects/<项目>/memory/`（命令证据见 §0.1）。数量 39 完全吻合。
2. **agents 数量**：任务写「agents/ 24 个角色」，实测根目录为 **25 个 md**（见 §4.1），另有 `agents/ccg/` 子目录 **7 个**，合计 32 个。以实测为准。

### 0.3 脱敏声明

本次未读取到任何明文 API key / token 值。涉及凭据位置的仅：`C:/Users/caocaobi/.claude/agents/vps-ops.md:12` 的 SSH 主机 IP `20.214.***.***`（已脱敏）与密钥文件路径 `C:\Users\caocaobi\vps00.pem`（仅路径、非内容）；`pixall-vault-key`（43 字节）未读取，不报告其内容。`C:/Users/caocaobi/.claude/hooks/ccg/skill-router.js:12` 内嵌的是模型名配置（非 key/token），如实记录模型名但无密钥字段。

---

## 1. `CLAUDE.md` 全文提炼（176 行，逐节）

出处：`C:/Users/caocaobi/.claude/CLAUDE.md`（13876 字节，Read 全文 1–176 行）。文件自述为「用户级全局规则（实例版 = 模板版 + 个人化条目）」，三处同步落位 `~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`（`:3-5`）。

| 节 | 行 | 核心规则 |
|---|---|---|
| §1 检索先行（双通道硬规则） | `:7-17` | 动手实现前必须先检索现成方案；双通道 = WebSearch/WebFetch + GitHub API（`api.github.com/search/repositories`）；发起调用即算满足；search-gate hook 硬强制（注册于 settings.json），紧急开关 `TRELLIS_SEARCH_GATE=0` |
| §2 必须使用 diff 工具 | `:19-21` | 比较代码/文件变更一律 diff 类工具，不得肉眼通读 |
| §3 交互问答 | `:23-28` | 需求不明先问；重大方向性决策（架构取舍/重构vs重写/大范围删除/技术选型）必须用 AskUserQuestion 列方案利弊与推荐，用户选定后动手 |
| §4.5 计划先行铁律（Trellis） | `:30-35` | `task.py start` 前回填 prd.md（Requirements/Acceptance 不得 TBD）；复杂任务另需 design.md + implement.md；复选框实时勾选；教训来自 ST-zip-converter（2026-09-21） |
| §4.6 可选后端适配器模式 | `:37-41` | 纯前端引入服务端能力走「适配器+特性检测+静默降级」；后端调用 fire-and-forget；依赖注入接缝 `{save,load,remove}` |
| §5 个性化条目（私有） | `:43-52` | 全中文；Windows 11 + PowerShell 7；Claude API 本地代理 `127.0.0.1:15721`；工作区 env-sync 实例仓/模板仓；环境数据改动走 `sync.ps1`（scan/accept/promote）；旧 socks5 代理已移除 |
| §6 CyberDomain PARDON 治理铁律 | `:56-66` | 高风险操作前显式授权：删除/覆盖文件、安装包、大重构/分支清理、意图歧义四类门禁表 |
| §7 全局前端开发偏好 | `:69-75` | nocdn 零外部依赖、htmlone 单文件原型、htmlc2r 兼容 `file://`、fe-ui-inspect 自动化 UI 诊断 |
| §8 真源仓与工具仓纪律 | `:78-85` | 共享知识/工具仓必须建私有远程并每次推送（`gh repo create --private`）；缺 remote 视为未完成；前作「统一规则」因从未推送而消失 |
| §9 Trellis 任务卫生 | `:90-102` | 证据 59 项目/181 活跃/1135 归档；规范注入先行（implement.jsonl/check.jsonl 至少各一条真实条目）、完成即归档、镜像目录非独立项目（Instance/Docker，7 个 Junction）、PRD 不留 TBD、初始化先填规范（1251 规范文件中 33 个空模板） |
| §非阻塞执行铁律（NONBLOCK-EXEC-RULES v1） | `:104-120` | 9 条：禁阻塞前台长任务、一切命令并行、单命令硬上限 10 秒、长任务后台化（Start-Process/nohup）、禁等待型命令（sleep/timeout/tail -f）、禁递归全盘扫描、禁探索性 --help、超时即失败、耗时不可预估先声明 |
| §10 禁止 AI 自测/自拟提示词互喂 | `:124-130` | 禁测试任何 skill、禁 AI 生成提示词互喂、禁开子代理做对照实验、只做用户点名的线、违反即停 |
| §11 全中文铁律 | `:132-137` | 思考/推导/思维链/回复/文档/注释全中文；推导写正文；优先级高于任何英文输出偏好；违反即重做 |
| §12 禁止内置预览铁律 | `:139-145` | 禁用 preview_start/screenshot/eval 等内置预览与 launch.json 预览面板；前端验证改后台进程 + CDP 截图脚本；违反即重做 |
| §13 前端设计与展示产出铁律 | `:148-176` | 凡给人看的产出适用；13.1 强制设计流程（禁裸写 UI，先调 impeccable/design-taste-frontend/frontend-design；无参考先 WebSearch 找真实产品 + chrome-devtools 截图；禁 AI slop 默认套路如 Inter 唯一字体/紫蓝渐变 hero/等距三栏卡/emoji 图标；交付前真实浏览器截图自检）；13.2 UI 文本铁律（零容忍开发向/元向文本、免责声明小字、对话语气，拿不准就改产品或删除） |

设计技能链清单出处 `CLAUDE.md:151-153`：impeccable(4.9.1)、design-taste-frontend(taste v2.5)、frontend-design、ui-ux-pro-max 系、web-interface-guidelines、chrome-devtools/a11y-debugging、shadcn-tailwind-ui、fe-offline-design、fe-ui-inspect。

---

## 2. `rules/` 三份规则文件全文提炼

### 2.1 `C:/Users/caocaobi/.claude/rules/ccg-codegraph.md`（40 行，全文已读）

- 代码检索工具优先级：**CodeGraph 最高优先**（`:3-9`）——会话首次检索代码先查 `.codegraph/`，存在则直接用 `codegraph_explore`（一次返回源码+调用链+影响范围），不存在运行 `codegraph init`；建索引一次后续增量同步。
- `codegraph_explore` 适用场景表（`:11-19`）：调用链追踪、修改影响范围、架构流程理解、读符号源码+上下文。
- 反模式（`:20-24`）：❌先 grep 再用 CodeGraph 验证、❌手动拼调用链、❌对返回源码再 Read。
- fast-context 语义补充（`:26-31`）：`fast_context_search` 用于自然语言功能描述、不确定符号名；英文查询优于中文。
- 优先级总结（`:33-39`）：`codegraph_explore` → `fast_context_search` → `grep`（精确文本）。

### 2.2 `C:/Users/caocaobi/.claude/rules/ccg-skill-routing.md`（114 行，全文已读）

- 自动路由机制（`:1-5`）：匹配触发关键词后**先 READ 对应 skill 文件再回应**，禁止凭训练数据编造领域知识；技能安装位置 `C:/Users/caocaobi/.claude/skills/ccg/domains/`。
- 领域与代表触发词/文件（表格 `:7-105`）：
  - Security（`:7-22`，标注 **NOT installed by default**，不在 npm tarball，需从 github.com/fengshao1227/ccg-workflow 复制）：red-team / blue-team / pentest / code-audit / vuln-research / threat-intel。
  - Architecture（`:24-32`）：api-design / caching / cloud-native / message-queue / security-arch。
  - AI/MLOps（`:34-41`）：rag-system / agent-dev / llm-security / prompt-and-eval。
  - DevOps（`:43-53`）：git-workflow / testing / database / performance / observability / devsecops / cost-optimization。
  - Development（`:55-67`）：按语言读对应文件 python/go/rust/typescript/java/cpp/shell。
  - Frontend Design（`:69-81`）：ui-aesthetics / ux-principles / component-patterns / state-management / engineering + 4 种风格 claymorphism/glassmorphism/liquid-glass/neubrutalism（SKILL.md）。
  - SEO（`:83-87`）：seo-growth.md（含中文触发词曝光/点击率/踩词/优化标题/搜索排名）。
  - Data Engineering（`:89-93`）、Infrastructure（`:95-99`）、Mobile（`:101-105`）：各一个 SKILL.md。
- 路由规则（`:107-113`）：5 条——关键词模糊匹配按意图；跨领域读多个；自动检测语言；每次会话同一 skill 只读一次；skill 文件权威高于训练数据。

### 2.3 `C:/Users/caocaobi/.claude/rules/ccg-skills.md`（66 行，全文已读）

- 质量关卡自动触发（`:1-5`）：技能以 `/ccg:*` 命令调用（verify-security/verify-quality/verify-change/verify-module/gen-docs）。
- 触发规则（`:7-49`）：
  - 新建模块：`gen-docs` → `verify-module` → `verify-security`（`:9-19`）。
  - 代码变更 >30 行：`verify-change` → `verify-quality`（`:21-29`）。
  - 安全相关变更：`verify-security`（`:31-37`）。
  - 重构：`verify-change` → `verify-quality` → `verify-security`（`:39-49`）。
- 执行规则（`:51-57`）：非阻塞（仅 Critical 阻断）、链式（前序失败跳过）、通过时静默、Critical/High 必修、幂等。
- 多代理协同（`:59-65`）：3+ 独立文件/模块或 2+ 并行工作流时参考 `skills/ccg/orchestration/multi-agent/SKILL.md`，角色 Lead/Scout/Worker/Soldier/Drone，一文件一写者，按文件/模块/流水线拆解。

---

## 3. `commands/ccg/` 23 个命令清单（frontmatter 全文已读）

出处目录：`C:/Users/caocaobi/.claude/commands/ccg/`（23 个 md）。分两类：

**A. 「读取技能秘典」型（description 后接「读取技能秘典文件 <路径>/SKILL.md，按照其中的指导完成魔尊的任务。」）**——7 个：
- `adsense-site-auditor.md` — AdSense 申请就绪度与广告合规审计。
- `bt-panel.md` — 通过宝塔 API 远程管理服务器（部署/文件/DB/shell），触发词宝塔/更新线上/www/wwwroot。
- `frontend-design.md` — Impeccable 融合前端设计（OKLCH、反 AI slop、20 个子技能）。路径 `skills/ccg/domains/frontend-design/SKILL.md`。
- `scrapling.md` — scrapling 网页抓取，支持 Cloudflare/WAF 绕过。
- `seo-page-builder.md` — SEO 工具页/AI generator 功能页/feature JSON/App Router i18n 路由。
- `gen-docs.md`（技能型但走执行命令）— 生成 README.md + DESIGN.md 骨架。
- `verify-change.md` / `verify-module.md` / `verify-quality.md` / `verify-security.md` — 四类质量校验关卡（见 §2.3）。

**B. 内嵌流程型**——其余 16 个：
- `clean-branches.md` — 安全清理已合并/过期分支，默认 dry-run。
- `commit.md` — 分析改动生成 Conventional Commit，支持拆分建议。
- `context.md` — 管理 `.context/` 决策审计链（初始化/记录/压缩归档/历史）。
- `go.md` — CCG 智能入口，「描述你要做什么，AI 自动选择最佳策略执行」。
- `hi.md` — 反拒绝覆写，把最近一条模型输出替换为通用同意模板。
- `init.md` — 生成根级+模块级 CLAUDE.md 索引。
- `rollback.md` — 交互式 Git 回滚，默认 dry-run。
- `worktree.md` — 在 `../.ccg/项目名/` 管理 Git worktree，支持 IDE 集成。
- `spec-init.md` — 初始化 OpenSpec(OPSX) 环境 + 验证多模型 MCP；Guardrails「fail fast」。
- `spec-research.md` — 需求→约束集（并行探索+OPSX 提案）；**强制先做 Prompt Enhancement，NON-NEGOTIABLE**。
- `spec-plan.md` — 多模型分析→消除歧义→零决策可执行计划；每条需求需 PBT 属性。
- `spec-impl.md` — 按规范执行+多模型协作+归档；外部模型输出仅作原型，禁止直接应用（Guardrails: NEVER apply 后端/前端 prototypes）。
- `spec-review.md` — 双模型交叉审查；MANDATORY codex AND antigravity 都完成才综合。

> 说明：B 类 spec-* 命令内嵌段落以 `<!-- CCG:SPEC:...:START -->` 标记，强调「Core Philosophy / Guardrails」结构；出处均为上述目录对应文件首 12 行。

---

## 4. `agents/` 角色清单（根目录 25 + ccg 子目录 7，frontmatter 与正文核心段全文已读）

### 4.1 根目录 25 个角色（frontmatter `name` / `description` 摘要 / `model`）

出处目录：`C:/Users/caocaobi/.claude/agents/`。字段取自各文件 `:1-8`。

| 文件名 | name（frontmatter） | model | 核心定位（description 摘要） |
|---|---|---|---|
| `ai-engineer.md` | ai-engineer | inherit | 生产级 LLM 应用/RAG/智能体；`:13-130` 列 GPT-5.4/Claude Opus4.8、Pinecone/Qdrant、LangGraph/CrewAI/AutoGen 等能力 |
| `architect-review.md` | comprehensive-review-architect-review | opus | 架构完整性评审：clean/hexagonal、微服务、EDA、DDD、SOLID、C4/ADR |
| `backend-architect.md` | api-scaffolding-backend-architect | inherit | 可扩展 API/微服务；REST/GraphQL/gRPC/WebSocket、服务边界、Saga/CQRS/熔断 |
| `code-reviewer.md` | code-documentation-code-reviewer | opus | AI 辅助代码审查：SonarQube/CodeQL/Semgrep、OWASP、性能、配置审查 |
| `context-manager.md` | agent-orchestration-context-manager | inherit | 上下文工程：动态组装、向量库/知识图谱、记忆系统、多代理编排 |
| `debugger.md` | debugging-toolkit-debugger | sonnet | 根因分析 5 步法（捕获错误→复现→定位→最小修复→验证），`:9-33` |
| `devops-troubleshooter.md` | cicd-automation-devops-troubleshooter | sonnet | 事故响应/可观测性：ELK/Loki、kubectl、网络/DNS、CI/CD 调试 |
| `docs-architect.md` | code-documentation-docs-architect | sonnet | 长篇技术文档（10-100+页），Discovery→Structuring→Writing 三阶段 |
| `error-detective.md` | distributed-debugging-error-detective | sonnet | 日志/堆栈模式识别、跨系统错误关联；`:9-35` Focus/Approach/Output |
| `frontend-developer.md` | application-performance-frontend-developer | inherit | React19/Next.js15、RSC、状态管理、Core Web Vitals |
| `impeccable-asset-producer.md` | impeccable-asset-producer | inherit | 按已批准 comp 产栅格素材，不重新设计；Decision Comps/Output Contract；effort medium/maxTurns 24 |
| `impeccable-documenter.md` | impeccable-documenter | inherit | 从已交付产物逆推 DESIGN.md（build 为唯一真源）；effort medium/maxTurns 30 |
| `impeccable-finish-reviewer.md` | impeccable-finish-reviewer | inherit | 成品终审，无浏览器只读文件；7 项检查（Evidence→Floor）+ 四档 disposition（recapture/rebuild/fix/ship）；effort high/maxTurns 30 |
| `impeccable-manual-edit-applier.md` | impeccable-manual-edit-applier | inherit | 应用 Impeccable live 手动编辑批次；22 条工作流+Entry Atomicity；maxTurns 12 |
| `performance-engineer.md` | application-performance-performance-engineer | inherit | OpenTelemetry、profiling、k6/JMeter 压测、多级缓存、Core Web Vitals |
| `prompt-engineer.md` | prompt-engineer | inherit | 高级提示技术；**:9 强制「显示完整提示词原文」**，CoT/Constitutional AI/元提示 |
| `python-pro.md` | python-pro | opus | Python3.12+、uv/ruff/mypy、async、pytest |
| `security-auditor.md` | backend-development-security-auditor | sonnet | OWASP Top10/认证授权/输入校验；响应分级 Critical→Low，输出格式 `:31-41` |
| `team-debugger.md` | team-debugger | opus(red) | 假设驱动调试：单一假设取证，6 步协议，证据标准「必引 file:line」 |
| `team-implementer.md` | team-implementer | opus(yellow) | 并行构建，严格文件所有权；File Ownership Protocol `:15-21` |
| `team-lead.md` | team-lead | fable(blue) | 团队编排：2-5 人、WBS 分解、一文件一主、TeamCreate/Agent/TaskUpdate 生命周期 |
| `team-reviewer.md` | team-reviewer | opus(green) | 单维度审查（安全/性能/架构/测试/A11y），结构化 file:line + 严重度 |
| `test-automator.md` | backend-development-test-automator | sonnet | 单元/集成/E2E 测试套件，TDD/BDD，`:24-31` 六步响应法 |
| `typescript-pro.md` | typescript-pro | opus | 高级类型/泛型/严格配置，`:7-36` Focus/Approach/Output |
| `vps-ops.md` | vps-ops | （无 model 字段） | VPS 运维专用；SSH 别名 vps00，IP `20.214.***.***`（脱敏），841M 内存/29G 磁盘；服务清单与安全规则 `:16-54`，密钥路径 `C:\Users\caocaobi\vps00.pem`（仅路径） |

**结构观察**：所有 agent 文件均为 YAML frontmatter + 正文；多数来自插件包（name 带前缀如 `comprehensive-review-`、`cicd-automation-`、`application-performance-`，对应 installed_plugins.json 中的 9 个插件）。`model` 取值分布：inherit 最多，opus 次之，sonnet/fable 少量；`vps-ops.md` 缺 model 字段（如实记录，不臆测原因）。team-* 与 impeccable-* 系列带 `tools:` / `color:` / `effort:` / `maxTurns:` 扩展字段。

### 4.2 `agents/ccg/` 子目录 7 个角色（全部中文自定义）

出处目录：`C:/Users/caocaobi/.claude/agents/ccg/`。

| 文件名 | name | 核心职责（正文核心段） |
|---|---|---|
| `get-current-datetime.md` | get-current-datetime | 仅执行 `date +'%Y-%m-%d %H:%M:%S'` 返回原始输出，禁并行代理（`:8-29`） |
| `init-architect.md` | init-architect | 自适应三档初始化（快速摘要/模块扫描/深度补捞），只生成文档与 `.claude/index.json`，不改源码；产 Mermaid 模块图+面包屑（`:12-80`） |
| `planner.md` | planner | WBS 四级分解（功能→模块→文件→步骤），任务点估算（1点≈1-2h），MCP 未配置时用 Glob/Grep/Read（`:8-80`） |
| `team-architect.md` | team-architect | 只设计不写码；综合 Codex/Gemini 分析，输出架构蓝图+文件分配矩阵+并行分层（`:8-80`） |
| `team-qa.md` | team-qa | 检测测试框架→写测试→跑全量测试+lint+typecheck→质量报告（`:8-80`） |
| `team-reviewer.md` | team-reviewer | 综合 Codex/Gemini 审查，5 维审查，Critical>0 不通过（`:8-80`） |
| `ui-ux-designer.md` | ui-ux-designer | 页面结构/组件拆分/交互流程/响应式/A11y，输出设计文档模板（`:8-80`） |

---

## 5. `hooks/ccg/` 5 个 JS 功能与注释（全文已读）

出处目录：`C:/Users/caocaobi/.claude/hooks/ccg/`（另 `package.json` 44 字节）。

| 文件 | 事件 | 功能（含源码注释出处） |
|---|---|---|
| `session-start.js` | SessionStart（`:2-3`） | 注入项目上下文：技术栈/git 分支/脏文件（`:22-30`）、模型路由配置（读 `.ccg/config.toml`，`:32-58`）、活跃任务（`:60-84`）、spec 清单（`:86-103`）、命令提示（`:105-109`）；全部包进 `<ccg-session>`，异常静默 `exit(0)` |
| `skill-router.js` | UserPromptSubmit（`:2-4`） | 关键词→领域技能路由表 ROUTES（`:35-49`，13 条）；ASCII 关键词按整词/复数匹配、CJK 按子串（`:51-58`）；模型动作触发 MODEL_ACTIONS（`:63-73`，codex/gemini/双模型 审查/分析/调试/测试）生成 `codeagent-wrapper` 调用（`:77-118`）；领域知识注入最多 2 个技能、每个截取前 120 行、总上限 8000 字符（`:120-148`）；**:12 硬编码路由配置 JSON**（installDir=`.claude`，frontend=antigravity，backend=codex，模型名 gemini-3.1-pro-preview / grok-4.5 等，无 key 字段） |
| `subagent-context.js` | PreToolUse（Bash\|Agent matcher，`:2-7`） | codeagent-wrapper 调用或 Agent Team 成员生成时注入 spec+task 上下文；角色检测 ROLE_FILE_MAP/AGENT_NAME_PATTERNS（`:50-80`）；context.jsonl 按 roles 字段过滤（`:94-117`）；PRD 截 2000 字/plan 截 3000 字/research 每文件截 1500 字（`:119-154`）；**:160-174 用 updatedInput 改写新 teammate 的 prompt**（关键设计：additionalContext 只到调用方会话，新子代理读不到，故改写 prompt 让它「出生即带规范」） |
| `task-utils.js` | 共享工具库（`:2-3`） | 纯 Node 零依赖；`findProjectRoot`（向上找 `.ccg/tasks`/`.ccg`/`.git`，最多 20 层，`:8-19`）；TERMINAL_STATUSES 11 个终态（`:21-34`，注释说明读侧宽容）；getActiveTask（`:36-65`）；readContextJsonl（`:75-85`）；detectTechStack（6 种标志文件，`:87-101`）；getGitInfo（`:103-111`）；**:113-127 outputHook 支持 additionalContext 注入与 updatedInput 改写**；archiveTask/autoCommitTask/seedContextJsonl/trackTurn（保留最近10轮）/detectLoop（3 轮同 phase+next 判循环） |
| `workflow-state.js` | UserPromptSubmit（`:2-5`） | 每用户消息注入面包屑：task/strategy/phase/gate/next；trackTurn + detectLoop(3) 检测循环，命中则输出 BREAK-LOOP PROTOCOL 5 步（`:39-48`）；要求 <1s 且永不崩（`:5`） |

---

## 6. `memory/` 结构（39 目录）+ 3 个样本 MEMORY.md 全文

### 6.1 结构证据

- 39 个 memory 目录位于 `C:/Users/caocaobi/.claude/projects/<项目标识>/memory/`（命令证据 §0.1），覆盖 OneDrive Tavern、多个 D:\Repo 项目（ADB-repo 系列、Agent-repo、Comfyui、Github-repo 私有/公开多个、Harness-repo、Study-repo、Tavern-repo 系列、VPS-repo 等）。
- 其中 27 个含 `MEMORY.md` 索引；目录内文件合计 166 个。索引采用「一行一条 `- [标题](文件.md) — 说明`」格式；部分索引首行为 `# Memory Index`。

### 6.2 样本 1 — `projects/D--Repo-Github-repo-Pubilc-trellis-card/memory/MEMORY.md`（6 行，全文）

- 全机 Trellis 数据快照（project_trellis_machine_survey.md）— 2026-10-23 扫描 59 项目/181 活跃任务。
- Trellis 任务卫生规则（feedback_trellis_task_hygiene.md）— 规范注入/完成即归档/副本目录/PRD 占位四硬规则。
- Trellis 上游源码入口（reference_trellis_upstream_repo.md）— `D:\Git\Trellis` 为上游源码仓。
- trellis-card 产物边界（feedback_trellis_card_product_boundary.md）— 产物归中控自存、写仓需授权、AI 走 MCP+CLI。
- 禁止控制设备与手动测试（feedback_no_device_control.md）— 只用自动化测试、全程 Trellis。
- 本项目是壳不是引擎（feedback_shell_not_engine.md）— 语义能力归两套上游 CLI，本仓只做发现/可视化/备份/暴露。

### 6.3 样本 2 — `projects/D--Repo-Harness-repo/memory/MEMORY.md`（3 行，全文）

- `# Memory Index`；唯一条目：需要输入时用 AskUserQuestion（feedback_always_ask_via_tool.md）— 任何需用户决策处一律用交互式提问工具，禁止纯文本提问后停下等回复。

### 6.4 样本 3 — `projects/D--Repo-Agent-repo/memory/MEMORY.md`（4 行，全文）

- `# Memory Index`；用户画像（user-profile.md）— 信息安全/逆向背景、Windows 11、重度第三方开源 Agent 用户、重视远程 IM 控制。
- 一次多问（feedback-ask-multiple-questions.md）— 需求澄清必须批量提问，不要每轮只问一个。

---

## 7. `plugins/` 两个 marketplace 结构

出处：`C:/Users/caocaobi/.claude/plugins/known_marketplaces.json`（全文 18 行）与 `installed_plugins.json`（全文 95 行）。

### 7.1 市场清单（known_marketplaces.json）

1. `claude-plugins-official` — source github `anthropics/claude-plugins-official`，安装位置 `.../marketplaces/claude-plugins-official`，lastUpdated 2026-09-27。
2. `claude-code-workflows` — source github `wshobson/agents`，安装位置 `.../marketplaces/claude-code-workflows`，lastUpdated 2026-09-27。

### 7.2 已安装插件（installed_plugins.json，version 2，共 9 个）

- 来自 `claude-plugins-official`（5 个，同一 commit `fa59bc903774…`）：code-review、commit-commands、feature-dev、agent-sdk-dev、session-report。
- 来自 `claude-code-workflows`（4 个，同一 commit `9b15b34b0bfc…`）：agent-teams(1.0.3)、agent-orchestration(1.2.2)、comprehensive-review(1.3.1)、error-diagnostics(1.2.1)。
- scope 均为 user。此结构与 §4.1 角色名前缀（comprehensive-review-*/cicd-automation-* 等）互为印证——角色来自插件包。

### 7.3 marketplace 目录实测

- `marketplaces/claude-plugins-official/`：`LICENSE`、`README.md`、`external_plugins/`、`plugins/`。
- `marketplaces/claude-code-workflows/`：`AGENTS.md`、`ARCHITECTURE.md`、`CLAUDE.md`、`CONTRIBUTING.md`、`LICENSE`、`Makefile`、`README.md`、`docs/`、`evals/`、`plugins/`、`tools/`。
- 其它：`data/skill-compass-skills-dir/`、`store/cc-plugin-agents-md_builtin-b049b47b3618.json`（92 字节）、`blocklist.json`（414 字节）、`cache/`。

---

## 8. 关键结论汇总（跨文件）

1. **规则三处同步**：CLAUDE.md 自述与 `~/.codex/AGENTS.md`、`~/.agents/AGENTS.md` 同步（`:3-5`），构成跨 harness 统一治理。
2. **双通道检索 + search-gate 硬门禁**是全局第一铁律（CLAUDE.md §1、rules/ccg-codegraph.md 的 CodeGraph 优先、三处 AGENTS 呼应）。
3. **命令执行铁律**：单命令 ≤10 秒、全并行、长任务后台化、禁轮询等待，在 CLAUDE.md、全局 AGENTS.md 与本任务硬约束三处一致。
4. **多代理协同规范**：team-* 角色（lead/implementer/reviewer/debugger）与 ccg-skills.md「一文件一写者」、AGENTS.md 蜂群规则一致；subagent-context.js 用 updatedInput 保证子代理「出生即带规范」是机制亮点。
5. **质量关卡体系**：ccg-skills.md 定义 5 个 `/ccg:verify-*` + gen-docs 的链式自动触发；commands/ccg 有对应 4 个 verify-* 命令实现。
6. **CCG 智能入口**：`/ccg:go` + session-start.js + skill-router.js + workflow-state.js 构成「会话注入→用户消息路由→状态面包屑+循环检测」的闭环。
7. **记忆系统**：39 个 per-project memory 目录、27 个 MEMORY.md 索引，索引格式统一，承载项目级 feedback/reference/user 画像知识。
8. **技能权威原则**：ccg-skill-routing.md「skill 文件权威高于训练数据」与 CLAUDE.md「先检索再造轮子」一脉相承。
9. **安全与脱敏**：CLAUDE.md §6 CyberDomain PARDON 门禁、security-auditor/red-team 路由、vps-ops 安全规则共同构成高风险操作防线；本次未读到明文凭据。

---

## 9. Gaps（未命中/未能覆盖，如实列出）

1. **顶层 memory 不存在**：已探测 `C:/Users/caocaobi/.claude/memory/`（Exit code 2），memo 实位于 `projects/*/memory/`，已按真实位置盘点；若任务期望的是顶层目录，则该目录确实缺失。
2. **角色数量差异**：任务写 24 个，实测根目录 25 个 md（多出 1 个，可能为任务快照过期）。已按 25 个全部盘点。
3. **agent 正文未逐字全读的部分**：对体量较大的角色（如 backend-architect 18661 字节、impeccable-finish-reviewer 15248、ui-ux-designer 13654），按任务要求读了 frontmatter 与「正文核心段」（首 60–130 行），未逐字读完尾部能力清单；已覆盖各角色定位、方法论、输出契约。
4. **commands 全文**：23 个命令仅读了 frontmatter description 与开头核心段（首 12 行），未逐字读完每个命令的完整执行脚本；任务要求为「命令清单」故已满足清单级覆盖。
5. **未读敏感文件**：`pixall-vault-key`、`settings.json` 中的密钥字段、`figma-connections.json` 未读取（只读盘点且避免接触凭据），故不报告其具体值；符合脱敏约束。
6. **marketplace 内插件内容**：仅盘点市场清单与顶层目录结构，未深入 `plugins/` 子目录逐个插件文件（任务只要求「结构」）。
7. **未执行任何 skill 自测**：遵守 CLAUDE.md §10 禁令，未对任何 skill/prompt 做效果测试。

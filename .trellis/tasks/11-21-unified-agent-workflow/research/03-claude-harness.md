# 03 · Claude Harness 全机探查报告（第零波 · 只读）

> 探查时间：2026-11-21 ｜ 探查方式：只读（find / ls / cat / grep / Read），未写未改未删任何被探查对象
> 用户背景：本机主力为 Claude Desktop（GUI）；Claude Code CLI 基本不用，但配置大量存在（实测结论见文末）
> 说明：中文原文经 Read 工具核验（bash 管道输出中文会乱码，故中文条目以 Read 结果为准）
> 脱敏规则：密钥类前 8 字符 + "…已脱敏"

---

## 一、探测清单（五条指定目标，逐条实测结果）

| # | 绝对路径 | 存在 | 实测类型 / 大小 / 时间 |
|---|----------|------|------------------------|
| 1 | `C:\Users\caocaobi\.claude\` | 是 | 目录，含 30+ 子项，最后修改 2026-11-20 23:47 |
| 2 | `C:\Users\caocaobi\.claude.json` | 是 | 文件，82774 字节，2026-11-20 21:05 |
| 3 | `C:\Users\caocaobi\AppData\Roaming\Claude\` | 是 | 目录（Desktop GUI 用户数据根），含 `claude_desktop_config.json` |
| 4 | `C:\Users\caocaobi\AppData\Local\AnthropicClaude\` | **否** | `ls: cannot access ... No such file or directory` |
| 5 | `C:\Users\caocaobi\CLAUDE.md` | **否** | `ls: cannot access ... No such file or directory`（用户级 CLAUDE.md 实际落在 `.claude\CLAUDE.md`，见下） |

否定结论均为全路径 `ls -la` 实测，非推断。

---

## 二、目录树（精简，绝对路径为根）

```
C:\Users\caocaobi\.claude\                         ← CLI 全局配置根（内容极丰富，非"基本不用"）
├─ CLAUDE.md                          (13876B)     ← 用户级全局规则，KEEP
├─ CLAUDE.md.bak-20261115-fe          (11063B)     ← 备份
├─ settings.json                      (8434B)      ← CLI 主配置（env/hooks/statusLine/model 路由）
├─ settings.local.json                (1450B)      ← CLI 本地配置（impeccable hooks）
├─ settings.json.pebrel-bak           (728B)       ← 备份
├─ config.json                        (116B)       ← API key 白名单（含明文，见脱敏节）
├─ .claude.json → (无，此文件在 C:\Users\caocaobi\.claude.json)  见探测清单 #2
├─ figma-connections.json             (1038B)
├─ pixall-vault-key                   (43B)        ← 疑似密钥文件，未读取（规避敏感）
├─ history.jsonl / .last-cleanup / .last-update-result.json
├─ skills\                            (31 个 SKILL.md，见清单)
├─ skills$  → 符号链接指向 C:\Users\caocaobi\.agents\skills$  ← 该目标实测不存在（悬空链接）
├─ agents\                            (32 个 .md：25 顶层 + ccg\ 7)
├─ commands\                          (23 个 .md，全部在 ccg\ 子目录)
├─ rules\                             (3 个：ccg-codegraph / ccg-skill-routing / ccg-skills)
├─ hooks\ccg\                         (6 个 .js + package.json)
├─ plugins\                           (2 个 marketplace 缓存 + installed_plugins.json 等)
├─ projects\<项目>\memory\            (39 个 memory 目录，27 个 MEMORY.md)
├─ scripts\  bin\  daemon\  ide\  debug\  telemetry\  state\  cache\  downloads\
├─ sessions\  session-env\  file-history\  shell-snapshots\  paste-cache\
├─ plans\  scheduled-tasks\  backups\  keysmith\  .ccg\
└─ (无 memory\ 顶层目录 — 已实测：C:\Users\caocaobi\.claude\memory 不存在)

C:\Users\caocaobi\.claude.json                       ← CLI 全局状态文件（82774B）
└─ 顶层键含：mcpServers(行1045)、projects、skillUsage、pluginUsage、
   env、disabledMcpServers、numStartups、machineID/userID 等（见归属节）

C:\Users\caocaobi\AppData\Roaming\Claude\            ← Desktop GUI 用户数据根
├─ claude_desktop_config.json          (1026B)      ← Desktop MCP 配置
├─ claude_desktop_config.json.bak-20261114-222133-figmafix (839B)
├─ config.json                         (1190B)      ← Desktop 窗口/显示偏好（非 MCP）
├─ developer_settings.json             (27B)        ← {"allowDevTools": true}
├─ git-worktrees.json / ant-did / fcache
├─ Cache\ Code Cache\ GPUCache\ Dawn*\ IndexedDB\ Local Storage\ Network\
├─ Partitions\ Session Storage\ SharedStorage\ WebStorage\ blob_storage\
├─ logs\ sentry\ Crashpad\ DIPS
└─ 实测无 skills\ / agents\ / memory\ / CLAUDE.md（Desktop 不在此放这些）
```

实测补充：`find "C:\Users\caocaobi\AppData\Roaming\Claude" -maxdepth 2 -iname skills/agents/memory/CLAUDE.md` 无输出 → Desktop 用户数据目录内不存在 agent 工作流资产。

---

## 三、逐项摘要

### 3.1 关键配置文件

- `C:\Users\caocaobi\.claude\CLAUDE.md`（Read 核验，第 1-15 行）：标题"# 全局强制规则——检索先行（实例版）"。开头声明"本文件为用户级全局规则（实例版 = 模板版 + 个人化条目）。三处同步落位：`~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`——修改时三处同步。模板版来源：仓库 `.claude/rules/search-first-rules.md`（公开内容）。"含"检索先行（双通道，硬规则）"及 search-gate hook 硬强制。**跨 harness 关键耦合点：与 Codex、`.agents` 三方同步。**
- `C:\Users\caocaobi\.claude\settings.json`（8434B，235 行）：CLI 主配置。含 `modelSettings`（大量 mythos-magpie-* / anthropic-magpie-* 的 autoCompactWindow）、`autoUpdatesChannel: latest`、`enableWorkflows: true`、`statusLine`（node 调 `scripts\skillcompass-status.js`）、`env`（`CLAUDE_CODE_MODEL_CAPABILITIES`、`CLAUDE_CODE_MAX_CONTEXT_TOKENS=1048576`、`ANTHROPIC_AUTH_TOKEN=PROXY_MANAGED`、`ANTHROPIC_BASE_URL=http://127.0.0.1:15721`、多个 `ANTHROPIC_DEFAULT_*_MODEL_NAME` 指向 DeepSeek/GLM 等代理模型）、`hooks`（`UserPromptSubmit` 调 `workflow-state.js` + `skill-router.js`；`SessionStart` 等）。**属 CLI，Desktop 不读此文件。**
- `C:\Users\caocaobi\.claude\settings.local.json`（1450B）：CLI 本地。description="Impeccable design detector: immediate-tier checks after Edit/Write on UI files, full-rule deep pass on Stop." 注册 `SessionStart`/`PostToolUse`(matcher `Edit|Write`)/`Stop` 三个 hook，均调 `skills\impeccable\scripts\impeccable hook`。**属 CLI。**
- `C:\Users\caocaobi\.claude\config.json`（116B）：`{"primaryApiKey":"any","customApiKeyResponses":{"approved":["8qlIdYaM…已脱敏"]}}`。明文 approved key 已脱敏（原值已读但不转录）。
- `C:\Users\caocaobi\.claude\AppData...` 无关；`C:\Users\caocaobi\AppData\Roaming\Claude\claude_desktop_config.json`（1026B）：Desktop MCP 配置，详见第六节。
- `C:\Users\caocaobi\AppData\Roaming\Claude\developer_settings.json`：`{"allowDevTools": true}`（Desktop 开发者工具开关）。

### 3.2 Skills（31 个，路径 `C:\Users\caocaobi\.claude\skills\<name>\SKILL.md`）

> 已逐个读 frontmatter 的 name + description 开头。中文条目以 Read 工具核验。

| 目录名 | 一句话摘要（取自 description 开头，截断） |
|--------|------------------------------------------|
| a11y-debugging | 用 Chrome DevTools MCP 做无障碍(a11y)调试与审计，基于 web.dev 规范 |
| banner-design | 设计社媒/广告/网站 hero/创意/印刷横幅，多种艺术指导 |
| brainstorming | 任何创造性工作前必须使用：探索意图、需求与设计 |
| brand | 品牌声音、视觉识别、信息框架、资产管理与一致性 |
| chrome-devtools | 经 MCP 用 Chrome DevTools 做调试、故障排查与浏览器自动化 |
| design-system | Token 架构、组件规格与幻灯片生成（三层 token：primitive→semantic→component）|
| design-taste-frontend | tasteskill 2.5.1 反套话(anti-slop)前端技能，做 figma.com/x.ai 级公司网站 |
| design | 综合设计：品牌、token、UI styling、logo 生成(55 风格)、CIP(50 交付物) |
| diagnose | 严谨诊断循环：复现→最小化→假设→插桩→修复→回归测试 |
| docx | 创建/读取/编辑 Word(.docx) 文档 |
| executing-plans | 有书面实施计划时，在独立会话中带审查检查点执行 |
| fe-offline-design | 现代前端高质设计与离线开发规范：无CDN/单文件自包含/双击即运行(file://)，anti-ui-slop |
| fe-ui-inspect | 前端大型任务与复杂 UI 自动化诊断：最小化截图依赖，代码化提取 DOM/样式/布局 |
| find-skills | 帮用户发现并安装 agent skills |
| frontend-design | 创建有辨识度、生产级、高设计质量的前端界面，避免通用 AI 审美 |
| handoff | 把当前会话压缩成交接文档供另一 agent 接手 |
| impeccable | 设计/重设计/审查/打磨前端界面（网站、落地页、仪表盘等） |
| pdf | 处理 PDF：读取/提取文本表格/合并/拆分等 |
| powershell-windows | PowerShell Windows 模式：关键陷阱、运算符语法、错误处理 |
| pptx | 任何涉及 .pptx 的任务：创建/读取/解析幻灯片 |
| skill-compass | 评估 skill 质量、找最弱维度并定向改进，跟踪使用情况（含 commands: skillcompass）|
| skill-creator | 创建/改进/测量 skill 性能，运行 evals |
| slides | 用 Chart.js + design tokens 创建策略性 HTML 演示文稿 |
| systematic-debugging | 遇到任何 bug/测试失败/异常行为时使用，先于提出修复 |
| ui-styling | 用 shadcn/ui + Tailwind + canvas 创建美观无障碍界面 |
| ui-ux-pro-max | Web/移动/桌面 UI/UX 设计智能，用于设计/构建/审查/修复界面 |
| verification-before-completion | 宣称完成/提交前必须运行验证命令并确认输出 |
| web-interface-guidelines | Vercel Web Interface Guidelines：MUST/SHOULD/NEVER 规则构建无障碍高性能 UI |
| write-a-skill | 创建结构良好、渐进披露、带资源包的新 agent skill |
| writing-plans | 有规格/多步任务需求时，动手前写计划 |
| xlsx | 电子表格为主要输入/输出时（.xlsx/.xlsm/.csv/.tsv）使用 |

异常项：`C:\Users\caocaobi\.claude\skills\+tgt if not tgt.startswith("(非") else tgt}')` —— 一个名字被 shell 片段污染的空目录（无 SKILL.md），实测存在，疑似误操作残留。

### 3.3 Agents（32 个，路径 `C:\Users\caocaobi\.claude\agents\`）

顶层 25 个（name 与文件名有出入，列 name）：
ai-engineer（生产级 LLM/RAG/agent）、comprehensive-review-architect-review（架构评审）、api-scaffolding-backend-architect（后端/API 架构）、code-documentation-code-reviewer（代码审查）、agent-orchestration-context-manager（上下文工程）、debugging-toolkit-debugger（调试）、cicd-automation-devops-troubleshooter（DevOps 排障）、code-documentation-docs-architect（技术文档）、distributed-debugging-error-detective（错误侦探）、application-performance-frontend-developer（React 前端）、impeccable-asset-producer / impeccable-documenter / impeccable-finish-reviewer / impeccable-manual-edit-applier（Impeccable 系列四件套）、application-performance-performance-engineer（性能工程）、prompt-engineer（提示词工程）、python-pro、backend-development-security-auditor（安全审计）、team-debugger（假设驱动调试）、team-implementer（并行功能实现）、team-lead（团队编排）、team-reviewer（多维代码审查）、backend-development-test-automator（测试）、typescript-pro、vps-ops（VPS 运维，含主机 20.214.156.116 — 非凭据，按原文记录）。

`ccg\` 子目录 7 个（中文，Read 核验）：get-current-datetime（执行日期命令仅返回原始输出）、init-architect（自适应初始化：根级简明+模块级详尽，分阶段遍历回报覆盖）、planner（📅任务规划师—WBS 分解功能需求为可执行任务）、team-architect（🏗️架构师—扫描代码库、综合多模型分析、输出架构蓝图与文件分配矩阵）、team-qa（🧪 QA 工程师—检测测试框架、编写测试、运行全量测试+lint+typecheck）、team-reviewer（🔩代码审查员—综合 Codex/Gemini 审查结果，分级输出 Critical/Warning/Info）、ui-ux-designer（🎨 UI/UX 设计师—为前端功能生成页面结构、组件拆分与交互流程设计）。

### 3.4 Commands（23 个，全部在 `C:\Users\caocaobi\.claude\commands\ccg\`）

adsense-site-auditor、bt-panel、clean-branches、commit、context、frontend-design、gen-docs、go、hi、init、rollback、scrapling、seo-page-builder、spec-impl、spec-init、spec-plan、spec-research、spec-review、verify-change、verify-module、verify-quality、verify-security、worktree。
样例 `init.md`（Read 核验）：frontmatter `description: '初始化项目 AI 上下文：生成根级与模块级 CLAUDE.md 索引'`，正文"以「根级简明 + 模块级详尽」策略生成项目 AI 上下文文档"。

### 3.5 Rules / Hooks / Plugins / Memory

- `C:\Users\caocaobi\.claude\rules\`：ccg-codegraph.md、ccg-skill-routing.md、ccg-skills.md（3 个 CCG 规则）。
- `C:\Users\caocaobi\.claude\hooks\ccg\`：session-start.js、skill-router.js、subagent-context.js、task-utils.js、workflow-state.js + package.json（CLI hook 脚本，被 settings.json / settings.local.json 引用）。
- `C:\Users\caocaobi\.claude\plugins\`：两个 marketplace 缓存 `claude-code-workflows`、`claude-plugins-official`；缓存插件含 agent-orchestration / agent-teams / comprehensive-review / error-diagnostics / code-review / feature-dev / session-report / commit-commands / agent-sdk-dev；另有 installed_plugins.json、known_marketplaces.json、blocklist.json、store\。marketplace 内自带 CLAUDE.md、AGENTS.md（属插件资产，非本机用户配置）。
- Memory：`C:\Users\caocaobi\.claude\projects\<项目>\memory\` —— 实测 39 个 memory 目录、27 个 MEMORY.md。项目覆盖多个 D:\Repo\... 仓库（如 `D--Repo-Claude-repo-Task-win`、`D--Repo-Github-repo-Pubilc-ALL-SUB-HUB` 等）。**注意：任务给的目标仓库 `trellis-card` 对应 project 路径未在本次 memory 列表中出现（列表被 head 截断部分，未做全量匹配，标记为未完全覆盖）。**

---

## 四、Desktop（GUI）/ CLI 配置归属

| 配置 | 绝对路径 | 归属 | 判据 |
|------|----------|------|------|
| claude_desktop_config.json | `C:\Users\caocaobi\AppData\Roaming\Claude\claude_desktop_config.json` | **Desktop** | 位于 GUI 用户数据根，Desktop 标准 MCP 文件名，含 `preferences.coworkWebSearchEnabled` |
| Roaming\Claude\config.json / developer_settings.json / 各类 Cache | `C:\Users\caocaobi\AppData\Roaming\Claude\` | **Desktop** | Electron 应用用户数据（窗口位置、GPUCache、IndexedDB 等） |
| settings.json | `C:\Users\caocaobi\.claude\settings.json` | **CLI** | 含 `CLAUDE_CODE_*` env、`statusLine`、`hooks`、`modelSettings` 等 CLI 专属字段 |
| settings.local.json | `C:\Users\caocaobi\.claude\settings.local.json` | **CLI** | SessionStart/PostToolUse/Stop hooks 格式属 Claude Code |
| .claude.json | `C:\Users\caocaobi\.claude.json` | **CLI** | 含 `numStartups`、`mcpServers`、`projects`、`skillUsage`、`disabledMcpServers` 等 CLI 全局状态键 |
| config.json(.claude) | `C:\Users\caocaobi\.claude\config.json` | **CLI** | API key 白名单，CLI 认证 |
| skills / agents / commands / rules / hooks / scripts | `C:\Users\caocaobi\.claude\` 下各子目录 | **CLI** | Claude Code 的标准扩展点；Desktop 实测无这些目录 |
| CLAUDE.md | `C:\Users\caocaobi\.claude\CLAUDE.md` | **跨 harness 共享** | 明文声明三处同步：`.claude\CLAUDE.md`、`~/.codex\AGENTS.md`、`~/.agents\AGENTS.md` |

**结论（事实）**：虽然主人自述"CLI 基本不用"，但 `.claude\` 与 `.claude.json` 内存在一套**极其完整且近期活跃**（多处 2026-11-20/21 修改）的 CLI 工作流配置：31 skills、32 agents、23 commands、hooks、plugins、39 memory 目录。Desktop 侧则只有 MCP + GUI 偏好，无任何 agent 工作流资产。**推断**：跨 harness 统一工作流时，真正的"资产主体"在 CLI 侧，Desktop 侧主要靠 MCP 接入；两边目前是分离的两套，未发现自动同步机制（除 CLAUDE.md 明文声明的人工三处同步约定）。

---

## 五、MCP 清单（两处，均实测读取）

### 5.1 Desktop：`C:\Users\caocaobi\AppData\Roaming\Claude\claude_desktop_config.json`
mcpServers（4）：
1. `tavern-surfaces` — command=`C:\Users\caocaobi\.mcpcell\bin\mcpcell-run.exe`，args=`-- python D:/Repo/Tavern-repo/tavern-harness/mcp/tavern-surfaces.py`
2. `figma` — mcpcell-run.exe → `C:\nvm4w\nodejs\node.exe C:\Users\caocaobi\.mcpcell\wrappers\figma-shim.mjs --stdio --image-dir C:\Users\caocaobi\.mcpcell\figma-images`
3. `awesome-copilot` — mcpcell-run.exe → `docker run -i --rm ghcr.io/microsoft/mcp-dotnet-samples/awesome-copilot:latest`
4. `everything` — url=`http://127.0.0.1:8285/`
preferences：`coworkWebSearchEnabled: true`

### 5.2 CLI：`C:\Users\caocaobi\.claude.json` 的 mcpServers（行 1045 起，8 个）
1. `firecrawl` — http `https://mcp.firecrawl.dev/v2/mcp`
2. `tinyfish` — http `https://agent.tinyfish.ai/mcp?...`，header `X-API-Key: ${TINYFISH_API_KEY}`（环境变量引用，未明文，无需脱敏）
3. `parallel` — http `https://search.parallel.ai/mcp`
4. `anysearch` — http `https://api.anysearch.com/mcp`
5. `tavern-surfaces` — stdio mcpcell-run.exe → python（同 Desktop 的脚本）
6. `figma` — stdio mcpcell-run.exe → node figma-shim.mjs（同 Desktop）
7. `chrome-devtools` — stdio mcpcell-run.exe → node `chrome-devtools-mcp.js`
8. `shadcn` — stdio mcpcell-run.exe → node `shadcn\dist\index.js mcp`
另有顶层 `disabledMcpServers` 键（未逐项展开）。
**交集**：`tavern-surfaces`、`figma` 同时出现在 Desktop 与 CLI，且都经 `.mcpcell\bin\mcpcell-run.exe` 启动 → 已存在"一处配置、两 harness 共用"的既成模式（推断：mcpcell 可能是统一 MCP 载体的候选，但本报告不做方案判断）。

---

## 六、脱敏记录（明文密钥不转录）

- `C:\Users\caocaobi\.claude\config.json`：`customApiKeyResponses.approved[0]` 原值已读，报告内记为 `8qlIdYaM…已脱敏`；`primaryApiKey` 值 `"any"`（非真实密钥，按原文保留）。
- `C:\Users\caocaobi\.claude\pixall-vault-key`（43B）：疑似密钥，**未读取**，无内容外泄。
- `.claude.json` 中 `ANTHROPIC_AUTH_TOKEN=PROXY_MANAGED` 为占位符非明文密钥；`machineID`/`userID` 为标识非密钥，未转录。

---

## 七、未覆盖 / 存疑（如实列出）

1. `C:\Users\caocaobi\.claude.json`（82KB）只解析了顶层键、env、hooks 开头与 mcpServers 段；`projects`、`skillUsage`、`pluginUsage`、`disabledMcpServers`、各 project 内嵌 mcpServers（行 1160/1167/1213/1259/1440/1486/1561/1618/1693 等）**未逐项展开**。
2. `C:\Users\caocaobi\.claude\settings.json` 235 行，已读约前 130 行（modelSettings/env/hooks 起始）；剩余 hooks 明细未逐条核验。
3. memory 列表经 `head -30` 截断，未确认目标仓库 `trellis-card` 对应 project 是否存在 memory（见 3.5）。
4. 符号链接 `C:\Users\caocaobi\.claude\skills$` 指向 `C:\Users\caocaobi\.agents\skills$` 实测不存在；另外三个同步目标 `C:\Users\caocaobi\.codex\AGENTS.md`、`C:\Users\caocaobi\.agents\AGENTS.md` 本次**未探测**（不在任务清单内），建议主代理补查以确认三分同步是否真实成立。
5. 所有中文 frontmatter 均经 Read 工具核验；未逐字转录超长 description 的尾部（skill-compass / web-interface-guidelines / design-taste-frontend 只取开头数行）。

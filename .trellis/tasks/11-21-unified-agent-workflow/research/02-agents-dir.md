# 02 — `C:\Users\caocaobi\.agents\` 全机探查报告

> 探查时间：2026-11-21　探查人：scout（只读）
> 范围：`C:\Users\caocaobi\.agents\`（全目录）+ 对比 `C:\Users\caocaobi\.zcode\skills\`
> 约束：单条命令 ≤10 秒、只读、实测为准、无猜测。所有路径均为实测绝对路径。
> 脱敏说明：本目录未发现口令/token/密钥；含本机路径与本地代理地址，按原样保留（非凭据）。

---

## 0. 核心结论（先看）

1. `.agents\` 是一个 **git 仓库**（remote `https://github.com/jiozhaoyue/agents.git`），根有 `AGENTS.md`（13.7 KB，13 节全局铁律）+ 3 份 `.bak` + `.skill-lock.json`（45 KB，v3，记录 skill 来源/哈希）+ `fe-design-rules.mjs`（ZCode SessionStart hook 注入前端铁律）。
2. `.agents\skills\` 下有 **32 个 skill 条目**，但只有 **12 个是真实目录**，其余 **20 个是符号链接**，指向 `.cc-switch\skills\`、`.copilot\installed-plugins\...\superpowers\skills\`。
3. `.zcode\skills\` 下 **35 个条目全部是符号链接**，指向 `.claude\skills\`（31 个）与 `.codex\skills\.system\`（4 个：imagegen/openai-docs/review-agent/skill-installer）。
4. 两目录名字重合 **31 个**；`.agents` 独有 **1 个**（`microsoft-foundry`）；`.zcode` 独有 **4 个**（全部来自 `.codex\skills\.system\`）。
5. **重要推断**：两目录都只是「链接农场 / 装配层」，都不是 skill 内容真源。`.agents` 的链出目标是 `.cc-switch` + `.copilot`，`.zcode` 的链出目标是 `.claude` + `.codex`。真正的内容真源候选是这 4 个下游目录（本次未展开，交主代理判断）。
6. `.agents` 内 **没有** `agents/`、`subagents/`、`roles/` 之类的 agent 角色定义目录；只有 skill + 一份全局规则 `AGENTS.md`。agent 角色定义若存在，不在此目录（本次范围未覆盖 `.claude/agents` / `.codex` 等，未验证）。

---

## 1. 目录树（分层实测）

### 1.1 `C:\Users\caocaobi\.agents\`（根层）

| 条目 | 类型 | 大小 | 说明 |
| :--- | :--- | :--- | :--- |
| `.git\` | 目录 | — | git 仓库元数据；remote `https://github.com/jiozhaoyue/agents.git` |
| `.gitignore` | 文件 | 1078 B | 排除 33 个宿主 junction skill 目录（见 §4.3） |
| `.skill-lock.json` | 文件 | 45072 B | skill 安装锁，version 3，记录 source/sourceUrl/skillPath/hash |
| `AGENTS.md` | 文件 | 13772 B | 全局强制规则（实例版），13 节 |
| `AGENTS.md.bak-20260924-batch4b` | 文件 | 5881 B | 备份 |
| `AGENTS.md.bak-20261115-fe` | 文件 | 10959 B | 备份 |
| `AGENTS.md.bak_pardon_20260904` | 文件 | 3457 B | 备份 |
| `fe-design-rules.mjs` | 文件 | 2825 B | ZCode 全局 SessionStart hook（前端铁律注入） |
| `mcp_config.json` | 文件 | 131 B | MCP：`everything`，`http://127.0.0.1:8285/`，timeout 8s |
| `skills\` | 目录 | — | 32 个 skill 条目（12 实目录 + 20 软链） |
| `skills_disabled\` | 目录 | — | 49 个被禁用 skill + manifest + 恢复脚本 |

### 1.2 `C:\Users\caocaobi\.agents\skills\`（32 条）

**真实目录（12）**：`a11y-debugging`、`banner-design`、`brand`、`chrome-devtools`、`design`、`design-system`、`design-taste-frontend`、`microsoft-foundry`、`slides`、`ui-styling`、`ui-ux-pro-max`、`web-interface-guidelines`
另有隐藏状态目录 `.skill-learning\`（config.json / enqueue.log / last-enqueue.json / last-review.json / queue/，非 skill）。

**符号链接（20）**——`名 -> 目标`：

| skill | 链出目标 |
| :--- | :--- |
| `brainstorming` | `C:\Users\caocaobi\.copilot\installed-plugins\superpowers-marketplace\superpowers\skills\brainstorming` |
| `executing-plans` | 同上 superpowers\skills\executing-plans |
| `systematic-debugging` | 同上 superpowers\skills\systematic-debugging |
| `verification-before-completion` | 同上 superpowers\skills\verification-before-completion |
| `writing-plans` | 同上 superpowers\skills\writing-plans |
| `diagnose` | `C:\Users\caocaobi\.cc-switch\skills\diagnose` |
| `docx` | `C:\Users\caocaobi\.cc-switch\skills\docx` |
| `fe-offline-design` | `C:\Users\caocaobi\.cc-switch\skills\fe-offline-design` |
| `fe-ui-inspect` | `C:\Users\caocaobi\.cc-switch\skills\fe-ui-inspect` |
| `find-skills` | `C:\Users\caocaobi\.cc-switch\skills\find-skills` |
| `frontend-design` | `C:\Users\caocaobi\.cc-switch\skills\frontend-design` |
| `handoff` | `C:\Users\caocaobi\.cc-switch\skills\handoff` |
| `impeccable` | `C:\Users\caocaobi\.cc-switch\skills\impeccable` |
| `pdf` | `C:\Users\caocaobi\.cc-switch\skills\pdf` |
| `powershell-windows` | `C:\Users\caocaobi\.cc-switch\skills\powershell-windows` |
| `pptx` | `C:\Users\caocaobi\.cc-switch\skills\pptx` |
| `skill-compass` | `C:\Users\caocaobi\.cc-switch\skills\skill-compass` |
| `skill-creator` | `C:\Users\caocaobi\.cc-switch\skills\skill-creator` |
| `write-a-skill` | `C:\Users\caocaobi\.cc-switch\skills\write-a-skill` |
| `xlsx` | `C:\Users\caocaobi\.cc-switch\skills\xlsx` |

### 1.3 `C:\Users\caocaobi\.agents\skills_disabled\`（49 skill + 2 文件）

- 飞书系 26：`lark-approval`、`lark-apps`、`lark-attendance`、`lark-base`、`lark-calendar`、`lark-contact`、`lark-doc`、`lark-drive`、`lark-event`、`lark-im`、`lark-mail`、`lark-markdown`、`lark-minutes`、`lark-note`、`lark-okr`、`lark-openapi-explorer`、`lark-shared`、`lark-sheets`、`lark-skill-maker`、`lark-slides`、`lark-task`、`lark-vc`、`lark-vc-agent`、`lark-whiteboard`、`lark-wiki`、`lark-workflow-meeting-summary`、`lark-workflow-standup-report`
- Azure 系 11：`azure-compute`、`azure-cost-optimization`、`azure-deploy`、`azure-diagnostics`、`azure-observability`、`azure-prepare`、`azure-resource-lookup`、`azure-resource-visualizer`、`azure-storage`、`azure-validate`
- 运维/网络 9：`apache`、`nginx`、`systemd`、`firewall`、`ssh`、`ssl-tls`、`network-tools`、`system-admin`、`user-permissions`
- 数理 3：`math`、`physics-solver`、`sympy`
- 文件：`disabled_manifest.json`（timestamp `2026-09-23 17:12:53`，`disabled_count: 49`，`source: C:/Users/caocaobi/.agents/skills`，`not_found: []`）、`restore_global_skills.py`（581 B 恢复脚本，未执行）

---

## 2. 逐 skill 一句话摘要（32 条，均读 SKILL.md frontmatter 开头）

出处统一为 `C:\Users\caocaobi\.agents\skills\<名>\SKILL.md`；软链项读到的是其链出目标同一文件。

| skill | 一句话摘要 | 类型 |
| :--- | :--- | :--- |
| `a11y-debugging` | 用 Chrome DevTools MCP 做无障碍调试/审计（语义 HTML、ARIA、焦点、键盘、点击区、对比度），基于 web.dev 指南。 | 实目录 |
| `banner-design` | 设计社媒/广告/网站 hero/印刷多格式横幅，多艺术方向 + 可选生成视觉；作者 claudekit，MIT。 | 实目录 |
| `brainstorming` | 任何创造性工作前必须使用：探索意图、需求与设计，再进入实现（superpowers）。 | 软链 |
| `brand` | 品牌声音、视觉识别、信息框架、资产管理、一致性；品牌内容/语气/合规触发。claudekit。 | 实目录 |
| `chrome-devtools` | 通过 MCP 用 Chrome DevTools 做调试、浏览器自动化、性能与网络分析；不适用 `--slim` 模式。 | 实目录 |
| `design` | 统一设计总入口：品牌/tokens/UI/logo（55 风格）/CIP（50 交付物）/HTML 幻灯片/banner/icon/社交图。claudekit v2.1.0。 | 实目录 |
| `design-system` | 令牌架构（primitive→semantic→component 三层）、组件规格、CSS 变量、策略性幻灯片生成。claudekit。 | 实目录 |
| `design-taste-frontend` | tasteskill 2.5.1 反 slop 前端：真实照片/产品 UI、一屏一 section、浏览器检查器与 finish gate，做公司/产品站。 | 实目录 |
| `diagnose` | 硬 bug/性能回归的纪律化诊断闭环：复现→最小化→假设→插桩→修复→回归测试。 | 软链 |
| `docx` | 创建/读/改 Word .docx（目录、标题、页码、图片、修订批注、格式转换）；专有许可。 | 软链 |
| `executing-plans` | 已有实现计划时，在独立会话中按审查检查点执行（superpowers）。 | 软链 |
| `fe-offline-design` | 中文：现代前端高质设计 + 离线规范，强制 nocdn/htmlone/双击即运行，吸收 anti-ui-slop。 | 软链 |
| `fe-ui-inspect` | 中文：大型前端任务 UI 诊断，优先 Playwright/DevTools 代码化提取 DOM/样式/盒模型/监听器，减少截图依赖。 | 软链 |
| `find-skills` | 用户问「怎么做 X / 有没有 X 技能」时，帮助发现与安装可安装 agent skill。 | 软链 |
| `frontend-design` | 产出有辨识度的生产级前端界面，避免通用 AI 审美（网站/落地页/dashboard/组件）。 | 软链 |
| `handoff` | 把当前会话压缩成 handoff 文档，交给另一个 agent 接续。 | 软链 |
| `impeccable` | v4.9.1：设计/重设计/评审/审计/打磨前端界面（含 UX、排版、色彩、动效、可访问性、DESIGN.md 提取），配 detect 检测器。 | 软链 |
| `microsoft-foundry` | 端到端构建/部署/评估/微调/管理 Microsoft Foundry 代理与模型；Microsoft 官方 v1.2.35，MIT。 | 实目录 |
| `pdf` | PDF 全流程：抽取文本/表格、合并拆分旋转、水印、加密、填表、OCR；专有许可。 | 软链 |
| `powershell-windows` | PowerShell Windows 模式：关键陷阱、运算符语法、错误处理；allowed-tools 限定。 | 软链 |
| `pptx` | 凡涉及 .pptx 即触发：创建/读取/编辑/合并拆分幻灯片、模板、备注、批注；专有许可。 | 软链 |
| `skill-compass` | v1.0.0：评估 skill 质量、找最弱维度定向改进，并跟踪使用情况识别闲置/风险 skill。 | 软链 |
| `skill-creator` | 创建/改进 skill 并度量表现：eval、benchmark 方差分析、优化描述触发准确度。 | 软链 |
| `slides` | 用 Chart.js + 设计令牌做策略性 HTML 演示，含数据可视化与响应式布局。claudekit。 | 实目录 |
| `systematic-debugging` | 遇到任何 bug/测试失败/异常，提修复前先用的系统化调试流程（superpowers）。 | 软链 |
| `ui-styling` | 用 shadcn/ui + Tailwind + canvas 做美观可访问 UI、设计系统、暗色模式、海报。claudekit。 | 实目录 |
| `ui-ux-pro-max` | 可检索本地 UI/UX 智能库：80 风格/192 配色/74 字体对/120 UX 准则/105 图标/25 图表/22 技术栈。 | 实目录 |
| `verification-before-completion` | 声称完成/修复前必须跑验证命令并确认输出，「证据先于断言」（superpowers）。 | 软链 |
| `web-interface-guidelines` | Vercel Web Interface Guidelines：MUST/SHOULD/NEVER 规则做可访问、快速 Web UI，与 frontend-design/impeccable 搭配。 | 实目录 |
| `write-a-skill` | 创建结构正确、渐进披露、带资源的 agent skill。 | 软链 |
| `writing-plans` | 有多步任务规格/需求时，在动代码前先写实现计划（superpowers）。 | 软链 |
| `xlsx` | 电子表格为主输入/输出时用：读写编辑 .xlsx/.xlsm/.csv/.tsv、公式、图表、清洗；专有许可。 | 软链 |

> 摘要中「专有许可」指 SKILL.md frontmatter `license: Proprietary. LICENSE.txt has complete terms`，非本次判断。

---

## 3. 双目录重合 / 独有对比（实测名字集合）

- `.agents\skills\`（启用层）共 **32** 条；`.zcode\skills\` 共 **35** 条。
- 重合 **31**；`.agents` 独有 **1**；`.zcode` 独有 **4**。

### 3.1 重合清单（31，两目录同名）

`a11y-debugging`、`banner-design`、`brainstorming`、`brand`、`chrome-devtools`、`design`、`design-system`、`design-taste-frontend`、`diagnose`、`docx`、`executing-plans`、`fe-offline-design`、`fe-ui-inspect`、`find-skills`、`frontend-design`、`handoff`、`impeccable`、`pdf`、`powershell-windows`、`pptx`、`skill-compass`、`skill-creator`、`slides`、`systematic-debugging`、`ui-styling`、`ui-ux-pro-max`、`verification-before-completion`、`web-interface-guidelines`、`write-a-skill`、`writing-plans`、`xlsx`

> 注意：同名不等于同源。重合 31 个中，`.agents` 侧 20 个链到 `.cc-switch`/`.copilot`，`.zcode` 侧 31 个链到 `.claude`。即两目录对同一 skill 名可能指向不同实体的内容——**是否同版本未逐一比对内容哈希，未验证**。

### 3.2 `.agents` 独有（1）

| skill | 类型 | 说明 |
| :--- | :--- | :--- |
| `microsoft-foundry` | 真实目录 | Microsoft 官方 Foundry skill v1.2.35；`.zcode` 无此项 |

### 3.3 `.zcode` 独有（4，全部来自 `.codex\skills\.system\`）

| skill | 链出目标 |
| :--- | :--- |
| `imagegen` | `C:\Users\caocaobi\.codex\skills\.system\imagegen` |
| `openai-docs` | `C:\Users\caocaobi\.codex\skills\.system\openai-docs` |
| `review-agent` | `C:\Users\caocaobi\.codex\skills\.system\review-agent` |
| `skill-installer` | `C:\Users\caocaobi\.codex\skills\.system\skill-installer` |

### 3.4 链出目标分布（关键结构性事实）

| 装配目录 | 链向 `.cc-switch\skills` | 链向 `.copilot\...\superpowers` | 链向 `.claude\skills` | 链向 `.codex\skills\.system` | 真实目录 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `.agents\skills` | 15 | 5 | 0 | 0 | 12 |
| `.zcode\skills` | 0 | 0 | 31 | 4 | 0 |

---

## 4. 角色定义与规则文件清单

### 4.1 agent 角色定义

- **实测否定**：对 `C:\Users\caocaobi\.agents\` 做 `find -maxdepth 4 -type d -iname 'agent*' -o -iname 'role*' -o -iname 'subagent*'`，仅命中 2 个 **skill 内部**目录，均非 agent 角色定义：
  - `C:\Users\caocaobi\.agents\skills\microsoft-foundry\foundry-agent\agent-optimizer`（Foundry 代理优化器子资源）
  - `C:\Users\caocaobi\.agents\skills_disabled\lark-apps\creative-design\agents`（飞书创意设计子资源）
- 结论：`.agents` 根层**无** `agents/`、`subagents/`、`roles/` 目录，也无 agent 角色 .md 文件（本次 `find` 范围 maxdepth 4，名称过滤已列尽）。
- **未覆盖**：`.claude\agents\`、`.codex\` 等其它 harness 的角色目录不在本次任务范围，**未验证**。

### 4.2 规则 / 配置文件清单（绝对路径）

| 文件 | 说明 |
| :--- | :--- |
| `C:\Users\caocaobi\.agents\AGENTS.md` | 主规则文件，13 节，13772 B；三处同步之一（见下） |
| `C:\Users\caocaobi\.agents\AGENTS.md.bak-20260924-batch4b` | 历史备份（5881 B） |
| `C:\Users\caocaobi\.agents\AGENTS.md.bak-20261115-fe` | 历史备份（10959 B） |
| `C:\Users\caocaobi\.agents\AGENTS.md.bak_pardon_20260904` | 历史备份（3457 B） |
| `C:\Users\caocaobi\.agents\fe-design-rules.mjs` | ZCode 全局 SessionStart hook；注入「前端设计与展示产出铁律」，由 `~/.zcode/cli/config.json` 调用，异常静默 exit 0 |
| `C:\Users\caocaobi\.agents\.skill-lock.json` | skill 安装锁 v3（45 KB），记录 source/sourceUrl/skillPath/hash |
| `C:\Users\caocaobi\.agents\mcp_config.json` | MCP `everything`：`http://127.0.0.1:8285/`，timeout 8s |
| `C:\Users\caocaobi\.agents\.gitignore` | 排除 33 个宿主 junction skill（多为 superpowers 系） |
| `C:\Users\caocaobi\.agents\skills_disabled\disabled_manifest.json` | 禁用清单，49 项 |
| `C:\Users\caocaobi\.agents\skills_disabled\restore_global_skills.py` | 恢复脚本（未执行） |
| `C:\Users\caocaobi\.agents\skills\.skill-learning\config.json` | skill 使用学习配置：`enabled:true`、`reviewAfterToolCalls:10`、`scope:global`、`writeApproval:notify` |

### 4.3 AGENTS.md 章节索引（供主代理定位）

行号出处：`C:\Users\caocaobi\.agents\AGENTS.md`

| 行 | 章节 |
| :--- | :--- |
| 2 | 铁律 0：任何配置写入与工具调用必须全程出声（IRON-RULE:REPORT-ALL-WRITES v1） |
| 12 / 18 | 全局强制规则——检索先行（实例版）/ 1. 双通道检索硬规则（WebSearch + GitHub API） |
| 30 | 2. 必须使用 diff 工具 |
| 34 | 3. 交互问答（重大方向决策必须先问用户） |
| 41 / 48 | 4.5 计划先行铁律（Trellis）/ 4.6 可选后端适配器模式 |
| 54 | 5. 个性化条目（全中文；Windows+PowerShell；本地代理；工作区路径；PARDON 流程） |
| 68 | 6. CyberDomain PARDON 治理铁律（高风险操作门禁表） |
| 81 | 7. 全局前端开发偏好（nocdn/htmlone/htmlc2r/fe-ui-inspect） |
| 90 | 8. 真源仓与工具仓纪律（私有远程 + 每次推送） |
| 102 | 9. Trellis 任务卫生（2026-10-23 全机扫描：59 项目/181 活跃/1135 归档） |
| 117 | 命令执行铁律：非阻塞 / 全并行 / 单命令 10 秒硬上限（NONBLOCK-EXEC-RULES v1） |
| 136 | 10. 禁止 AI 自测 / 自拟提示词互喂（AI-SELF-TEST-BAN，2026-11-04） |
| 146 / 153 / 165 | 13. 前端设计与展示产出铁律 / 13.1 设计流程强制 / 13.2 UI 文本铁律 |

**三处同步声明**（原文，`AGENTS.md:15`）：`~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`——修改时三处同步；模板版来源仓库 `.claude/rules/search-first-rules.md`。

---

## 5. 事实 / 推断 分离

**事实**（实测）：§1–§4 全部条目均来自本轮 `ls` / `find` / `sed` / `grep` / `git` 输出。

**推断**（明确标注，需主代理验证）：
1. `.agents` 与 `.zcode\skills` 均为装配/链接层，非 skill 内容真源；真源候选为 `.cc-switch\skills`、`.copilot\installed-plugins\...\superpowers\skills`、`.claude\skills`、`.codex\skills\.system`。
2. 同名 skill 在两目录可能版本不同（未做内容哈希比对）。验证建议：对重合 31 项逐一比对 SKILL.md 的 sha256。
3. `.agents` 的 git remote（github.com/jiozhaoyue/agents.git）可作为「统一 agent 工作流真源仓」候选——但仓库是否公开、是否含私有信息需主代理判断（本轮未联网核实 remote 可达性）。

**未能验证（需写操作或超出范围）**：
- 两目录同名 skill 内容是否一致——本轮只读比对了名字与部分 frontmatter，未逐项哈希。建议命令：`Get-FileHash` 对两目录 SKILL.md 对比。
- `.claude\agents\` / `.codex` 下是否有 agent 角色定义——不在本任务范围。
- `C:\Users\caocaobi\.agents\.git` 完整历史与分支——仅读 remote 与最近 3 条 log。

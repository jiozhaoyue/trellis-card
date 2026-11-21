# Codex Harness 全量重扫报告（v2）

- 扫描对象：`C:/Users/caocaobi/.codex/`（用户级 Codex harness 配置根）
- 扫描方式：只读探查（`ls` / `wc` / `readlink`）+ Read 工具逐份读全文；未修改、删除任何被盘点文件
- 唯一写入：本报告文件 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/03-codex-full.md`
- 报告日期：2026-11-21
- 出处约定：每条结论后以 `绝对路径:行号` 标注实文出处；统计类结论标注实际执行的命令与输出

---

## 0. 扫描覆盖清单（全部实测命中）

| 目标 | 实测路径 | 实测大小/数量 | 读取状态 |
| :--- | :--- | :--- | :--- |
| 全局指令文件 | `C:/Users/caocaobi/.codex/AGENTS.md` | 13772 B / 174 行 | Read 全文读完 |
| 主配置 | `C:/Users/caocaobi/.codex/config.toml` | 2288 B / 57 行 | Read 全文读完 |
| agents 角色 | `C:/Users/caocaobi/.codex/agents/default.toml` | 2439 B / 29 行 | Read 全文读完 |
| agents 角色 | `C:/Users/caocaobi/.codex/agents/vps-ops.toml` | 2330 B / 52 行 | Read 全文读完 |
| 规则主文件 | `C:/Users/caocaobi/.codex/rules/default.rules` | 1057 B / 9 行 | Read 全文读完 |
| 语言规则 | `C:/Users/caocaobi/.codex/rules/languages/golang.md` | 827 B / 9 行 | Read 全文读完 |
| 语言规则 | `C:/Users/caocaobi/.codex/rules/languages/python.md` | 708 B / 9 行 | Read 全文读完 |
| 语言规则 | `C:/Users/caocaobi/.codex/rules/languages/rust.md` | 816 B / 9 行 | Read 全文读完 |
| 语言规则 | `C:/Users/caocaobi/.codex/rules/languages/typescript.md` | 718 B / 9 行 | Read 全文读完 |
| hooks | `C:/Users/caocaobi/.codex/hooks.json` | 1260 B / 31 行 | Read 全文读完 |
| skills 软链 | `C:/Users/caocaobi/.codex/skills/` | 20 个软链 + 1 个 `.system/` 目录 | `ls -la` / `readlink` 实测 |
| skills 源仓 | `C:/Users/caocaobi/.cc-switch/skills/` | 151 项（含隐藏项计入后仍 151） | `ls -1` / `ls -1a \| wc -l` 实测 |

探测命令（均前台 < 10 秒完成）：
- `ls -la "C:/Users/caocaobi/.codex/"`
- `ls -la "C:/Users/caocaobi/.codex/agents/"`
- `ls -la "C:/Users/caocaobi/.codex/rules/"`
- `ls -la "C:/Users/caocaobi/.codex/rules/languages/"`
- `ls -la "C:/Users/caocaobi/.codex/skills/"`
- `printf 'cc-switch skills count: '; ls -1 "/c/Users/caocaobi/.cc-switch/skills/" | wc -l; printf 'codex skills symlink count: '; ls -1 "C:/Users/caocaobi/.codex/skills/" | grep -v '^\.system$' | wc -l` → 输出 `151` / `20`
- `printf 'cc-switch all entries incl hidden: '; ls -1a "/c/Users/caocaobi/.cc-switch/skills/" | grep -v -E '^\.$|^\.\.$' | wc -l` → 输出 `151`
- 软链有效性核验：`for s in .../skills/*; do [ -L "$s" ] && [ ! -e "$s" ] ...` → 断链数 `0`

---

## 1. AGENTS.md 逐节提炼（174 行全文）

实文路径：`C:/Users/caocaobi/.codex/AGENTS.md`。以下按该文件实际章节顺序逐节提炼，每条附行号出处。

### 1.0 铁律 0：REPORT-ALL-WRITES v1（L1–L10）
- `<!-- IRON-RULE:REPORT-ALL-WRITES v1 (2026-11-11 用户铁律，禁止删除) -->` —— 标记为不可删除的用户铁律（L1）。
- 任何工具调用必须"全程出声"：同一条回复须含"正在做什么、看到什么、下一步"的可读文本，禁止静默调用（L2–L4）。
- 写任何 AGENTS.md / GEMINI.md / harness 配置前，必须先文字报备绝对路径、要改的内容、原因（L5）。
- 写完必须立刻汇报实际写入结果与关键 diff 摘要，并读回校验（grep 标记）（L6）。
- 适用范围为 pi / Codex / Gemini / Cursor / Copilot / OpenCode / DeepSeek 等全部 harness，明确**不含** Claude 类（CLAUDE.md / `~/.claude/**`）（L7–L8）。
- 违反视为任务未完成，"宁可不改，也不静默改"（L9）。

### 1.1 文件定位与三处同步（L12–L16）
- 定位为"用户级全局规则（实例版 = 模板版 + 个人化条目）"（L14）。
- 三处同步落位：`~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`，修改时三处同步（L14–L15）。
- 模板版来源：仓库 `.claude/rules/search-first-rules.md`（公开内容）（L16）。

### 1.2 §1 检索先行（双通道，硬规则）（L18–L28）
- 实现任何功能前必须先检索"是否存在现成方案/工具/技能/库"，不造轮子（L20）。
- 双通道：① WebSearch / WebFetch；② GitHub API `api.github.com/search/repositories`（可用 `gh search repos` 或 curl）；国际搜索被屏蔽时用 GitHub API 替代（L21–L24）。
- 发起任一通道调用即算满足，无命中也放行（L25）。
- Claude Code 端由 search-gate hook 硬强制：未检索前实现类写操作被拦截；规划路径（`.trellis/`/`docs/`/`tasks/`）与只读操作不受门禁；紧急禁用开关 `TRELLIS_SEARCH_GATE=0`（L26–L28）。

### 1.3 §2 必须使用 diff 工具（L30–L32）
- 比较代码/文件变更一律用 diff 类工具，不得仅靠肉眼通读全文（L32）。

### 1.4 §3 交互问答（L34–L39）
- 需求不明确先问用户，不擅自假设（L36）。
- 重大方向性决策（架构取舍、重构 vs 重写、大范围删除/迁移、技术选型）必须先用 AskUserQuestion 或等价工具列候选方案与利弊、给推荐，经用户选定再动手（L37–L39）。

### 1.5 §4.5 计划先行铁律（Trellis 任务）（L41–L46）
- `task.py start` 前必须回填 `prd.md`，Requirements / Acceptance Criteria 不得为 TBD；复杂任务另需 `design.md` + `implement.md`（L43）。
- 严禁实施跑在计划前：代码提交时若 PRD 仍为空占位，先回填 PRD 再继续（L44）。
- `implement.md` 复选框随执行实时勾选，不允许任务结束后凭记忆批量补勾（L45）。
- 教训来源：ST-zip-converter 任务代码完成三片后 PRD 仍 TBD（2026-09-21 回填）（L46）。

### 1.6 §4.6 可选后端适配器模式（L48–L52）
- 纯前端项目引入服务端能力，一律"适配器 + 特性检测 + 静默降级"：可用时增强，不可用时纯前端路径（IndexedDB/OPFS/内存）保持全功能（L50）。
- 后端调用必须 fire-and-forget 或显式降级，严禁主路径阻塞/失败于后端不可用（L51）。
- 适配器经依赖注入接缝（如 `{save,load,remove}`）与核心状态机对接，核心层不感知后端存在（L52）。

### 1.7 §5 个性化条目（私有）（L54–L64）
- 文档/注释/回复全中文（代码标识符、命令输出、专有名词除外）（L56）。
- 环境：Windows 11 + PowerShell 7（pwsh）为主 shell，Git Bash 仅作 POSIX 工具（L57）。
- 工具链：Claude API 走本地代理 `127.0.0.1:15721`（deepseek-v4-flash 路由）；GitHub API 可用，国际搜索被屏蔽时优先用它（L58–L59）。
- 工作区：`D:\Repo\Claude-repo\env-sync-instance` 为 env-sync 实例仓；`D:\Repo\Claude-repo\Task-win` 为模板仓；`Task-win\dotfiles-private-archive\` 为迁移源存档（对照期 1 个月、只读、期满删）（L60）。
- 环境同步纪律：环境数据（intents/ 等 JSON 真源）改动一律走 `sync.ps1`（scan/accept/promote），不直接手改状态文件（L61–L62）。
- 原第 6 条 socks5 代理已过时移除（2026-08-14），代理按本地代理 + 双通道检索处理（L63–L64）。

### 1.8 §6 CyberDomain PARDON 治理铁律（L68–L78）
高风险/不可逆操作前必须显式向用户确认并获授权（L70），四类门禁：
| 触发场景 | 门禁要求 | 行号 |
| :--- | :--- | :--- |
| 删除/覆盖任何已有文件 | 列明路径与理由，等用户批准 | L74 |
| 安装任何包（npm/pip/cargo/go get） | 说明包名、版本、用途，授权后执行 | L75 |
| 大规模重构或分支清理 | 先给完整设计、影响范围、回滚预案 | L76 |
| 不确定怎么做 | 先问不猜，结构化提问，严禁盲目臆断 | L77 |

### 1.9 §7 全局前端开发偏好（L81–L86）
- 零外部依赖（nocdn）：禁 CDN 样式/脚本，资源本地离线自包含（L83）。
- 单文件原型（htmlone）：HTML 原型默认单文件结构（L84）。
- 双击即运行（htmlc2r）：兼容 `file://`，避免相对网络请求被同源拦截（L85）。
- 自动化 UI 诊断（fe-ui-inspect）：复杂组件优先脚本提取 DOM 计算样式与盒模型，最小化截图依赖（L86）。

### 1.10 §8 真源仓与工具仓纪律（L90–L97）
- 承载共享知识/工具的仓库（规则真源、脚手架、同步器、脚本集）必须建远程仓并每次推送；前作"统一规则"系统因从未推送远程而整体消失（L92–L93）。
- 默认私有仓 `gh repo create <name> --private`；确需公开先脱敏（L94–L95）。
- 建仓后立即推首个提交，此后每次提交推同一 `origin`，不推 `upstream`（上游只读）（L96）。
- 缺 remote 的仓视为"未完成"（L97）。

### 1.11 §9 Trellis 任务卫生（2026-10-23 全机扫描提炼）（L102–L114）
- 证据：59 个项目、181 个活跃任务、1135 个归档任务；报告在 `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\tasks\10-23-trellis-insight-memory\research\insight-report.md`（L104–L105）。
- 规范注入先行：`task.py start` 前 `implement.jsonl` 与 `check.jsonl` 至少各一条真实 `{"file","reason"}`；全机 67 个 planning 任务因只有 seed 行缺上下文（L107–L108）。
- 完成即归档：`completed` 当天执行 `task.py archive`；全机曾积压 22 个（L109）。
- 镜像目录不是独立项目：`Instance/**`、`Docker/**` 下同名扩展视为部署镜像，只在源仓 `My-repo/` 维护，扫描先 `canonicalize` 再按真实路径去重（其中 7 个是 Junction）（L110–L111）。
- PRD 不留占位：Requirements / Acceptance Criteria 不允许整行 `TBD`（L112）。
- 初始化先填规范：`trellis init` 后先完成 bootstrap-guidelines 或至少填 3 条真实规范；全机 1251 个规范文件中 33 个空模板（L113–L114）。

### 1.12 NONBLOCK-EXEC-RULES v1（L116–L132）
- 禁止阻塞式前台运行长任务（构建、安装、测试、下载、全盘扫描、镜像拉取、编译、打包）（L119）。
- 一切命令并行：独立操作须同一消息一次性并行发出（L120）。
- 单条命令硬上限 10 秒：超时判定失败，缩窄范围（限定目录、`-Depth`、`--filter`、分片）重跑，禁原样重试（L121）。
- 长任务后台化：Windows 用 `Start-Process -NoNewWindow -RedirectStandardOutput/-RedirectStandardError` 或 `Start-Job`；*nix 用 `nohup ... &` / `setsid` / `--detach`；拿 PID 立即返回（L122–L125）。
- 禁止等待型命令：`Start-Sleep`/`sleep`/`timeout`/`ping -t`/`tail -f`/`watch`/轮询循环（L126）。
- 禁止无界递归全盘扫描：限定目录 + `-Depth` + `-ErrorAction SilentlyContinue`，或用索引/glob 工具（L127）。
- 禁止探索性 `--help` / 重复探测，文档只读一次（L128）。
- 超时即失败，不是重试信号（L129）。
- 耗时不可预估的操作先声明并取得同意，否则默认后台化（L130）。

### 1.13 §10 禁止 AI 自测 / 自拟提示词互喂（L135–L143）
- 禁止测试任何 skill（自测/他测/单跑/批量一律禁止）（L138）。
- 禁止 AI 生成提示词再喂给 AI 以"测试效果"（L139）。
- 禁止开子代理做此类对照实验，一票否决（L140）。
- 只做用户点名的线，不扩展、不顺带、不追加验证项（L141）。
- 违反即停：意识到在进行测试立即终止、不产出结论、不写文件并如实回报（L142）。

### 1.14 §13 前端设计与展示产出铁律（2026-11-15 用户明令）（L146–L174）
触发范围：网页/Web UI/组件/仪表盘/落地页/PPT/海报/论文排版等一切"给人看的产出"，优先级高于模型默认审美，违反即重做（L148–L151）。已装技能链：impeccable(4.9.1)、design-taste-frontend(taste v2.5)、frontend-design、ui-ux-pro-max 系、web-interface-guidelines、chrome-devtools/a11y-debugging、shadcn-tailwind-ui、fe-offline-design、fe-ui-inspect（L149–L151）。

13.1 设计流程强制（L153–L163）：
- 禁止裸写 UI：先调用 `impeccable`（首选）、`design-taste-frontend`、`frontend-design`；审查用 `web-interface-guidelines` + `npx impeccable detect`（L155–L157）。
- 无参考先找参考：WebSearch 同类顶级真实产品，用 chrome-devtools MCP 截图提取真实设计系统（配色/字体/间距/布局骨架），禁止从默认审美开工（L158–L160）。
- 禁用 AI slop 默认套路：Inter/Roboto/system-ui 唯一字体、紫蓝渐变 hero、等距三栏 feature 卡、emoji 当图标、无边框浅灰圆角卡片阵列、居中白底一招鲜（L161–L162）。
- 交付前真实浏览器截图自检（后台进程 + CDP 截图，遵守第 12 节）（L163）。

13.2 UI 文本铁律（L165–L174）：
- 严禁 UI 中出现开发向/元向文本（实现说明、设计思路、技术选型陈述、版本备注、TODO、README 式段落）（L167–L168）。
- 严禁"该内容为 AI 生成，仅供参考"等免责声明小字（除非用户明确要求）（L169）。
- 严禁把需求原文、对话语气、超长功能描述塞进正文/页脚/折叠小字；文案须短、准、面向用户动作与利益（L170–L171）。
- 开发要求与设计理由只存在于代码注释、commit message、PR 描述、独立 docs（L172）。
- 展示类产出（PPT/论文/海报）面向读者写作，禁作者备注、括号小字解释、元叙述（L173）。
- 拿不准文案性质时改写为产品文案或删掉，仍拿不准就问用户（L174）。

---

## 2. config.toml 全文解析（57 行）

实文路径：`C:/Users/caocaobi/.codex/config.toml`。**密钥说明**：全文未发现任何明文 API key/token；唯一 token 字段值为占位符 `PROXY_MANAGED`（L10）与环境变量引用 `bearer_token_env_var = "TINYFISH_API_KEY"`（L42），均非真实凭据，故无需脱敏；以下按原文如实列出。

### 2.1 顶层模型与端点（L1–L4）
- `model = "gpt-5.6-sol"`（L1）；`model_reasoning_effort = "high"`（L2）。
- `model_catalog_json = 'C:\Users\caocaobi\.codex\cc-switch-model-catalog.json'`（L3）—— 模型目录来自 cc-switch 同一体系（与 skills 源同源）。
- `openai_base_url = "http://127.0.0.1:15721/v1"`（L4）—— 本地代理，与 AGENTS.md L58 记载一致。

### 2.2 [model_providers.custom]（L6–L10）
- `name = "custom"`（L7），`base_url = "http://127.0.0.1:15721/v1"`（L8），`wire_api = "responses"`（L9），`experimental_bearer_token = "PROXY_MANAGED"`（L10，占位符非真实 key）。

### 2.3 [features] / [windows]（L11–L15）
- `default_mode_request_user_input = true`（L12）；`[windows] sandbox = "unelevated"`（L14–L15）。

### 2.4 [mcp_servers] 四台服务器（L17–L56）
- `otakuroom-main`：`url = "http://localhost:4850/mcp"`（L19–L20，与 default.rules L1 的 otakuroom_audit 服务对应）。
- `node_repl`（L22–L38）：`command` 指向 `C:\Users\caocaobi\AppData\Local\OpenAI\Codex\bin\34ab3e1324cc55b5\node_repl.exe`（L23），`startup_timeout_sec = 120.0`（L24）；env 段含：
  - `BROWSER_USE_AVAILABLE_BACKENDS = "chrome,iab"`（L27）；
  - `BROWSER_USE_CODEX_APP_BUILD_FLAVOR = "prod"`、`BROWSER_USE_CODEX_APP_VERSION = "26.602.40724"`（L28–L29）；
  - `CODEX_CLI_PATH` 指向 `...\fb2111b91430cb17\codex.exe`，`CODEX_HOME = 'C:\Users\caocaobi\.codex'`（L30–L31）；
  - `NODE_REPL_INSTRUCTIONS_USE_CASE_BROWSER/CHROME` 两条提示，明确"优先 Chrome 而非 Computer Use"（L32–L33）；
  - `NODE_REPL_NATIVE_PIPE_CONNECT_TIMEOUT_MS = "1000"`、`NODE_REPL_NODE_MODULE_DIRS = ""`（L34–L35）；
  - `NODE_REPL_NODE_PATH` 指向 `...\5b9024f90663758b\node.exe`（L36）；
  - `NODE_REPL_TRUSTED_BROWSER_CLIENT_SHA256S` 为两个 SHA-256 指纹（L37，公钥指纹非密钥）；
  - `NODE_REPL_TRUSTED_CODE_PATHS = 'C:\Users\caocaobi\.codex'`（L38）。
- `tinyfish`（L40–L42）：`url = "https://agent.tinyfish.ai/mcp?source=tinyfish_cli&client=codex&connect_attempt_id=18d5fdbb-6220-4e24-a014-6d4de22c084d"`（L41，connect_attempt_id 为会话 UUID 非密钥），`bearer_token_env_var = "TINYFISH_API_KEY"`（L42，仅变量名无明文）。
- `everything`（L53–L56）：`url = "http://127.0.0.1:8285/"`（L54），`startup_timeout_sec = 30`（L55），`tool_timeout_sec = 60`（L56）。

### 2.5 [agents] / [marketplaces]（L44–L51）
- `default_subagent_model = "cline-pass/deepseek-v4.1-flash-1017"`、`default_subagent_reasoning_effort = "low"`（L45–L46）—— 子代理默认走 flash 低推理档，与主模型 gpt-5.6-sol/high 分工。
- `[marketplaces.openai-bundled]`（L48–L51）：`last_updated = "2026-11-12T07:21:30Z"`，`source_type = "local"`，`source = '\\?\C:\Users\caocaobi\.codex\.tmp\bundled-marketplaces\openai-bundled'`。

---

## 3. agents/ 两个角色全文

### 3.1 default.toml（29 行）
实文路径：`C:/Users/caocaobi/.codex/agents/default.toml`。
- `name = "default"`（L1）；描述 "One-shot read-only scout with high reasoning effort."（L3）；`model_reasoning_effort = "high"`（L5）。
- `developer_instructions`（L7–L25）要点：
  - 定位：一次性只读探子，只做探索/检索/核验，不改任何东西、不做方案取舍或最终判断（L8）。
  - 禁止创建/修改/删除文件、禁止执行改变仓库或系统状态的命令（L9）。
  - 禁止派生/调用新子代理；需拆分则把建议写进最终返回（L10）。
  - 产出是给主代理的行动数据而非给人看的：密而不水、不寒暄、不复述过程、不下客套结论（L13）。
  - 第一行只写一个词状态 `complete / partial / blocked`（L14）。
  - 给证据不给包装：关键处附 `file:line`、符号名、逐字原文，出处必须准且足以核验（L15）。
  - 事实与推断分开，存疑明确标注，不把猜测写成事实（L16）。
  - 报"没查到/不存在"须写明查过的范围与搜索式（L17）。
  - 压缩体量但承重信息（确切名字、签名、取值、路径）一字不改（L18）。
  - 任务自包含、一轮完成、不反问（L21）。
  - 只发一次 FINAL_ANSWER，非必要不 MESSAGE，执行期间不调用 send_message（L22）；遇阻塞直接结束并标 blocked，不发中间消息（L23）；答不全如实交代覆盖与存疑（L24）。
- `[features] image_generation = false`（L27–L28）。

### 3.2 vps-ops.toml（52 行）
实文路径：`C:/Users/caocaobi/.codex/agents/vps-ops.toml`。
- `name = "vps-ops"`（L1）；描述：VPS（vps00 / 20.214.156.116）运维专用，仅在涉及该服务器时使用（L2）。
- 连接信息（L6–L11）：SSH 别名 `vps00`（配置于 `~/.ssh/config`）、主机 `20.214.156.116`、用户 `azureuser`、密钥 `C:\Users\caocaobi\vps00.pem`（路径非密钥内容）、Ubuntu 22.04 Azure VM、内存仅 841M、磁盘 29G；远端 bash、本机 PowerShell。
- 服务清单（2026-08-15 精简后，L13–L24）：
  - 核心勿动：`xray.service`（入站 `127.0.0.1:8082`）、`caddy`/`nginx`（80/443）、`tmux` 3.2a（L15–L18）。
  - Docker compose（`~/docker-compose.yml`，保留）：`openlist`(5244)、`filebrowser`(8080)、`webdav`(8081，绑定 `~/webdav/data`)；`vaultwarden` 独立容器不在 compose 中（密码库，数据重要勿动）（L20–L22）。
  - 已删除（2026-08-15）：luker+postgres、uptime-kuma、glances、watchtower 及镜像与数据目录；勿重新部署除非用户明确要求（L24）。
- 常用运维命令（L26–L43）：状态总览（systemctl + docker compose ps + df -h）、xray 日志（journalctl -n 100）、磁盘占用排行（du | sort | head -15）、端口（ss -tlnp）、compose 更新流程（docker compose up -d --remove-orphans）。
- 安全规则（L45–L51）：① 删除数据前先列清单向用户确认，`sudo rm` 一律先 `ls`（L47）；② `.env` 含 WEBDAV/FILEBROWSER 密码，不回显明文、不写入任何文档（L48）；③ `~/install.sh` 与 `~/install_xray.exp` 为 xray 安装脚本保留勿删（L49）；④ 内存仅 841M，部署重量级容器前先确认内存（L50）；⑤ 所有交互回复中文（L51）。

---

## 4. rules/default.rules 逐条（9 行 = 9 条）

实文路径：`C:/Users/caocaobi/.codex/rules/default.rules`。全部为 `prefix_rule` 白名单（decision=allow），逐条列出：

| 行号 | pattern（原样） | decision |
| :--- | :--- | :--- |
| L1 | `C:\Program Files\PowerShell\7\pwsh.exe -Command Start-Process ... python -m otakuroom_audit.cli --config config.example.toml --mcp-url http://localhost:4850/mcp serve`（在 `D:\Project-repo\otakuroom` 后台隐藏启动并输出 PID） | allow |
| L2 | `Stop-Process -Id 46360 -Force -ErrorAction SilentlyContinue` | allow |
| L3 | `npm install` | allow |
| L4 | `npm run build:webui` | allow |
| L5 | `C:\Program Files\PowerShell\7\pwsh.exe -Command "$env:PYTHONPATH='src'; python -m pytest"` | allow |
| L6 | `python -m pip install` | allow |
| L7 | `cargo test` | allow |
| L8 | `npm run build:desktop` | allow |
| L9 | `docker` | allow |

结构解读：L1 的 allow 规则把"后台起 otakuroom audit MCP 服务"与 config.toml 的 `otakuroom-main`（L19–L20）配对；L2 是针对固定 PID 46360 的一次性进程终止白名单；其余 7 条覆盖 npm/pip/cargo/docker 安装与构建测试场景。全文件仅 allow，无 deny/ask 规则。

---

## 5. rules/languages/ 四份语言规则全文

### 5.1 golang.md（9 行）— `C:/Users/caocaobi/.codex/rules/languages/golang.md`
- L4 显式错误处理：`if err != nil` 或 `fmt.Errorf("...: %w", err)` 包装，严禁静默忽略。
- L5 Context 全链路透传：网络 I/O、数据库操作以 `ctx context.Context` 为第一参数。
- L6 并发与资源安全：禁裸启无监管 Goroutine，配 `sync.WaitGroup` 或 `golang.org/x/sync/errgroup`；互斥用 `sync.Mutex`。
- L7 接口最小化：消费者侧定义接口，单一接口方法数 1~3 个。
- L8 资源生命周期：网络连接/文件句柄/响应体获取后立即 `defer resource.Close()`。

### 5.2 python.md（9 行）— `C:/Users/caocaobi/.codex/rules/languages/python.md`
- L4 全面类型标注：公开函数、类方法用 `typing`（PEP 484）标注参数与返回值。
- L5 现代化风格（PEP 8）：变量小写下划线、类名大驼峰、常量全大写，异步用 `async`/`await`。
- L6 结构化数据验证：请求模型与配置模型用 Pydantic v2 或标准 Dataclass。
- L7 日志与调试：生产模块禁裸 `print()`，统一 `logging` 或 `loguru` 结构化日志。
- L8 资源与上下文：文件/数据库连接/HTTP 会话用 `with` 上下文管理。

### 5.3 rust.md（9 行）— `C:/Users/caocaobi/.codex/rules/languages/rust.md`
- L4 安全第一与零开销抽象：非必要不用 `unsafe`，用所有权/借用/生命周期保证编译期内存安全。
- L5 结构化错误处理：`Result<T, E>` + `?`；应用层 `anyhow`，库层 `thiserror` 定义枚举。
- L6 避免不必要 Clone：优先借用 `&T`/`&str`，仅转移所有权或独立副本时 `.clone()`。
- L7 类型设计与状态机：Enum + `match` 建模业务状态，消除非法状态。
- L8 异步运行时规范：`tokio` 生态，计算密集调度到 `tokio::task::spawn_blocking`。

### 5.4 typescript.md（9 行）— `C:/Users/caocaobi/.codex/rules/languages/typescript.md`
- L4 类型安全绝对优先：禁无理由 `any`，用 `interface`/`type` 定义契约，善用泛型推导。
- L5 严格编译模式：`strict: true` 与 `noImplicitAny: true`。
- L6 异步与错误流：全面 `async/await` 代替深层 Promise 链；用自定义 Error 子类抛业务异常。
- L7 验证与边界：外部输入（API 入参、配置文件）用 Zod 运行时 Schema 校验。
- L8 架构隔离：单一职责 + 依赖注入，业务逻辑集中 Service 层，控制器仅做协议解析与状态映射。

四份规则结构完全一致（标题 + "核心原则" + 5 条），结尾均含空行（L9）。

---

## 6. hooks.json 全文（31 行）

实文路径：`C:/Users/caocaobi/.codex/hooks.json`。仅两类事件，均调用同一个 `impeccable` 脚本：
- `PostToolUse`（L3–L16）：`matcher = "Edit|Write|apply_patch"`（L5）；命中后执行：
  - 类 Unix 命令（L9）：`[ ! -f 'C:\Users\caocaobi\.agents\skills\impeccable\scripts\impeccable' ] || '...\impeccable' hook`
  - Windows 命令（L10）：`cmd /c if exist "C:\Users\caocaobi\.agents\skills\impeccable\scripts\impeccable.cmd" "...\impeccable.cmd" hook`
  - `timeout = 5`（L11），`statusMessage = "Checking UI changes"`（L12）。
- `Stop`（L17–L29）：无 matcher（任意停止触发），同样两条命令（L22–L23），`timeout = 30`（L24），`statusMessage = "Design deep pass"`（L25）。
- 关键观察：hooks 引用的脚本位于 `C:\Users\caocaobi\.agents\skills\impeccable\scripts\`（与 `.codex/skills/` 的 cc-switch 软链体系不同）；两处均用了"文件不存在则跳过"的守卫式写法，属于可选增强而非硬门禁。

---

## 7. skills/ 清单与结构（20 软链 → cc-switch 源）

路径：`C:/Users/caocaobi/.codex/skills/`。

### 7.1 20 个软链（全部实测有效，断链数 0）
`ls -la` 与逐链 `[ -L ] && [ ! -e ]` 核验结果，格式为 `名称 -> 目标`：

| # | 软链名 | 目标（`readlink` 原文前缀 `/c/Users/caocaobi/.cc-switch/skills/`） | 建链时间 |
| :-- | :--- | :--- | :--- |
| 1 | brainstorming | .../brainstorming | 11-03 18:30 |
| 2 | diagnose | .../diagnose | 11-03 18:30 |
| 3 | docx | .../docx | 11-03 18:30 |
| 4 | executing-plans | .../executing-plans | 11-03 18:30 |
| 5 | fe-offline-design | .../fe-offline-design | 11-03 17:50 |
| 6 | fe-ui-inspect | .../fe-ui-inspect | 11-03 17:50 |
| 7 | find-skills | .../find-skills | 11-03 18:30 |
| 8 | frontend-design | .../frontend-design | 11-03 18:30 |
| 9 | handoff | .../handoff | 11-03 18:30 |
| 10 | impeccable | .../impeccable | 11-03 18:30 |
| 11 | pdf | .../pdf | 11-03 18:30 |
| 12 | powershell-windows | .../powershell-windows | 11-03 18:30 |
| 13 | pptx | .../pptx | 11-03 18:30 |
| 14 | skill-compass | .../skill-compass | 11-03 18:30 |
| 15 | skill-creator | .../skill-creator | 11-03 18:30 |
| 16 | systematic-debugging | .../systematic-debugging | 11-03 18:30 |
| 17 | verification-before-completion | .../verification-before-completion | 11-03 18:30 |
| 18 | write-a-skill | .../write-a-skill | 11-03 18:30 |
| 19 | writing-plans | .../writing-plans | 11-03 18:30 |
| 20 | xlsx | .../xlsx | 11-03 18:30 |

出处：`ls -la "C:/Users/caocaobi/.codex/skills/"`；断链核验输出 `broken symlinks in codex skills: 0`。

### 7.2 .system/ 内置目录（7 项，非软链）
`ls -la "C:/Users/caocaobi/.codex/skills/.system/"` 实测：
- `.codex-system-skills.marker`（17 B，L 无——文件为标记文件）；
- 子目录 6 个：`create-statusline`、`imagegen`、`openai-docs`、`review-agent`、`skill-creator`、`skill-installer`（均为 11-20 21:04 建）。
- 注：`.system/skill-creator` 与软链中的 `skill-creator` 并存，前者为系统内置副本，后者指向 cc-switch 源。

### 7.3 源目录计数差异（实测与任务描述不一致）
- 任务描述称"cc-switch 152 源"。
- 实测命令 `ls -1 "/c/Users/caocaobi/.cc-switch/skills/" | wc -l` → **151**；
- 计入隐藏项的 `ls -1a ... | grep -v -E '^\.$|^\.\.$' | wc -l` → 仍为 **151**。
- 结论：以实测为准，源目录当前为 151 项；20 个软链是其中的一个精选子集，非全量映射。差异如实记录，未猜测原因。

### 7.4 结构解读
- Codex 侧 skills 采用"软链集中管理"：实体统一在 `~/.cc-switch/skills/`，`.codex/skills/` 只放薄引用，便于 cc-switch 一处更新多处生效（与 config.toml L3 的 `cc-switch-model-catalog.json`、AGENTS.md 提及的同一工具链体系呼应）。
- 软链分两批建立：11-03 17:50（前端离线/UI 检查 2 个）与 11-03 18:30（其余 18 个），指向 AGENTS.md §13（L149–L151）所列设计技能链中的 `impeccable`、`frontend-design`、`fe-offline-design`、`fe-ui-inspect` 等。
- hooks.json（L9–L10、L22–L23）另引用 `.agents/skills/impeccable` 脚本路径，说明 impeccable 在 `.agents/`、`.codex/`（软链至 cc-switch）两处均有落位。

---

## 8. 跨文件一致性观察（均基于上文实文出处）

1. **本地代理贯穿三处**：AGENTS.md L58 记载 15721 代理 → config.toml L4/L8 `openai_base_url`/`base_url` → config.toml L10 `experimental_bearer_token = "PROXY_MANAGED"` 占位符，形成"本地代理托管鉴权"闭环。
2. **MCP 服务与 allow 规则配对**：config.toml L19–L20 的 `otakuroom-main`（localhost:4850）对应 default.rules L1 的后台启动白名单；config.toml L22–L38 的 node_repl 则通过环境变量开放浏览器控制。
3. **模型分层**：主模型 gpt-5.6-sol/high（config.toml L1–L2），子代理默认 cline-pass/deepseek-v4.1-flash-1017/low（L45–L46），与 default.toml L5 的 high 形成"探子可覆盖为 high"的分工。
4. **规则三处同步要求**：AGENTS.md L14–L15 要求 `~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md` 同步，而 hooks.json L9–L10 已指向 `.agents/skills/`，印证 `.agents/` 生态与 `.codex/` 并行存在。
5. **安全门禁一致**：AGENTS.md §6（L68–L78）的删除/安装/重构/歧义四类门禁，与 vps-ops.toml L47–L48 的"删除先列清单、.env 不回显"具体化一致；命令 10 秒硬上限（AGENTS.md L121）在本次扫描中逐条遵守。

---

## 9. 未覆盖 / 未验证项（gaps）

1. **源目录计数差异**：任务称 152，实测 151（含隐藏项亦 151），未猜测原因，按实测记录（出处：本报告 §7.3 两条命令输出）。
2. **软链目标 SKILL.md 正文**：本次范围为"skills/ 清单与结构"，仅核对 20 个软链名、目标与有效性，未逐份读取其指向的 SKILL.md 全文（若需全读这 20 份 SKILL.md，属另一次任务范围）。
3. **`.system/` 内置技能正文**：`create-statusline`、`imagegen`、`openai-docs`、`review-agent`、`skill-creator`、`skill-installer` 与 `.codex-system-skills.marker` 仅列目录名，未读其内部 SKILL.md。
4. **config.toml 以外的凭据类文件**：`C:/Users/caocaobi/.codex/auth.json`（52 B）等状态/凭据文件未在任务范围内，未打开（避免触碰凭据）。
5. **AGENTS.md 备份文件**：`AGENTS.md.bak-*`（4 份）未读，本次仅盘点现行 `AGENTS.md`。
6. **MCP 实际可达性**：未连接 otakuroom-main / node_repl / tinyfish / everything 做任何握手测试（只读盘点，不做运行时验证）。
7. **hooks 脚本存在性**：仅读取 hooks.json 中的路径字符串，未实测 `C:\Users\caocaobi\.agents\skills\impeccable\scripts\impeccable[.cmd]` 是否真实存在（hooks 自带"不存在则跳过"守卫）。
8. **规则生效范围**：`rules/languages/*.md` 的 4 份规则是否为 Codex 原生命令、由哪个宿主加载，未做运行时确认（仅读文本）。

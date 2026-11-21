# jiozhaoyue/agents 全量重扫报告（v2 · 08）

> 盘点对象：`C:/Users/caocaobi/.agents/`（git 仓 `jiozhaoyue/agents`）
> 盘点性质：**只读探查**，未修改、删除任何被盘点文件；唯一写入为本报告。
> 盘点日期：2026-11-21
> 采集方式：全文使用 Read 工具逐行读取；计数与差异使用精确路径命令实测；所有命令前台耗时均远低于 10 秒。

---

## 0. 探测清单与命中情况（零猜测原则留痕）

### 0.1 顶层实测命令与结果

命令：`ls -la /c/Users/caocaobi/.agents/`

命中条目（全部为实测存在，非推测）：

| 条目 | 类型 | 大小(字节) | 修改时间 | 绝对路径 |
| :--- | :--- | :--- | :--- | :--- |
| `.git` | 目录 | — | Sep 26 00:36 | `C:/Users/caocaobi/.agents/.git/` |
| `.gitignore` | 文件 | 1078 | Aug 13 20:29 | `C:/Users/caocaobi/.agents/.gitignore` |
| `.skill-lock.json` | 文件 | 45072 | Nov 15 20:31 | `C:/Users/caocaobi/.agents/.skill-lock.json` |
| `AGENTS.md` | 文件 | 13772 | Nov 15 20:34 | `C:/Users/caocaobi/.agents/AGENTS.md` |
| `AGENTS.md.bak-20260924-batch4b` | 文件 | 5881 | Sep 24（batch4b） | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20260924-batch4b` |
| `AGENTS.md.bak-20261115-fe` | 文件 | 10959 | Nov 15 20:34 | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20261115-fe` |
| `AGENTS.md.bak_pardon_20260904` | 文件 | 3457 | Sep 2 00:30 | `C:/Users/caocaobi/.agents/AGENTS.md.bak_pardon_20260904` |
| `fe-design-rules.mjs` | 可执行文件 | 2825 | Nov 15 20:35 | `C:/Users/caocaobi/.agents/fe-design-rules.mjs` |
| `mcp_config.json` | 文件 | 131 | Nov 17 12:57 | `C:/Users/caocaobi/.agents/mcp_config.json` |
| `skills/` | 目录 | — | Nov 17 21:57 | `C:/Users/caocaobi/.agents/skills/` |
| `skills_disabled/` | 目录 | — | Sep 23 17:12 | `C:/Users/caocaobi/.agents/skills_disabled/` |

**结论**：任务点名的全部目标文件/目录均实测命中，无遗漏、无探测不中项，故「探测不中清单」为空。

### 0.2 行数实测（决定分段策略）

命令：`wc -l .../ .skill-lock.json / AGENTS.md / disabled_manifest.json / restore_global_skills.py`

| 文件 | 实测行数 | 分段策略 |
| :--- | :--- | :--- |
| `AGENTS.md` | **174** | 一次 Read 全文读完（任务描述 174 行，实测一致） |
| `.skill-lock.json` | **1084** | 一次 Read 全文读完（未超 2000 行上限） |
| `skills_disabled/disabled_manifest.json` | 56 | 一次 Read 全文读完 |
| `skills_disabled/restore_global_skills.py` | 16 | 一次 Read 全文读完 |

说明：Read 工具行号末行显示为 175，系末行换行符计数差异；以 `wc -l` 实测的 174 行为准，与任务描述一致。

---

## 1. AGENTS.md 全文逐节提炼（绝对路径：`C:/Users/caocaobi/.agents/AGENTS.md`，174 行）

> 文件开头声明为「用户级全局规则（实例版 = 模板版 + 个人化条目）」，并明确三处同步落位。
> 出处：全文 Read，`C:/Users/caocaobi/.agents/AGENTS.md:1`–`:175`。

### 1.0 文件定位与同步声明（行 12–17）
- 定位：用户级全局规则实例版 = 模板版 + 个人化条目（行 14）。
- 三处同步：`~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`，修改须三处同步（行 15）。
- 模板来源：仓库 `.claude/rules/search-first-rules.md`（公开内容）（行 16）。
- 出处：`AGENTS.md:12`–`:17`。

### 1.1 铁律 0：任何配置写入与工具调用必须全程出声（行 1–10）
标记：`IRON-RULE:REPORT-ALL-WRITES v1 (2026-11-11 用户铁律，禁止删除)`（行 1）。
1. 禁止静默工具调用：同一条回复必须含「正在做什么、看到什么、下一步」可读文本（行 4）。
2. 写 `AGENTS.md`/`GEMINI.md`/harness 配置前须先文字报备绝对路径、改动内容、原因（行 5）。
3. 写完须立刻文字汇报实际写入结果与关键 diff，并读回校验（行 6）。
4. 适用范围：pi / Codex / Gemini / Cursor / Copilot / OpenCode / DeepSeek 全部 harness 指令文件；**不含 Claude 类**（`CLAUDE.md`/`~/.claude/**`）（行 7–8）。
5. 违反视为任务未完成（行 9）。
- 出处：`AGENTS.md:1`–`:10`。

### 1.2 第 1 节：检索先行（双通道，硬规则）（行 18–28）
- 动手实现任何功能前必须先检索现成方案/工具/技能/库，不造轮子（行 20）。
- 双通道：① WebSearch/WebFetch（行 22）；② GitHub API 检索 `api.github.com/search/repositories`，国际搜索被屏蔽时用其替代（行 23–24）。
- 发起调用即算满足（无命中也放行）（行 25）。
- 强制校验：Claude Code 端由 search-gate hook 硬强制；实现类写操作未检索被拦截；规划路径（`.trellis/`、`docs/`、`tasks/`）与只读操作不受门禁；紧急禁用开关 `TRELLIS_SEARCH_GATE=0`（行 26–28）。
- 出处：`AGENTS.md:18`–`:28`。

### 1.3 第 2 节：必须使用 diff 工具（行 30–32）
- 比较代码/文件变更一律用 diff 类工具，不得仅肉眼通读全文（行 32）。
- 出处：`AGENTS.md:30`–`:32`。

### 1.4 第 3 节：交互问答（行 34–39）
- 需求不明确先问用户，不擅自假设（行 36）。
- 重大方向性决策（架构取舍、重构 vs 重写、大范围删除/迁移、技术选型）必须先用 AskUserQuestion 或等价工具列候选方案与利弊、给推荐，经用户选定后动手（行 37–39）。
- 出处：`AGENTS.md:34`–`:39`。

### 1.5 第 4.5 节：计划先行铁律（Trellis 任务）（行 41–46）
- `task.py start` 前必须回填 `prd.md`（Requirements / Acceptance Criteria 不得为 TBD）；复杂任务另需 `design.md` + `implement.md`（行 43）。
- 严禁实施跑在计划前；PRD 空占位时先回填再继续（行 44）。
- `implement.md` 复选框随执行实时勾选，不允许事后凭记忆批量补（行 45）。
- 教训来源：ST-zip-converter 09-12 任务代码完成三片后 PRD 仍为 TBD（2026-09-21 回填）（行 46）。
- 出处：`AGENTS.md:41`–`:46`。

### 1.6 第 4.6 节：可选后端适配器模式（前后端边界）（行 48–52）
- 纯前端引入服务端能力一律走「适配器 + 特性检测 + 静默降级」：可用时增强，不可用时纯前端路径（IndexedDB/OPFS/内存）保持全功能（行 50）。
- 后端调用必须 fire-and-forget 或显式降级，严禁纯前端主路径阻塞/失败于后端不可用（行 51）。
- 适配器通过依赖注入接缝（如 `{save,load,remove}`）与核心状态机对接，核心层不感知后端（行 52）。
- 出处：`AGENTS.md:48`–`:52`。

### 1.7 第 5 节：个性化条目（实例版，私有）（行 54–64）
1. 文档/注释/回复全中文（代码标识符、命令输出、专有名词除外）（行 56）。
2. 环境：Windows 11 + PowerShell 7（pwsh）为主 shell；Git Bash 仅作 POSIX 工具（行 57）。
3. 工具链：Claude API 走本地代理 `127.0.0.1:15721`（deepseek-v4-flash 路由）；GitHub API 可用，国际搜索被屏蔽时优先（行 58–59）。
4. 工作区：`D:\Repo\Claude-repo\env-sync-instance` 为 env-sync 实例仓；`D:\Repo\Claude-repo\Task-win` 为模板仓（公开）；`Task-win\dotfiles-private-archive\` 为迁移源存档（只读对照 1 个月，期满删）（行 60）。
5. 环境同步纪律：环境数据（intents/ 等 JSON 真源）改动走 `sync.ps1`（scan/accept/promote），不直接手改状态文件（行 61–62）。
6. 原第 6 条 socks5 代理信息已过时移除（2026-08-14 清理后失效），按第 5.3 条 + 第 1 条处理（行 63–64）。
- 出处：`AGENTS.md:54`–`:64`。

> **脱敏说明**：本节点名均为本地环回地址与本地磁盘路径，不含 API key/token，无需脱敏；未在任何被读文件中发现明文密钥字段。

### 1.8 第 6 节：CyberDomain PARDON 治理铁律（高风险操作安全门禁）（行 68–78）
表格四条（行 72–77）：
| 触发场景 | 操作性质 | 门禁要求 |
| :--- | :--- | :--- |
| 删除/覆盖任何已有文件 | 不可逆 | 清晰列出目标文件路径与理由，等待用户批准 |
| 安装任何包（npm/pip/cargo/go get） | 环境变更风险 | 明确包名、版本、用途，授权后执行 |
| 大规模重构或分支清理 | 架构风险 | 先给出完整设计、影响范围、回滚预案 |
| 不确定该怎么做时 | 意图歧义 | 先问不猜，结构化选项提问，严禁盲目臆断 |
- 出处：`AGENTS.md:68`–`:78`。

### 1.9 第 7 节：全局前端开发偏好（已集成 fe-offline-design & fe-ui-inspect）（行 81–87）
- 零外部依赖（nocdn）：禁外部 CDN 样式/脚本，全部本地离线自包含（行 83）。
- 单文件原型（htmlone）：HTML 原型/独立页面默认单文件结构（行 84）。
- 双击即运行（htmlc2r）：严格兼容 `file://` 协议（行 85）。
- 自动化 UI 诊断（fe-ui-inspect）：复杂组件优先脚本提取 DOM 计算样式与布局盒模型（行 86）。
- 出处：`AGENTS.md:81`–`:87`。

### 1.10 第 8 节：真源仓与工具仓纪律（私有远程 + 每次推送）（行 90–98）
- 承载共享知识/工具的仓（规则真源、脚手架、同步器、脚本集）必须建远程仓并每次推送（行 92–93）。
- 默认私有仓 `gh repo create <name> --private`；确需公开先脱敏（行 94–95）。
- 建仓后立即推首提交，此后每次提交推同一 `origin`；不推 `upstream`（只读）（行 96）。
- 缺 remote 的仓视为「未完成」（行 97）。
- 出处：`AGENTS.md:90`–`:98`。

### 1.11 第 9 节：Trellis 任务卫生（2026-10-23 全机扫描提炼）（行 102–114）
> 证据：59 个项目、181 活跃任务、1135 归档任务；报告在 `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\tasks\10-23-trellis-insight-memory\research\insight-report.md`（行 104–105）。
1. 规范注入先行：`task.py start` 前 `implement.jsonl` 与 `check.jsonl` 至少各一条真实 `{"file","reason"}` 条目；全机 67 个 planning 任务因此缺上下文（行 107–108）。
2. 完成即归档：`completed` 当天 `task.py archive`；全机曾积压 22 个（行 109）。
3. 镜像目录不是独立项目：`Instance/**`、`Docker/**` 下同名扩展视为部署镜像，只在源仓 `My-repo/` 维护；扫描先 `canonicalize` 再按真实路径去重（其中 7 个 Junction）（行 110–111）。
4. PRD 不留占位：Requirements/Acceptance Criteria 不允许整行 `TBD`（行 112）。
5. 初始化先填规范：`trellis init` 后先 bootstrap-guidelines 或至少 3 条真实规范，再建业务任务；全机 1251 个规范文件中曾有 33 个空模板（行 113–114）。
- 出处：`AGENTS.md:102`–`:114`。

### 1.12 NONBLOCK-EXEC-RULES：命令执行铁律（非阻塞/全并行/单命令 10 秒硬上限）（行 116–132）
标记 `NONBLOCK-EXEC-RULES v1`（行 116）。
1. 禁止阻塞式前台运行长任务：构建、安装、测试、下载、全盘扫描、镜像拉取、编译、打包不得前台等（行 119）。
2. 一切命令并行：互相独立的操作同一消息一次性并行发出（行 120）。
3. 单条命令硬上限 10 秒：超时判定失败，立即缩窄范围重跑，禁止原样重试（行 121）。
4. 长任务必须后台化：Windows `Start-Process`/`Start-Job`；\*nix `nohup`/`setsid`/`--detach`；拿 PID 立即返回只读日志尾部（行 122–125）。
5. 禁止等待型命令：`Start-Sleep`/`sleep`/`timeout`/`ping -t`/`tail -f`/`watch`/轮询循环（行 126）。
6. 禁止递归全盘扫描：限定目录 + `-Depth` + `-ErrorAction SilentlyContinue`，或索引/glob 工具（行 127）。
7. 禁止探索性 `--help`/重复探测（行 128）。
8. 超时即失败，不是重试信号（行 129）。
9. 耗时不可预估的操作先声明，否则默认后台化（行 130）。
- 出处：`AGENTS.md:116`–`:132`（结束标记 `<!-- /NONBLOCK-EXEC-RULES -->` 在行 132）。

### 1.13 第 10 节：禁止 AI 自测/自拟提示词互喂（2026-11-04 用户明令）（行 135–143）
标记 `AI-SELF-TEST-BAN`（行 135）。
1. 禁止测试任何 skill（自测/他测/单跑/批量一律禁止）（行 138）。
2. 禁止 AI 生成提示词再喂给 AI（行 139）。
3. 禁止开子代理做此类对照实验，一票否决（行 140）。
4. 只做用户点名的线，不扩展、不顺带、不自行追加验证项（行 141）。
5. 违反即停：意识到在做测试立即终止、不产出结论、不写文件并如实回报（行 142）。
- 出处：`AGENTS.md:135`–`:143`。

### 1.14 第 13 节：前端设计与展示产出铁律（2026-11-15 用户明令）（行 146–175）
> 触发即适用：网页/Web UI/组件/仪表盘/落地页/PPT/海报/论文排版等一切「给人看的产出」，优先级高于模型默认审美与习惯，违反即重做（行 148–151）。
> 已装设计技能链：impeccable（4.9.1）、design-taste-frontend（taste v2.5）、frontend-design、ui-ux-pro-max 系、web-interface-guidelines、chrome-devtools/a11y-debugging（CDT 官方）、shadcn-tailwind-ui、fe-offline-design、fe-ui-inspect（行 149–151）。

#### 13.1 设计流程强制（行 153–163）
1. 禁止裸写 UI：写界面前必须先调用设计技能——impeccable（首选）、design-taste-frontend、frontend-design；审查用 web-interface-guidelines + `npx impeccable detect`（行 155–157）。
2. 无参考先找参考：用户没给设计稿时第一步必须 WebSearch 同类顶级真实产品站点，用 chrome-devtools MCP 截图提取真实设计系统（配色/字体/间距/布局骨架），以证据代替想象（行 158–160）。
3. 禁用 AI slop 默认套路：Inter/Roboto/system-ui 唯一字体、紫蓝渐变 hero、等距三栏 feature 卡、emoji 当图标、无边框浅灰圆角卡片阵列、居中白底一招鲜——一律禁用（行 161–162）。
4. 交付前必须真实浏览器截图自检（后台进程 + CDP 截图，遵守第 12 节），修完布局/留白/对齐再交付（行 163）。

#### 13.2 UI 文本铁律（行 165–175）
1. 严禁在 UI 中出现任何开发向/元向文本（实现说明、设计思路、技术选型、“本页面使用了…”、版本备注、TODO、README 式段落）——零容忍（行 167–168）。
2. 严禁出现“该内容为 AI 生成，仅供参考”及同义免责小字，除非用户明确要求（行 169）。
3. 严禁把用户需求原文、对话语气（“你说得对，但是…”）、功能超长描述塞进正文/页脚/折叠小字；文案按产品文案标准（短、准、面向用户动作与利益）（行 170–171）。
4. 开发要求与设计理由只能存在于代码注释、commit message、PR 描述、独立 docs/设计文档（行 172）。
5. 展示类产出（PPT/论文/海报）同理：面向读者写作，禁止面向作者的备注、括号小字解释、元叙述（行 173）。
6. 拿不准某段文案是“产品文案”还是“开发说明”时：改写为产品文案或删掉；仍拿不准问用户（行 174）。

- 出处：`AGENTS.md:146`–`:175`。

### 1.15 章节编号观察
AGENTS.md 章节编号存在跳跃：**无第 11、12 节**，从「第 10 节」（行 136）直接跳到「第 13 节」（行 146）。但 13.1 第 4 条（行 163）引用了“遵守第 12 节”——指代的是 NONBLOCK-EXEC-RULES 命令执行铁律块（行 116–132，未编入正式节号）。此为文件内部交叉引用与编号不一致的客观现象，出处：`AGENTS.md:163` 对 `:116`–`:132`。

---

## 2. mcp_config.json 全文（绝对路径：`C:/Users/caocaobi/.agents/mcp_config.json`，8 行）

全文 Read 结果（原文 8 行）：
```
{
  "mcpServers": {
    "everything": {
      "serverUrl": "http://127.0.0.1:8285/",
      "timeoutSeconds": 8
    }
  }
}
```

### 2.1 server 清单
| server 名 | serverUrl | timeoutSeconds | 出处 |
| :--- | :--- | :--- | :--- |
| `everything` | `http://127.0.0.1:8285/` | 8 | `mcp_config.json:3`–`:6` |

- 全文仅配置 **1 个** MCP server：`everything`，指向本地环回地址 `127.0.0.1:8285`，超时 8 秒。出处：`mcp_config.json:2`–`:7`。

### 2.2 脱敏核验
- 全文（8 行）**不含** `apiKey`、`token`、`authorization`、`headers` 等任何凭据字段；唯一 URL 为本地环回地址，非敏感信息。
- 结论：本文件无 key/token 需要脱敏；按脱敏规则核验后如实记录「无需脱敏」，未出现明文密钥。出处：`mcp_config.json:1`–`:8` 全文 Read。

---

## 3. fe-design-rules.mjs 全文逐条（绝对路径：`C:/Users/caocaobi/.agents/fe-design-rules.mjs`，45 行）

> 文件定位：ZCode 全局 SessionStart hook，注入「前端设计与展示产出铁律」；由 `~/.zcode/cli/config.json` 的 SessionStart 事件调用，全局生效、所有项目（行 2–4）。
> 协议：hook 收 stdin JSON，stdout 正文作为 additionalContext 注入会话（行 5）。失败安全：任何异常静默 `exit 0`，绝不阻塞会话（行 6）。
> 出处：`fe-design-rules.mjs:1`–`:45` 全文 Read。

### 3.1 程序骨架（行 1–17、37–45）
- shebang `#!/usr/bin/env node`（行 1）。
- stdin 读取：设 utf8 编码，Promise 监听 `data`/`end`，`setTimeout(resolve, 1500)` 作 1.5 秒兜底（行 8–16）；外层 `try{}catch{}` 静默吞异常（行 9、16）。
- 注入执行：解析 stdin 为 JSON（`JSON.parse(stdin || '{}')`，行 38），无论何场景均 `process.stdout.write(RULES)` 输出规则正文并 `exit(0)`（行 39–41）；解析异常走 `catch` 静默 `exit(0)`（行 42–44）。注释标明「SessionStart 场景注入；其它场景也放行（幂等、轻量）」（行 39）。
- 出处：`fe-design-rules.mjs:1`–`:17`、`:37`–`:45`。

### 3.2 注入正文 RULES 常量（行 18–35）——逐条

标题：「前端设计与展示产出铁律（全局强制，2026-11-15 用户明令）」（行 19）。
适用范围（行 21）：网页/Web UI/组件/仪表盘/落地页/PPT/海报/论文排版等一切「给人看的产出」，优先级高于模型默认审美与习惯，违反即重做。

#### 第 1 节：设计流程强制（行 23–27）——4 条
1. 禁止裸写 UI：写界面前必须先调用设计技能 impeccable（首选完整工作流）、design-taste-frontend（真实站点参照 + 真实浏览器检查）、frontend-design（基调方向）；审查用 web-interface-guidelines + `npx impeccable detect`（行 24）。
2. 无参考先找参考：用户没给设计稿时第一步必须 WebSearch 同类顶级真实产品站点，用 chrome-devtools MCP 截图提取真实设计系统（配色/字体/间距/布局骨架），以真实证据代替想象（行 25）。
3. 禁用 AI slop 默认套路：Inter/Roboto 唯一字体、紫蓝渐变 hero、等距三栏 feature 卡、emoji 当图标、浅灰圆角卡片阵列等默认审美一律禁用；设计方向必须明确且非常规（行 26）。
4. 交付前必须真实浏览器截图自检（后台进程 + CDP 截图），修完布局/留白/对齐再交付（行 27）。

#### 第 2 节：UI 文本铁律（行 29–34）——5 条
1. 严禁在 UI 中出现任何开发向/元向文本：实现说明、设计思路解释、技术选型陈述、“本页面使用了…”、TODO、README 式段落（行 30）。
2. 严禁出现“该内容为 AI 生成，仅供参考”及同义免责小字，除非用户明确要求（行 31）。
3. 严禁把用户需求原文、对话语气（“你说得对，但是…”）、功能超长描述塞进正文/页脚/折叠小字；文案按产品文案标准（短、准、面向用户动作）（行 32）。
4. 开发要求与设计理由只能存在于代码注释/commit/PR/独立设计文档，UI 内零容忍（行 33）。
5. 展示类产出（PPT/论文/海报）同理：面向读者写作，禁止面向作者的备注与元叙述（行 34）。

### 3.3 与 AGENTS.md 第 13 节的关系
fe-design-rules.mjs 注入正文与 `AGENTS.md:146`–`:175` 第 13 节内容同源（同为 2026-11-15 用户明令，主题、措辞高度一致），差异：
- AGENTS.md 第 13 节列明具体已装技能版本号（impeccable 4.9.1、design-taste-frontend taste v2.5 等），注入正文未带版本号；出处 `AGENTS.md:149`–`:151` vs `fe-design-rules.mjs:24`。
- AGENTS.md 13.2 有 6 条（含“拿不准就改写或删或问用户”第 6 条），注入正文第 2 节仅 5 条，缺该第 6 条；出处 `AGENTS.md:174` vs `fe-design-rules.mjs:29`–`:34`。
- AGENTS.md 13.1 首条提 `npx impeccable detect` 与三技能名全称，注入正文一致但精简了版本括注；出处 `AGENTS.md:155`–`:157` vs `fe-design-rules.mjs:24`。

---

## 4. .skill-lock.json 全文（绝对路径：`C:/Users/caocaobi/.agents/.skill-lock.json`，1084 行）

> 已用 Read 工具全文读完 1084 行（未分段，未超上限）。并用 `python -I` 解析校验计数。

### 4.1 顶层结构与实测计数
命令：`python -I -c "import json; d=json.load(open(r'C:/Users/caocaobi/.agents/.skill-lock.json',encoding='utf-8')); ..."`

| 字段 | 实测值 | 出处 |
| :--- | :--- | :--- |
| `version` | **3** | `.skill-lock.json:2` |
| `skills`（收录 skill 总数） | **101** | `.skill-lock.json:3`–`:969` |
| `dismissed.findSkillsPrompt` | `true` | `.skill-lock.json:970`–`:972` |
| `lastSelectedAgents`（数量） | **52** | `.skill-lock.json:973`–`:1026` |
| `defaultTargetAgents.global`（数量） | **51** | `.skill-lock.json:1028`–`:1080` |
| `defaultTargetAgents.project` | `["claude-code"]`（1 项） | `.skill-lock.json:1081`–`:1083` |

### 4.2 `skills` 来源分布（101 项，按 source 归类，均带绝对路径行号出处）
以下按全文出现的 source 归类，计数为逐条 Read 所见：

| source（仓库/站点） | 代表 skill（出处行） | 说明 |
| :--- | :--- | :--- |
| `google-labs-code/stitch-skills` | stitch::code-to-design（`:4`）、design-md（`:13`）、shadcn-ui（`:70`）、taste-design（`:88`）、stitch 家族多条 | sourceType=github，多为 `plugins/stitch-*/skills/*` 路径 |
| `mattpocock/skills` | prototype（`:22`）、grill-me（`:51`）、diagnose（`:107`）、tdd（`:388`）、wayfinder（`:607`）等 | 带 `pluginName: mattpocock-skills`，多条 updatedAt=2026-06-02 |
| `microsoft/GitHub-Copilot-for-Azure` | azure-observability（`:32`）、azure-cost-optimization（`:117`）、azure-compute（`:191`）、azure-validate（`:379`）等 | sourceType=github，路径 `plugin/skills/*` |
| `anthropics/skills` | pdf（`:41`）、doc-coauthoring（`:153`）、docx（`:312`）、frontend-design（`:493`）、pptx（`:522`）、xlsx（`:247`）等 | pluginName 分 document-skills / example-skills / claude-api |
| `vercel-labs/skills` | find-skills（`:79`） | sourceType=github |
| `vercel-labs/agent-skills` | vercel-react-best-practices（`:361`） | sourceType=github |
| `wshobson/agents` | python-testing-patterns（`:61`）、python-design-patterns（`:173`） | 路径 `plugins/python-development/skills/*` |
| `addyosmani/agent-skills` | ci-cd-and-automation（`:135`） | sourceType=github |
| `Evol-ai/SkillCompass` | skill-compass（`:144`） | skillPath 直接为 `SKILL.md` |
| `langchain-ai/langchain-skills` | langgraph-persistence（`:210`）、deep-agents-memory（`:332`）、langchain-fundamentals（`:532`）、langchain-rag（`:579`） | 路径 `config/skills/*` |
| `sickn33/antigravity-awesome-skills` | docker-expert（`:266`） | sourceType=github |
| `pbakaus/impeccable` | impeccable（`:294`） | skillPath `skill/SKILL.md` |
| `Sayhi-bzb/Agent-HTML` | ahtml（`:370`） | skillPath `.agents/skills/ahtml/SKILL.md` |
| `github/awesome-copilot` | multi-stage-dockerfile（`:561`） | sourceType=github |
| `open.feishu.cn`（well-known） | lark-approval（`:617`）至 lark-workflow-standup-report（`:877`）共 27 条（python 精确计数） | sourceType=well-known，`skillFolderHash` 为空串，改用 `wellKnownDigest`（sha256:...）+ `sourceBaseUrl: https://open.feishu.cn`；installedAt 均为 2026-08-17 |
| `microsoft/azure-skills` | microsoft-foundry（`:887`） | updatedAt=2026-11-14（全表最新更新之一） |
| `nextlevelbuilder/ui-ux-pro-max-skill` | banner-design（`:896`）、brand（`:905`）、design（`:914`）、design-system（`:923`）、slides（`:932`）、ui-styling（`:941`）、ui-ux-pro-max（`:950`）共 7 条 | installedAt 均 2026-11-15T12:31:03，路径 `.claude/skills/*` |
| `Leonxlnx/taste-skill` | design-taste-frontend（`:959`） | pluginName=taste-skill，installedAt=2026-11-15T12:31:13 |

- 出处：`.skill-lock.json:3`–`:969` 全文逐条 Read。

### 4.3 结构特征与时间线
- 最早安装：microsoft/GitHub-Copilot-for-Azure 系列（2026-03-03，如 `:38`）；mattpocock 系（2026-05-20，如 `:29`）；anthropics/stitch 系大批（2026-05-23，如 `:10`、`:46`）。
- 最新批次：2026-11-15 的 ui-ux-pro-max 7 件套（`:896`–`:958`）与 design-taste-frontend（`:959`–`:968`），与 AGENTS.md 第 13 节「2026-11-15 用户明令」设计技能链在时间上吻合。出处：`.skill-lock.json:896`–`:968`。
- Lark 系 **27 条**（python 精确计数 27，与 disabled manifest 的 lark 数一致）走飞书 well-known 协议（非 github），是唯一使用 `wellKnownDigest` 与空 `skillFolderHash` 的分组。出处：`.skill-lock.json:617`–`:886`。
- `lastSelectedAgents`（52 项）与 `defaultTargetAgents.global`（51 项）为大量 IDE/CLI agent 名（amp、cline、codex、cursor、gemini-cli、github-copilot、kimi-code-cli、opencode、qoder、claude-code、trae 等），`project` 仅 `claude-code`。出处：`.skill-lock.json:973`–`:1084`。

### 4.4 脱敏核验
- 全文无 `apiKey`/`token`/`secret`/`authorization` 等凭据字段。
- `wellKnownDigest` 为内容 sha256 摘要、`skillFolderHash` 为 git 提交哈希、`sourceUrl` 为公开仓库地址——均非密钥，予以保留。
- 结论：`.skill-lock.json` 无 key/token 需脱敏。出处：1084 行全文 Read。

---

## 5. skills/ 目录清单（绝对路径：`C:/Users/caocaobi/.agents/skills/`）

### 5.1 实测计数
命令（在 `skills/` 下）：`find . -maxdepth 1 -type d ! -name . | wc -l` = **13**；`find . -maxdepth 1 -type l | wc -l` = **20**；`-lname '*/.cc-switch/*'` = **15**；`-lname '*/.copilot/*'` = **5**。

- 实体目录 13 个，其中 `.skill-learning`（`skills/.skill-learning/`，Oct 26 14:45）为隐藏元数据目录；**可见实体技能恰为 12 个**。20 条软链全部指向外部仓（`.cc-switch` 15 + `.copilot` 5），15+5=20 校验通过。与任务描述「12 实体 + 20 软链（.cc-switch 15、.copilot 5）」完全一致。

### 5.2 12 个可见实体技能（本地真实目录）
| # | 名称 | 绝对路径 | 目录时间 |
| :--- | :--- | :--- | :--- |
| 1 | a11y-debugging | `C:/Users/caocaobi/.agents/skills/a11y-debugging/` | Nov 15 20:32 |
| 2 | banner-design | `C:/Users/caocaobi/.agents/skills/banner-design/` | Nov 15 20:30 |
| 3 | brand | `C:/Users/caocaobi/.agents/skills/brand/` | Nov 15 20:30 |
| 4 | chrome-devtools | `C:/Users/caocaobi/.agents/skills/chrome-devtools/` | Nov 15 20:30 |
| 5 | design | `C:/Users/caocaobi/.agents/skills/design/` | Nov 15 20:30 |
| 6 | design-system | `C:/Users/caocaobi/.agents/skills/design-system/` | Nov 15 20:30 |
| 7 | design-taste-frontend | `C:/Users/caocaobi/.agents/skills/design-taste-frontend/` | Nov 15 20:31 |
| 8 | microsoft-foundry | `C:/Users/caocaobi/.agents/skills/microsoft-foundry/` | Nov 14 10:41 |
| 9 | slides | `C:/Users/caocaobi/.agents/skills/slides/` | Nov 15 20:30 |
| 10 | ui-styling | `C:/Users/caocaobi/.agents/skills/ui-styling/` | Nov 15 20:30 |
| 11 | ui-ux-pro-max | `C:/Users/caocaobi/.agents/skills/ui-ux-pro-max/` | Nov 15 20:31 |
| 12 | web-interface-guidelines | `C:/Users/caocaobi/.agents/skills/web-interface-guidelines/` | Nov 15 20:32 |
- 另：隐藏目录 `.skill-learning`（`C:/Users/caocaobi/.agents/skills/.skill-learning/`，Oct 26 14:45）。
- 出处：`ls -la /c/Users/caocaobi/.agents/skills/` 全量输出。

### 5.3 15 条 .cc-switch 软链（指向 `C:/Users/caocaobi/.cc-switch/skills/`）
| 链接名 | 目标（实测 readlink） | 绝对路径出处 |
| :--- | :--- | :--- |
| diagnose | `/c/Users/caocaobi/.cc-switch/skills/diagnose` | `skills/diagnose` (Nov 3 17:50) |
| docx | `/c/Users/caocaobi/.cc-switch/skills/docx` | `skills/docx` (Nov 3 17:50) |
| fe-offline-design | `/c/Users/caocaobi/.cc-switch/skills/fe-offline-design` | `skills/fe-offline-design` (Nov 3 17:50) |
| fe-ui-inspect | `/c/Users/caocaobi/.cc-switch/skills/fe-ui-inspect` | `skills/fe-ui-inspect` (Nov 3 17:50) |
| find-skills | `/c/Users/caocaobi/.cc-switch/skills/find-skills` | `skills/find-skills` (Nov 3 17:50) |
| frontend-design | `/c/Users/caocaobi/.cc-switch/skills/frontend-design` | `skills/frontend-design` (Nov 3 17:50) |
| handoff | `/c/Users/caocaobi/.cc-switch/skills/handoff` | `skills/handoff` (Nov 3 17:50) |
| impeccable | `/c/Users/caocaobi/.cc-switch/skills/impeccable` | `skills/impeccable` (Nov 3 17:59) |
| pdf | `/c/Users/caocaobi/.cc-switch/skills/pdf` | `skills/pdf` (Nov 3 17:50) |
| powershell-windows | `/c/Users/caocaobi/.cc-switch/skills/powershell-windows` | `skills/powershell-windows` (Nov 3 17:50) |
| pptx | `/c/Users/caocaobi/.cc-switch/skills/pptx` | `skills/pptx` (Nov 3 17:50) |
| skill-compass | `/c/Users/caocaobi/.cc-switch/skills/skill-compass` | `skills/skill-compass` (Nov 3 17:50) |
| skill-creator | `/c/Users/caocaobi/.cc-switch/skills/skill-creator` | `skills/skill-creator` (Nov 3 17:50) |
| write-a-skill | `/c/Users/caocaobi/.cc-switch/skills/write-a-skill` | `skills/write-a-skill` (Nov 3 17:50) |
| xlsx | `/c/Users/caocaobi/.cc-switch/skills/xlsx` | `skills/xlsx` (Nov 3 17:50) |
- 出处：`ls -la /c/Users/caocaobi/.agents/skills/` 全量输出（软链目标为 ls 解析显示）。

### 5.4 5 条 .copilot 软链（指向 superpowers-marketplace）
| 链接名 | 目标（实测 readlink） |
| :--- | :--- |
| brainstorming | `/c/Users/caocaobi/.copilot/installed-plugins/superpowers-marketplace/superpowers/skills/brainstorming` |
| executing-plans | `/c/Users/caocaobi/.copilot/installed-plugins/superpowers-marketplace/superpowers/skills/executing-plans` |
| systematic-debugging | `/c/Users/caocaobi/.copilot/installed-plugins/superpowers-marketplace/superpowers/skills/systematic-debugging` |
| verification-before-completion | `/c/Users/caocaobi/.copilot/installed-plugins/superpowers-marketplace/superpowers/skills/verification-before-completion` |
| writing-plans | `/c/Users/caocaobi/.copilot/installed-plugins/superpowers-marketplace/superpowers/skills/writing-plans` |
- 5 条均建立于 May 23 19:50。出处：`ls -la /c/Users/caocaobi/.agents/skills/` 全量输出。

### 5.5 结构洞察
- 12 个实体中 10 个为 2026-11-15 批量落位（设计技能链），与 AGENTS.md 第 13 节、fe-design-rules.mjs、lock 文件 11-15 批次四处互相印证。出处：`skills/` 目录时间 + `AGENTS.md:149`–`:151` + `.skill-lock.json:896`–`:968`。
- 软链是「单一真源、多仓共享」策略：`impeccable`/`find-skills`/`docx` 等在 lock 中有 github 来源记录，本地却是软链到 `.cc-switch/skills`，说明 `.agents/skills` 是消费端而非安装源。出处：`skills/impeccable` 软链 + `.skill-lock.json:294`–`:302`。

---

## 6. skills_disabled/ 目录（绝对路径：`C:/Users/caocaobi/.agents/skills_disabled/`）

### 6.1 目录实测
命令：`ls -la /c/Users/caocaobi/.agents/skills_disabled/` + `find . -maxdepth 1 -type d ! -name . | wc -l` = **49** 个禁用技能目录 + 2 个文件（`disabled_manifest.json`、`restore_global_skills.py`）。

49 个目录按家族分类（python 精确计数）：飞书 lark-* **27 个**、Azure azure-* **10 个**、网络/系统运维 **9 个**（apache、firewall、nginx、ssh、ssl-tls、network-tools、system-admin、systemd、user-permissions）、学科求解 **3 个**（math、physics-solver、sympy）。合计 27+10+9+3=49，与目录实测及 manifest 声明一致。
> 精确统计以 manifest 的 `disabled_skills` 数组为准（下述 6.2 逐条列出 49 项）。

### 6.2 disabled_manifest.json 全文（56 行，绝对路径：`C:/Users/caocaobi/.agents/skills_disabled/disabled_manifest.json`）
- `timestamp`: `2026-09-23 17:12:53`（行 2）
- `source`: `C:/Users/caocaobi/.agents/skills`（行 3）
- `disabled_count`: **49**（行 4）
- `disabled_skills`（49 项，行 5–55）：
  - lark 系 **27 项**：lark-approval、lark-apps、lark-attendance、lark-base、lark-calendar、lark-contact、lark-doc、lark-drive、lark-event、lark-im、lark-mail、lark-markdown、lark-minutes、lark-note、lark-okr、lark-openapi-explorer、lark-shared、lark-sheets、lark-skill-maker、lark-slides、lark-task、lark-vc、lark-vc-agent、lark-whiteboard、lark-wiki、lark-workflow-meeting-summary、lark-workflow-standup-report（行 6–32，python 计数 27）
  - azure 系 **10 项**：azure-compute、azure-cost-optimization、azure-deploy、azure-diagnostics、azure-observability、azure-prepare、azure-resource-lookup、azure-resource-visualizer、azure-storage、azure-validate（行 33–42，python 计数 10）
  - 运维系：apache、nginx、systemd、firewall、ssh、ssl-tls、network-tools、system-admin、user-permissions（行 43–51）
  - 学科系：math、physics-solver、sympy（行 52–54）
- `not_found`: `[]`（行 56）——禁用时 49 项全部在 skills 源目录找到并成功移出。
- 出处：`disabled_manifest.json:1`–`:56` 全文 Read。

> 计数说明：python 精确计数确认 manifest 数组恰 49 项 = 27 lark + 10 azure + 9 运维 + 3 学科，与文件声明 `disabled_count: 49`（行 4）及目录实测 49（`find | wc -l`）三者完全一致，无歧义。

### 6.3 restore_global_skills.py 全文（16 行，绝对路径：`C:/Users/caocaobi/.agents/skills_disabled/restore_global_skills.py`）
逐行作用（全文 Read，行 1–16）：
1. `import os, shutil, json`（行 1）。
2. 常量 `AGENTS_SKILLS = 'C:/Users/caocaobi/.agents/skills'`、`DISABLED_DIR = 'C:/Users/caocaobi/.agents/skills_disabled'`（行 3–4）。
3. 以 utf-8 打开 `disabled_manifest.json` 并 `json.load`（行 6–7）。
4. 遍历 `manifest['disabled_skills']`（行 9）：`src = DISABLED_DIR/<name>`、`dst = AGENTS_SKILLS/<name>`（行 10–11）。
5. 若 src 存在（行 12）：若 dst 已存在则 `shutil.rmtree(dst)` 删除（行 13–14），再 `shutil.move(src, dst)` 移回（行 15）。
6. 结束 `print('All global skills restored successfully.')`（行 16）。

### 6.4 风险提示（客观记录，非本次操作）
- 该恢复脚本含破坏性逻辑：`shutil.rmtree(dst)`（行 14）会删除 skills 目录下已存在的同名项。本次盘点**未执行**此脚本。
- 恢复是「覆盖式」：若 49 个技能对应的真源已更新，直接 restore 会用 2026-09-23 归档的旧版本覆盖现有同名目录。出处：`restore_global_skills.py:12`–`:15`。

---

## 7. 三份 .bak 与现行版 AGENTS.md 的 diff -q 关系（绝对路径目录：`C:/Users/caocaobi/.agents/`）

### 7.1 实测命令与输出
命令 1：`for f in AGENTS.md.bak-20260924-batch4b AGENTS.md.bak-20261115-fe AGENTS.md.bak_pardon_20260904; do echo "=== $f vs AGENTS.md ==="; diff -q ".../$f" ".../AGENTS.md"; done`

输出（Exit code 1，因 diff 检出差异而非零，属预期）：
```
=== AGENTS.md.bak-20260924-batch4b vs AGENTS.md ===
Files .../AGENTS.md.bak-20260924-batch4b and .../AGENTS.md differ
=== AGENTS.md.bak-20261115-fe vs AGENTS.md ===
Files .../AGENTS.md.bak-20261115-fe and .../AGENTS.md differ
=== AGENTS.md.bak_pardon_20260904 vs AGENTS.md ===
Files .../AGENTS.md.bak_pardon_20260904 and .../AGENTS.md differ
```

命令 2（差异规模）：`diff "$f" AGENTS.md | grep -c '^[<>]'`

| 备份文件 | 绝对路径 | diff -q 结论 | 差异行数（含 `<`/`>` 行） | 文件大小 |
| :--- | :--- | :--- | :--- | :--- |
| AGENTS.md.bak-20260924-batch4b | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20260924-batch4b` | **differ** | 257 | 5881 B |
| AGENTS.md.bak-20261115-fe | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20261115-fe` | **differ** | 31 | 10959 B |
| AGENTS.md.bak_pardon_20260904 | `C:/Users/caocaobi/.agents/AGENTS.md.bak_pardon_20260904` | **differ** | 220 | 3457 B |

- 现行版：`C:/Users/caocaobi/.agents/AGENTS.md`，13772 B。

### 7.2 关系解读（基于文件名、大小、差异行数的客观推断，标注为推断）
- 三份备份**均非**现行版的等同副本（diff -q 全部 differ）。出处：命令 1 输出。
- `AGENTS.md.bak_pardon_20260904`：最小（3457 B）、差异最大（220 行）——对应 2026-09-04 PARDON 治理铁律（第 6 节，行 68–78）写入前的早期版本；其命名与现行第 6 节标题「CyberDomain PARDON 治理铁律」呼应。出处：文件名 + `AGENTS.md:68`–`:78`。
- `AGENTS.md.bak-20260924-batch4b`：5881 B、差异 257 行——2026-09-24 batch4b 批次备份，差异行数最多，反映 9 月下旬到 11 月间规则大幅扩充（第 9 节、NONBLOCK-EXEC-RULES、第 10 节、第 13 节均为后期加入）。出处：文件名 + `AGENTS.md:102`–`:175`。
- `AGENTS.md.bak-20261115-fe`：10959 B、差异仅 31 行——最新备份（11-15），差异最小，内容最接近现行版；31 行差异应主要对应 2026-11-15 第 13 节「前端设计与展示产出铁律」的最终定稿（现行版比该备份大约 2.8 KB）。出处：文件大小 10959 vs 13772 + `AGENTS.md:146`–`:175`。
- 文件时间线：bak_pardon（09-04/09-02）< bak-batch4b（09-24）< bak-20261115-fe（11-15 20:34，与现行版同分钟）≤ 现行版（11-15 20:34）。出处：`ls -la` 输出。

> 说明：以上对“差异内容对应哪些章节”的解读属基于文件名/大小/行数的合理推断；本次未逐行 diff 内容正文（任务仅要求 diff -q 关系），如需内容级差异结论应另做逐行 diff。

---

## 8. 全局脱敏核验汇总

按任务硬约束「API key/token 一律脱敏（前8字符+已脱敏）」核验全部被读文件：
- `mcp_config.json`：无 key/token 字段，仅本地环回 URL `http://127.0.0.1:8285/`，无需脱敏。出处：`mcp_config.json:1`–`:8`。
- `.skill-lock.json`：无 key/token；`wellKnownDigest`（sha256）、`skillFolderHash`（git hash）、`sourceUrl`（公开仓库）均非密钥。出处：1084 行全文。
- `AGENTS.md`：仅含本地代理地址 `127.0.0.1:15721` 与本地磁盘路径，无密钥。出处：`AGENTS.md:58`–`:60`。
- `fe-design-rules.mjs`、`disabled_manifest.json`、`restore_global_skills.py`：无密钥字段。
- 结论：本次扫描的全部文件中**未发现任何明文 API key/token**，故无字段需要执行“前8字符+已脱敏”处理；如实记录核验结果，未编造脱敏样例。

---

## 9. 执行合规声明

1. **全读铁令**：AGENTS.md（174 行）、mcp_config.json（8 行）、fe-design-rules.mjs（45 行）、.skill-lock.json（1084 行）、disabled_manifest.json（56 行）、restore_global_skills.py（16 行）均用 Read 工具读全文，每条规则均标注了绝对出处行号；未出现只读开头 30 行的情况。
2. **10 秒死线**：所有命令均为短命令（`ls`/`wc -l`/`diff -q`/`find -maxdepth 1`/`python -I` 解析），单条前台耗时远低于 10 秒，无超时、无缩窄重跑。
3. **只读探查**：未修改/删除任何被盘点文件；未执行 `restore_global_skills.py` 等会变更状态的脚本；唯一写入为本报告文件。
4. **零猜测**：所有路径先 `ls`/`find` 实测；目标全部命中，探测不中清单为空；推断类结论（第 7.2 节）已显式标注为推断。
5. **脱敏**：已按规则核验，无明文密钥需处理（见第 8 节）。

---

## 10. 一句话总览

`C:/Users/caocaobi/.agents/` 是 jiozhaoyue/agents 仓的全局智能体规则与技能消费中枢：以 174 行 AGENTS.md 为规则真源（含全程出声、检索先行、10 秒非阻塞、禁自测、前端设计与 UI 文本铁律等 14 个规则块），配合 fe-design-rules.mjs 注入前端铁律、mcp_config.json 挂接本地 everything server（127.0.0.1:8285）、.skill-lock.json 记录 101 个技能来源，消费端 skills/ 以 12 实体 + 20 软链（15→.cc-switch、5→.copilot）组织，另有 49 个技能经 manifest 归档至 skills_disabled/ 并配覆盖式恢复脚本；三份 .bak 均与现行版有差异（31–257 行）。

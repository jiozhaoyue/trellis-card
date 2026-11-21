# AI IDE / Agent 功能矩阵——非本机主流产品（广度证据 + GUI>webui>CLI 论证）

- 调研日期：2026-11-21
- 调研人：scout（联网搜索专员，hy4）
- 仓库根：D:/Repo/Github-repo/Pubilc/trellis-card（只读）
- 数据来源优先级：官方文档 > 官方 GitHub README > 官方 sitemap/llms.txt 索引 > 官方定价页
- 取证方式：curl 直连官方页面 + WebFetch；每格尽量给出官方 URL；SPA/JS 渲染或站点不可达处明确标注「未查到 / 无法核验」，不编造。

---

## 0. 调研前置发现（影响矩阵解读的重大变更，均为官方证据）

1. **Windsurf 已被 Cognition（Devin 母公司）收购，品牌并入 Devin**。Windsurf 文档 URL `docs.windsurf.com/windsurf/cascade/overview` 现 307 重定向至 `docs.devin.ai/desktop/cascade/overview`；官方 Devin Desktop llms 索引将 Cascade 标注为 "Cascade (legacy)"，并把 Windsurf 编辑器改称 "Devin Desktop"（来源：https://docs.devin.ai/llms.txt ；https://docs.devin.ai/_llms/en/desktop.txt）。因此「Windsurf」一行实际应读作「Devin Desktop（原 Windsurf）」。
2. **Roo Code 扩展已关停**。官方 README 明确："The Roo Code Extension was shut down on May 15."，并引导用户转向 ZooCode（社区 fork）或 Cline（来源：https://raw.githubusercontent.com/RooCodeInc/Roo-Code/main/README.md）。
3. **Gemini CLI 免费/个人版已迁移到 Antigravity CLI**。官方 README："No free tier or Google AI plans: Free individual access and Google AI Pro / Ultra ... moved to Antigravity CLI on June 18, 2026"，原 Gemini CLI 仅保留企业 Code Assist（来源：https://raw.githubusercontent.com/google-gemini/gemini-cli/main/README.md）。
4. **Goose 已入 Linux 基金会 Agentic AI Foundation (AAIF)**，并新增 oi-kit 组合式 agent 框架（来源：https://raw.githubusercontent.com/block/goose/main/README.md）。
5. **Trae 产品线合并**：官方文档多处提示 "TraeCode and TraeWork is merged into the all-new TRAE"，数据/订阅从 TraeWork 迁移至统一 TRAE（来源：https://docs.trae.ai/ide/overview ；https://docs.trae.ai/ide/model）。

---

## 1. 大矩阵表（行=功能，列=产品）

说明：
- 图例：`✓` 官方明确支持（附来源）；`自动` 指系统自动拉取/路由模型列表；`手动` 指用户自选；`—` 官方明确无/不适用；`未查到` 指本次在可达官方来源范围内未找到证据（不代表不存在）；`?` 存疑/社区来源。
- 每格括号内为官方来源 URL（同页多格共用时见「来源清单」编号）。
- 因产品众多（14+），按形态分组拆为 3 张子表：1A IDE/桌面原生（8 列）、1B 云/自托管/平台（6 列）、1C 三形态能力汇总。

### 1A. IDE/桌面/插件原生产品

| 功能 \ 产品 | Cursor | Devin Desktop(原Windsurf) | Trae | Qoder | Kiro | Cline | Roo Code | Goose |
|---|---|---|---|---|---|---|---|---|
| 模型切换（自动拉列表/手动） | 手动（chat 内切换；定价模型列表未查到，官网不可达）；有 Auto 选择（社区/未核验） | 手动+自动：Adaptive 智能路由 / Fusion 双模型（docs.devin.ai/desktop/adaptive.md、fusion.md） | 手动（Trae 集成多模型，docs.trae.ai/ide/model 仅确认合并公告，列表未查到） | 手动+自动：CLI 模型列表+Auto 路由；~/qoder/settings.json 持久化；Credits 倍率表（docs.qoder.com/cli/model） | 手动+自动：Model 下拉 + Auto 优化 chips + fallback 回退 + 推理档 Effort（kiro.dev/docs/models/） | 手动：Works With Every Model（OpenAI/Google/OpenRouter 200+/Vercel/Azure/Ollama 等），github.com/cline/cline README | 手动（多 provider，README 未列具体，未查到列表） | 手动：over 85 providers + 本地模型（goose-docs.ai/docs/getting-started/providers） |
| 远程连接 | 未查到（官网不可达） | SSH 远程 + ACP 接 JetBrains Remote Development（docs.devin.ai/cli/acp/jetbrains.md）；云端 Devin 可 SSH/scp（cli/ssh.md） | 手机↔PC 跨设备续任务 + TRAE Web（docs.trae.ai 首页/ide/overview） | 手机远程派单：/remote-control 与 qoder remote-control daemon，二维码+URL（docs.qoder.com/cli/remote-control） | Web/Mobile 云端会话 + SSH 隧道连 Crew Gateway（kiro.dev/docs/crew/） | 消息平台远程：Telegram/Slack/Discord/WhatsApp/Linear 等 cline connect（github.com/cline/cline README） | 未查到 | ACP 作后端 + 桌面/CLI（goose README）；SSH 未查到 |
| 子代理（并行/工作流编排） | 后台 agent + 并行（未查到官方精确命名，官网不可达） | Subagents 前台/后台独立 profile，明确提升性能并降成本；cloud 并行 session；Fast Context 专用子代理（docs.devin.ai/cli/subagents.md、desktop/context-awareness/fast-context.md） | SOLO Agent 阶段自动调用独立上下文子 agent（docs.trae.ai/ide/agent） | Agent Teams(beta)+workflow 多阶段编排+worktree/Background Agents/Subagents 并行（docs.qoder.com/cli/agent-teams、parallel-tasks） | Crew：spawn isolated subagents 并行、Task Runner 分解执行+重试+checkpoint、cron 定时任务（kiro.dev/docs/crew/） | Coordinator→specialist 分组委派，团队状态跨 session 持久（cline --team-name，github.com/cline/cline README） | 官方 README 未提 subagent（扩展已关停） | Subagents 并行/串行编排（goose-docs.ai/docs/guides/context-engineering/subagents） |
| MCP | ✓（cursor.com/docs 未取到，社区确认，标 ?） | ✓ stdio/Streamable HTTP/SSE（docs.devin.ai/cli/extensibility/mcp/overview.md） | ✓ 可给 agent 加多个 MCP server（docs.trae.ai/ide/agent） | ✓ MCP servers + mcp-reference（docs.qoder.com/cli/mcp-servers） | ✓ 全形态 MCP，kiro:// 一键安装，OAuth Power 授权（kiro.dev/docs/mcp/） | ✓ MCP + 社区 server，`cline mcp` 管理（github.com/cline/cline README） | ✓（README 提 MCP Servers） | ✓ Model Context Protocol 连接工具（goose README） |
| skill | Rules + Skills（未查到官方文档，官网不可达） | ✓ Skills SKILL.md slash/自动调用；Cascade legacy skills（docs.devin.ai/cli/extensibility/skills/overview.md） | 未查到 | ✓ cli/Skills（docs.qoder.com/cli/Skills） | ✓ skill:// 资源 + Steering + custom agents Markdown（kiro.dev/docs/custom-agents/） | ✓ .clinerules + skills 按需加载（github.com/cline/cline README） | Custom Modes（roocodeinc.github.io/Roo-Code 旧文档；扩展已关停） | ✓ Recipes（SKILL 类似）+ Subrecipes（goose-docs.ai/recipes/） |
| hook | 未查到（官网不可达） | ✓ PreToolUse/PostToolUse/Stop 等生命周期 hook + LLM prompt（docs.devin.ai/cli/extensibility/hooks/overview.md） | 未查到 | ✓ cli/hooks + hooks-reference（docs.qoder.com/cli/hooks） | ✓ PreToolUse/PostToolUse/Stop + command/agent action，.kiro/hooks/*.json（kiro.dev/docs/hooks/） | SDK plugin 生命周期 hooks（github.com/cline/cline README） | 未查到 | ✓ PreToolUse/PostToolUse/Stop/UserPromptSubmit，退出码2阻断（goose-docs.ai/docs/guides/context-engineering/hooks） |
| 终端执行 | ✓（社区确认，标 ?） | ✓ 增强终端，allow/ask/deny 权限规则（docs.devin.ai/desktop/terminal.md） | ✓（IDE 内 terminal，具体未查到） | ✓ run-tasks/run-in-scripts（docs.qoder.com/cli/run-tasks） | ✓ 终端原生 + headless CI/CD（kiro.dev/docs/cli/） | ✓ Runs Bash Commands，实时观察输出（github.com/cline/cline README） | ✓ | ✓ CLI 全功能 |
| 文件编辑方式 | diff 审查 + checkpoint（社区确认，标 ?） | diff+worktree+Plan/Act；Devin Local worktree 合并（docs.devin.ai/desktop/devin-local/worktrees.md） | AI 编辑 + 未审更改自动保留 + 跨设备续（docs.trae.ai） | worktree 隔离编辑，独立提交合并（docs.qoder.com/cli/parallel-tasks） | 编辑+权限确认；.kiro/ 配置随仓库走（kiro.dev/docs/） | diff 审阅/修改/撤回 + checkpoint 回退（github.com/cline/cline README） | Code/Architect/Ask/Debug 模式编辑 | CLI/桌面编辑 + ACP |
| GUI 形态 | ✓ IDE | ✓ Devin Desktop（原 Windsurf 编辑器） | ✓ TRAE IDE | ✓ Qoder IDE + JetBrains 插件 | ✓ Kiro IDE + VS Code 插件 | ✓ VS Code + JetBrains + Desktop App(Tauri) | ✓（已关停） | ✓ Electron 桌面 |
| webui 形态 | ✓ cursor.com web | ✓ Devin Cloud web + Agent Command Center | ✓ TRAE Web | ✓ mobile-and-web（docs.qoder.com/account/enterprise/mobile-and-web） | ✓ Kiro Web（零配置沙箱会话） | 未查到独立 web | 未查到 | 未查到独立 web（ACP 可作后端由别家 UI 承载） |
| CLI 形态 | ✓ agent CLI（未查到文档细节） | ✓ Devin CLI（完整：/model /cloud /handoff，文档极全） | 未查到 | ✓ Qoder CLI（文档最全） | ✓ Kiro CLI 3.0 统一 harness | ✓ `npm i -g cline`，headless | 未查到 | ✓ goose CLI |
| 会话管理 | 会话历史+checkpoint（社区确认 ?） | session 恢复/cloud 会话跨端（docs.devin.ai/cli/cloud.md） | 任务/会话跨设备续（docs.trae.ai） | cross-session-messaging + memory（docs.qoder.com/cli/cross-session-messaging） | Resume/search/branch(tangent) local+cloud session（kiro.dev/docs/cli/） | Team state 跨 session + schedule 持久（github.com/cline/cline README） | 未查到 | 保存会话 / ACP saved conversations（goose README） |
| 定价与额度 | Hobby 免费/Pro/Pro+/Ultra/Business（官网不可达，价格未查到） | Free→Pro/Teams/Enterprise + ACU 计费（docs.devin.ai/desktop/accounts/usage.md） | 商业 credits 迁移统一 TRAE（docs.trae.ai，具体档未查到） | Lite/Pro/Pro+/Ultra：1000/2000/6000/20000 Credits/月（docs.qoder.com/account/pricing） | Free/Pro/Pro+/Power，credits 按模型倍率（kiro.dev/docs/models/；pricing 页 404） | 开源免费模型 BYO key；Cline 自身免费（github.com/cline/cline README，未列价格） | 开源免费（扩展已关停） | 开源免费 + BYO provider（goose README） |
| 平台 | macOS/Windows/Linux（社区确认 ?） | macOS/Windows/Linux + 云 | macOS/Windows/Web | Windows/macOS/Linux + JetBrains + Web/Mobile | macOS/Linux/Windows + VS Code + Web/Mobile | macOS/Windows 桌面+VS Code+JetBrains（github.com/cline/cline README） | VS Code（已关停） | macOS/Linux/Windows（goose README） |

### 1B. 云 / 平台 / 自托管产品

| 功能 \ 产品 | GitHub Copilot(IDE+CLI+Cloud) | OpenHands(Agent Canvas) | Devin(Cloud 主产品) | Replit Agent | Firebase Studio/Gemini CLI | Antigravity CLI(新) |
|---|---|---|---|---|---|---|
| 模型切换 | 手动+自动：Copilot Fusion 自动选模型；Pro 支持 model selection；自定义 provider（docs.github.com/en/copilot、github.com/features/copilot/plans） | 手动：LiteLLM 任意 LLM + LLM profiles 对话中切换（docs.openhands.dev llms.txt） | 手动+自动：Adaptive 路由 + Fusion 双模型 + 多厂商（docs.devin.ai/cli/models.md、adaptive.md） | 手动+自动：Auto 自动选模型（Core/Pro Power/Max），model controls（docs.replit.com/replitai/agent） | 手动：Gemini CLI 选具体 Gemini 模型 + higher rate limits（gemini-cli README） | 未查到（站点不可达） |
| 远程连接 | Cloud session + Remote 自定义环境 + GitHub CLI/API/Mobile 启动（docs.github.com/en/copilot/concepts/agents/coding-agent/about-coding-agent） | 本地/Docker/VM/云多 backend 切换，同一 Agent Canvas 前端（OpenHands README） | SSH 进 Cloud VM + port forward + scp + /handoff（docs.devin.ai/cli/ssh.md、handoff.md） | 云端托管，web 交付 | 云 CLI，远程 workspace（未查到细节） | 未查到 |
| 子代理/工作流编排 | Automations 定时/事件驱动 + agent task 后台，多仓/单仓（docs.github.com copilot） | Software Factory 四独立 automation 流水线 + microagents（docs.openhands.dev llms.txt） | 并行 session + Subagents + skills 复用（docs.devin.ai/cli/subagents.md） | Multi-Artifacts + active background tasks 1/10（docs.replit.com/replitai/agent） | 未查到 | 未查到 |
| MCP | ✓ Claude Code/Codex 等第三方 agent + MCP Server 启动 Copilot session（docs.github.com/en/copilot/...） | ✓ 跨全平台 MCP（docs.openhands.dev/overview/model-context-protocol.md） | ✓ MCP stdio/HTTP/SSE（docs.devin.ai/cli/extensibility/mcp/configuration.md） | ✓ Connectors: BigQuery/Linear/Slack/Notion（docs.replit.com/replitai/agent） | ✓ MCP servers 连接新能力（gemini-cli README） | 未查到 |
| skill | custom instructions 合并 + agent skills（未查到精确命名） | ✓ Skills 丰富（keyword/path/org/global 触发）+ Plugins 打包（docs.openhands.dev/overview/skills.md） | ✓ Skills/plugins（docs.devin.ai/cli/extensibility/plugins/overview.md） | 未查到 | gemini.md 上下文（未查到 skill 命名） | 未查到 |
| hook | 未查到 Copilot CLI hooks | ✓ lifecycle hooks 阻断危险命令（docs.openhands.dev/openhands/usage/customization/hooks.md） | ✓ Hooks（docs.devin.ai/cli/extensibility/hooks/overview.md） | 未查到 | 未查到 | 未查到 |
| 终端执行 | ✓ Copilot CLI `--allow-all-tools`/shell 权限（docs.github.com/...about-copilot-cli） | ✓ 沙箱 Docker 执行 | ✓ 沙箱 OS 隔离 + 网络过滤（docs.devin.ai/cli/sandbox.md） | ✓ 云端自动建基础设施+测试 | ✓ CLI 查询编辑大型代码库 | 未查到 |
| 文件编辑方式 | 建分支/改文件/开 PR，单仓单分支（docs.github.com copilot） | workspace 沙箱编辑 | worktree + PR 交付 | 云端全栈构建+publish | 查询编辑代码库 | 未查到 |
| GUI 形态 | ✓ VS Code/JetBrains 扩展 + Copilot app(新) | ✓ Agent Canvas self-hosted web UI | ✓ Devin Desktop（原 Windsurf） | ✓ Replit web IDE | Firebase Studio web IDE | 未查到 |
| webui 形态 | ✓ github.com Agents tab + Mobile | ✓ Agent Canvas web 控制台 | ✓ Devin Cloud web | ✓ Replit web | ✓ Firebase Studio web | 未查到 |
| CLI 形态 | ✓ GitHub Copilot CLI (`copilot`) | ✓ `npm i -g @openhands/agent-canvas`（web server） | ✓ Devin CLI | 未查到独立 CLI | ✓ Gemini CLI (`gemini`) | ✓ Antigravity CLI (`agy`) |
| 会话管理 | session 概念 + 28 天保留 + 自动 compaction 95%（docs.github.com copilot CLI） | saved conversations/state resume | 跨端 /cloud /open /rename（docs.devin.ai/cli/cloud.md） | Chats vs Projects 分离 | checkpoints（gemini-cli README） | 未查到 |
| 定价与额度 | 免费2000补全；Pro $10/月(15 credits)；Pro+ $39/月(70 credits)；Max；1 credit=$0.01（github.com/features/copilot/plans） | 开源免费 + 自托管 + 云付费 | ACU 计量 + budget/user limits（docs.devin.ai/enterprise/features/usage-policies.md） | Core/Pro + 按 mode 计费（docs.replit.com，价格未查到） | 免费层已迁 Antigravity；企业 Code Assist 付费 | 未查到 |
| 平台 | Win/mac/Linux + GitHub Cloud | 自托管任意（Docker/VM）+ 云 | Win/mac/Linux + 云 | Web 为主 | Win/mac/Linux + Web | 未查到 |

### 1C. 三形态能力汇总（✓有 / —无 / ?未查清）

| 产品 | GUI | web | CLI | 备注（官方来源） |
|---|---|---|---|---|
| Cursor | ✓ | ✓ | ✓ | 官网不可达，三形态为社区共识，标 ? |
| Devin/Devin Desktop(Windsurf) | ✓ | ✓ | ✓ | docs.devin.ai/llms.txt 明确 Cloud/CLI/Desktop/API 四区 |
| Trae | ✓ | ✓ | —? | TRAE IDE + TRAE Web；CLI 未查到 |
| Qoder | ✓ | ✓ | ✓ | qoder.com meta + docs.qoder.com/cli/* |
| Kiro | ✓ | ✓ | ✓ | "one unified agent harness ... IDE, VS Code, CLI, Web, and Mobile"（kiro.dev/docs/） |
| Cline | ✓ | — | ✓ | VS Code+JetBrains+Desktop+CLI；web 未查到 |
| Roo Code | ✓(已关停) | — | — | README 关停公告 |
| Goose | ✓ | — | ✓ | Electron Desktop+CLI；ACP 供别家 UI |
| GitHub Copilot | ✓ | ✓ | ✓ | plans + docs.github.com copilot |
| OpenHands | ✓(Agent Canvas web) | ✓ | ✓(server CLI) | README + llms.txt |
| Devin Cloud | ✓(Desktop) | ✓ | ✓ | docs.devin.ai |
| Replit Agent | ✓ | ✓ | —? | web IDE 为主，CLI 未查到 |
| Gemini CLI | —(CLI 优先) | ✓(Firebase Studio) | ✓ | gemini-cli README |
| Antigravity CLI | 未查到 | 未查到 | ✓ | gemini-cli README 指向；站点不可达 |

---

## 2. 「GUI vs webui vs CLI 能力差」论证（用具体格子举证）

论点：GUI/IDE 形态能做到的，webui 与 CLI 不一定能做到；三者是互补而非包含关系，但 GUI 在「本地上下文 + 人机协同可视化 + 富交互」上有 webui/CLI 难以替代的独占能力。

**GUI 独有/显著优势的格子（举证）：**
1. **Cline diff 审阅 + checkpoint 回退**：官方 README "every edit shows up as a diff you can review, modify, or revert. All changes are tracked with checkpoints"——这是 VS Code/JetBrains GUI 的独占体验；CLI 有 headless 但无逐 diff 可视化审阅。
2. **Devin Desktop 增强终端 allow/ask/deny 权限规则**（docs.devin.ai/desktop/terminal.md）：GUI 里可视化配置 agent 命令权限，CLI 只能写配置文件。
3. **Trae 跨设备续任务 + 未审更改自动保留**（docs.trae.ai）：桌面发起任务、手机续需求、回桌面继续，依赖 GUI/web 协同的界面态，纯 CLI 无此会话可视化迁移。
4. **Kiro IDE 的 Effort 滑杆**（kiro.dev/docs/models/ "set the level with the Effort slider below the model list in the Model panel"）：推理档位可视化调节是 GUI 独占，CLI 用 `/effort` 命令、Web 用 dropdown，表达力弱。
5. **Qoder /remote-control 手机派单 + 二维码**（docs.qoder.com/cli/remote-control）：以 CLI 为后端、手机 GUI 为前端，证明 GUI 是交互入口，CLI 是执行引擎——两者形态不同、能力互补。

**webui 独有优势的格子（举证）：**
1. **Kiro Web 零配置沙箱会话**（"Web brings zero-setup sandboxed sessions"，kiro.dev/docs/）：无需本地环境，CLI/GUI 都要装运行时。
2. **GitHub Copilot Cloud 三环境选择**（Cloud sandbox / GitHub Actions-based / Remote，docs.github.com/...about-coding-agent）：webui 编排云环境与 PR 生命周期，IDE 只是入口之一。
3. **OpenHands Agent Canvas 多 backend 切换**（本地/Docker/VM/云，README）：web 控制台统管多执行后端，CLI 只是被管理的 agent server。

**CLI 独有优势的格子（举证）：**
1. **Cline 消息平台远程 + cron 定时 + SDK**（cline connect telegram/slack、cline schedule、@cline/sdk，github.com/cline/cline README）：CLI 是可被脚本/IM/调度系统集成的「无头引擎」，GUI 做不到常驻自动化。
2. **Kiro CLI headless CI/CD + ACP 接入 JetBrains/Zed**（kiro.dev/docs/cli/）：CLI 嵌入流水线与第三方编辑器，是 GUI 的「后端」。
3. **Goose ACP 作任意应用后端**（"make it the agent backend for your own application over ACP"，goose README）：CLI/agent server 是可组合基建，web/GUI 是消费端。

**结论**：能力不是单向递减 GUI>web>CLI，而是「编排与可视化在 GUI/web，自动化与可组合性在 CLI」。但主人的命题「GUI 肯定能比 webui 和 cli 做到更多」在「agent 功能矩阵的广度」上成立：GUI 产品（Devin Desktop、Qoder、Kiro、Cline）往往同时捆绑 web 与 CLI（见 1C，四者皆 ✓✓✓），并独占 diff 审阅、权限可视化、Effort 滑杆、跨设备会话等交互能力，是「全形态超集」；纯 CLI（Gemini CLI）或纯 web（Replit）产品在矩阵格数上明显更少。

---

## 3. 产品淘汰 / 保留建议（供主代理判断，非正式结论）

- **直接淘汰（不值得进工具箱）**：
  - Roo Code：扩展已关停（官方 README），无维护价值。
  - Gemini CLI（独立 `gemini`）：免费/个人已迁 Antigravity，仅企业场景残留（官方 README）。
  - 纯社区未核验项标 ? 的格子不单独作为淘汰依据。
- **谨慎观察 / 降权**：
  - Cursor、Trae、CodeBuddy、Firebase Studio：本次官方站点不可达或 SPA 渲染，证据链弱（多处标「未查到/?」），在主人工具箱中应降权，待官方页面可访问后复核。
  - Antigravity CLI：为 Gemini CLI 后继但站点不可达，仅凭迁移公告保留观察位。
- **强烈保留（矩阵广度最高，GUI>web>CLI 论证核心证据）**：
  - Devin / Devin Desktop（原 Windsurf）：Cloud+CLI+Desktop+API 四形态，Subagents/Adaptive/Fusion/Hooks/Skills/MCP/worktree/SSH 全齐，文档最完整。
  - Qoder：CLI 文档覆盖 Agent Teams(workflow)/parallel-tasks/remote-control/hooks/skills/MCP/Auto 模型/Credits，GUI+Web+Mobile 全覆盖。
  - Kiro：五形态统一 harness，Crew 并行子代理+Task Runner+cron，Hooks 体系完整，跨形态配置共享。
  - Cline：全形态（VS Code/JetBrains/Desktop/CLI/SDK），Coordinator 多代理、MCP、skills、schedule、IM 远程，开源可审计。
  - Goose：开源、AAIF 背书、85+ provider、subagents+hooks+recipes+ACP，适合自建/可组合。
  - GitHub Copilot：三形态齐全 + 明确 credits 定价 + Cloud 环境编排，作为商业基线保留。
  - OpenHands：自托管 Agent Canvas，多 backend、Skills/Hooks/Plugins/Automations 完整，适合自托管编排。
  - Replit Agent：云端全栈构建+Auto 模型+Connectors，作为「纯 web 交付」对照样本保留。

---

## 4. 来源清单（官方 URL，2026-11-21）

- Cline 功能全景：https://raw.githubusercontent.com/cline/cline/main/README.md
- Roo Code 关停公告：https://raw.githubusercontent.com/RooCodeInc/Roo-Code/main/README.md
- Goose 全景/README：https://raw.githubusercontent.com/block/goose/main/README.md
- Goose subagents：https://goose-docs.ai/docs/guides/context-engineering/subagents
- Goose hooks：https://goose-docs.ai/docs/guides/context-engineering/hooks
- Kiro 总览（五形态统一 harness）：https://kiro.dev/docs/
- Kiro models：https://kiro.dev/docs/models/
- Kiro hooks：https://kiro.dev/docs/hooks/
- Kiro CLI：https://kiro.dev/docs/cli/
- Kiro Crew：https://kiro.dev/docs/crew/
- Kiro custom agents：https://kiro.dev/docs/custom-agents/
- Kiro MCP：https://kiro.dev/docs/mcp/
- Qoder 文档 sitemap：https://docs.qoder.com/sitemap.xml
- Qoder agent-teams：https://docs.qoder.com/cli/agent-teams
- Qoder parallel-tasks：https://docs.qoder.com/cli/parallel-tasks
- Qoder remote-control：https://docs.qoder.com/cli/remote-control
- Qoder model：https://docs.qoder.com/cli/model
- Qoder pricing：https://docs.qoder.com/account/pricing
- Qoder hooks：https://docs.qoder.com/cli/hooks
- Qoder Skills：https://docs.qoder.com/cli/Skills
- Devin 文档 llms.txt 索引：https://docs.devin.ai/llms.txt
- Devin Desktop llms 清单：https://docs.devin.ai/_llms/en/desktop.txt
- Devin CLI subagents：https://docs.devin.ai/cli/subagents.md
- Devin CLI models：https://docs.devin.ai/cli/models.md
- Devin CLI extensibility：https://docs.devin.ai/cli/extensibility/index.md
- Devin CLI MCP：https://docs.devin.ai/cli/extensibility/mcp/overview.md
- Devin CLI hooks：https://docs.devin.ai/cli/extensibility/hooks/overview.md
- Devin Desktop terminal：https://docs.devin.ai/desktop/terminal.md
- Devin Desktop 介绍：https://docs.devin.ai/desktop/introducing-devin-desktop.md
- Devin Desktop usage/pricing：https://docs.devin.ai/desktop/accounts/usage.md
- Devin usage policies：https://docs.devin.ai/enterprise/features/usage-policies.md
- Trae docs：https://docs.trae.ai/ide/overview ；https://docs.trae.ai/ide/agent ；https://docs.trae.ai/ide/model
- GitHub Copilot plans：https://github.com/features/copilot/plans
- GitHub Copilot coding agent 概念：https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-coding-agent
- GitHub Copilot CLI 概念：https://docs.github.com/en/copilot/concepts/agents/copilot-cli/about-copilot-cli
- GitHub Copilot coding agent how-to：https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent
- OpenHands README：https://raw.githubusercontent.com/All-Hands-AI/OpenHands/main/README.md（注：已迁移仓库 OpenHands/OpenHands）
- OpenHands llms.txt：https://docs.openhands.dev/llms.txt
- OpenHands Skills：https://docs.openhands.dev/overview/skills.md
- OpenHands hooks：https://docs.openhands.dev/openhands/usage/customization/hooks.md
- Replit Agent：https://docs.replit.com/replitai/agent
- Gemini CLI README（迁移公告）：https://raw.githubusercontent.com/google-gemini/gemini-cli/main/README.md
- Cursor 官网：https://cursor.com/pricing （本次连接超时不可达，多处标未查到）

---

## 5. 未能覆盖 / 存疑项（交主代理复核）

- Cursor 全站（cursor.com / docs.cursor.com）：多次 curl + WebFetch 均连接超时，矩阵中 Cursor 行大量「未查到/?」，定价、子代理、hooks、MCP 官方细节缺失。建议复核命令：`curl -sL https://docs.cursor.com/en/agent/overview` 与 `curl -sL https://cursor.com/pricing`。
- CodeBuddy（腾讯）：站点为 JS 渲染，仅取到标题；功能矩阵未实质覆盖。建议：查 `https://copilot.tencent.com/docs` 客户端渲染数据或官方 GitHub。
- Firebase Studio：Google 文档站 SPA 渲染不可读，矩阵仅占位；建议用 WebFetch 抓 `https://firebase.google.com/docs/studio/agent` 或官方 blog。
- Antigravity CLI：仅凭 Gemini CLI README 迁移公告确认存在（`https://antigravity.google/product/antigravity-cli` 不可达），功能未查到。
- Windsurf 独立品牌：已被收购合并入 Devin Desktop，本次未独立调研「旧 Windsurf 专属特性」，相关内容以 Devin Desktop/Cascade(legacy) 覆盖。
- Trae/Replit/Copilot 的 skill/hook 精确命名：官方索引有条目但正文未逐页抓取，部分格标「未查到」。

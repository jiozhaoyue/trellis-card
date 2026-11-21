# T3 Code 联网调研报告

- 调研日期：2026-11-21
- 调研方式：GitHub REST API（curl 直连）、官方站点 `t3.codes`、官方仓库 README 与 `docs/` 官方文档（raw.githubusercontent / contents API）
- 约束：禁止臆测。以下每条结论均附来源 URL + 访问日期 2026-11-21。
- 说明：搜索引擎（Google/Bing/DuckDuckGo）多次超时或重定向，未获得搜索引擎结果页；"候选确认"主要依靠 GitHub API 精确命中 + 官方一手文档。

---

## 1. 结论摘要（先给主代理）

**"T3 code" 确切指向一个真实产品：T3 Code（`pingdotgg/t3code`），置信度极高。** 它不是某个 agent 框架里的概念或编码术语，而是一个"开源编码 agent 控制面 / orchestrator（编排器）"，核心卖点正是"用一套界面控制/编排 Claude Code、Codex、OpenCode、Cursor、Grok 等其他 harness"，并且内置 BYOS（Bring Your Own Subscription，自带订阅）+ 额度池化（Usage → Limits）机制。这与主人"用 T3 code 控制其他 harness、怎么编排、怎么分配额度"的需求高度吻合。
来源：https://github.com/pingdotgg/t3code 、https://t3.codes/ （访问 2026-11-21）

---

## 2. 候选清单（名称 / 来源 URL / 置信度）

| 候选 | 来源 URL | 置信度 | 说明 |
|---|---|---|---|
| **T3 Code（pingdotgg/t3code）** — 开源编码 agent 控制面/编排器 | https://github.com/pingdotgg/t3code ; https://t3.codes | **极高（>99%）** | GitHub 搜索 `t3 code` 与 `t3code` 均第一名；68694 stars、11799 forks、MIT、TypeScript；描述"The best way to control Claude Code, Codex and more from any computer or phone"；README 自称"The open-source control plane for coding agents" |
| t3.stack 的 T3 / T3 Chat | https://t3.chat （未直接抓取验证） | 低 | 仅为周边关联：官方 FAQ 提到"Link T3 Chat account"提升 T3 Connect 可连接机器数上限；并非"控制其他 harness"的主体产品 |
| Deepusleepy/t3-tots | https://github.com/Deepusleepy/t3-tots | 低 | GitHub 命中，描述"Grok Bot companion for T3 Code"，是 T3 Code 的第三方配套，非主体 |
| ryanrhughes/t3code-wow | https://github.com/ryanrhughes/t3code-wow | 低 | 第三方插件（在 WoW 里看/跑 T3 Code agent threads），非主体 |
| maria-rcks/t1code | https://github.com/maria-rcks/t1code | 低 | 第三方衍生，描述"T3Code, but in your terminal"，非主体 |
| chhoumann/t3-pstack | https://github.com/chhoumann/t3-pstack | 低 | 第三方 pstack，通过 T3 的 orchestration 分发任务到 Claude/GPT/Grok，非主体 |

> 否定说明：GitHub API `q=t3+code` 返回 total_count 2033、`q=t3code` 返回 total_count 712，逐条查看第一页（per_page=10）后，唯一以"控制/编排其他 harness"为核心定位的产品就是 `pingdotgg/t3code`。其余同名/近名仓库均为其生态衍生或无关项目。搜索式：`https://api.github.com/search/repositories?q=t3+code&per_page=10` 与 `...q=t3code&per_page=10`（访问 2026-11-21）。

---

## 3. 最可能产品的详细信息（pingdotgg/t3code）

来源：https://api.github.com/repos/pingdotgg/t3code 、https://raw.githubusercontent.com/pingdotgg/t3code/main/README.md 、https://t3.codes/ （访问 2026-11-21）

- **定位**："The open-source control plane for coding agents."（开源编码 agent 控制面）；官网称 "Orchestrate Claude Code, Codex, Antigravity, OpenCode, Cursor, and Grok from one surface."
- **仓库元数据**：full_name `pingdotgg/t3code`；homepage `https://t3.codes`；68694 stars / 11799 forks；语言 TypeScript；许可证 MIT；默认分支 `main`；created_at 2026-02-08；updated_at 2026-11-21；topics 含 `agent-orchestration`, `agents`, `claude-code` 等。
- **它做什么（README 原文要点）**："T3 Code runs the coding agents on your machine and gives them one fast interface. Start a thread at your desk, then approve the next step from your phone." 即 agent 跑在你自己的机器上，T3 提供一个统一界面；一个 server + web/desktop/iOS/Android 多端看同一批 threads；支持远程（LAN/Tailscale/T3 Connect）；每个 thread 可用独立 git worktree，一键 review diff、commit、push、开 PR。
- **安装方式**：
  - 桌面：macOS/Windows/Linux 下载；`brew install --cask t3-code`；`winget install T3Tools.T3Code`；`scoop install extras/t3code`；`yay -S t3code-bin`；Nix； Debian/Ubuntu .deb。
  - CLI：安装后得到 `t3` 命令（`t3` 启动 server 并打开 web app）：`curl -fsSL https://t3.codes/install.sh | sh`；Windows PowerShell `irm https://t3.codes/install.ps1 | iex`；免安装试用 `npx t3@latest`。
  - 前置：需至少一个已安装并登录的 agent，例如 `claude auth login` 或 `codex login`。
  - 源码构建：`gh repo fork pingdotgg/t3code --clone` → `vp install` → `vp run dev`（本地 http://localhost:4001）。
- **支持的 agent/harness（README 原文）**："It works with Claude Code, Codex, Cursor, OpenCode, Grok Build, Antigravity, Kiro, Pi, Muse Code, fx, and any ACP agent. If an agent is set up on your computer, T3 Code can control it." —— 直接覆盖主人关心的 claude / codex / opencode，并可通过 ACP（Agent Client Protocol）扩展任意 ACP agent。

---

## 4. 编排机制摘录（怎么编排其他 harness）

来源：https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/orchestration-v2/README.md 、https://api.github.com/repos/pingdotgg/t3code/contents/docs/orchestration-v2/orchestrator-mcp-server.md 、https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/internals/overview.md （访问 2026-11-21）

- **统一抽象**："Orchestration works with normalized commands and events, so adding a provider should not require branches throughout the domain or clients."（通过归一化命令/事件编排，provider 行为藏在 adapter 后，新增 agent 不必改全局代码）— docs/internals/overview.md
- **V2 编排模型**（orchestration-v2/README.md）：把 "model root turns, subagents, tools, approvals, plans, and checkpoints as one execution graph"；支持 "forking from normal threads and completed subagent/provider threads"、"changing providers between runs as a first-class context handoff"、"forks, provider handoffs, merge-back, and subagents through shared thread lineage and context transfer primitives"。
- **subagent / 多 agent 并行证据**：
  - 执行图含 `subagent ExecutionNode`；"Subagent child `turn/completed` events can occur before the parent/root turn completes."（子 agent 可与父 turn 并发/先完成）— orchestration-v2/README.md
  - 每个 thread 可工作于独立 worktree；"subagents, forks and reused worktrees share a path" — docs/internals/overview.md。README 也有"让 Claude 把任务交给 Codex（Let Claude hand a task to Codex）"、"每 thread 独立分支"。
  - 推断（标注）：从上述执行图 + 子线程机制可推断支持多 agent 并行/委派；但官方文档未给出"同时并发 N 个 agent"的明确数字上限，此处为推断，非确证。
- **对外暴露的编排工具（orchestrator MCP server）**：T3 通过自带的 MCP 端点（`http://127.0.0.1:<server-port>/mcp`，server key `t3-code`）让 provider agent 自身能：
  - "create an app-owned sub-agent on any supported provider instance"；
  - "wait for or poll the sub-agent's durable result"；
  - "cancel an active delegated task"；
  - "create one or more ordinary top-level T3 threads"、"list a project's threads... send or steer follow-up messages"、"wait for or interrupt ordinary thread runs"、"schedule recurring work"。
  - 关键限定："These are T3 orchestration operations, not provider-native sub-agent APIs. Delegated tasks always create a T3 child thread and run. The child receives only the supplied task prompt, plus an optional role instruction... Parent conversation history is not copied into the child."
  - 委派工具名为 `delegate_task`（来自 docs/user/outside-agents.md 与 orchestrator-mcp-server.md）。
  - 各 harness 注入方式：Codex 通过 thread config 注入 MCP server（`t3-code` 与 `t3-code-direct`，后者专供 `t3_thread_wait` / `delegate_task`）；Claude 通过 Agent SDK `mcpServers` + `allowedTools: ["mcp__t3-code__*"]`；Cursor 通过 `@cursor/sdk`；Grok/ACP 通过 ACP `mcpServers` 字段。ACP 无原生 subagent/steering，故用 T3 自有 child thread + cancel-and-restart 降级实现 —— 这些是编排器策略，非 provider 专有能力。
- **外部 agent 反向接入**：T3 也可用 MCP 被外部 agent 控制——"Agents that T3 Code did not start can work with an environment through its MCP... Codex in your own terminal, ChatGPT, and bots that support MCP"，MCP URL `https://<environment-address>/mcp`（docs/user/outside-agents.md）。

---

## 5. 额度 / billing / 配额机制摘录

来源：https://raw.githubusercontent.com/pingdotgg/t3code/main/README.md 、https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/usage.md 、https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/faq.md （访问 2026-11-21）

- **BYOS，不转售 token**（README 及官网）："**Your subscriptions.** T3 Code does not resell tokens. It drives the agents you are already signed in to."；官网 "Bring your own sub"、"No keys resold. No quota caps. Switch models mid-thread."；FAQ："There's no way to pay us to use T3 Code. You bring your own sub. It is free and open source (MIT). You still pay your provider like you already do. T3 Connect is free too, for now."
- **T3 Connect 机器数配额**（FAQ）：默认"Every account can connect up to 3 machines running T3 Code"（手机/浏览器不计数）；"Link your T3 Chat account and T3 Connect raises your limit: up to 10 machines with T3 Chat Pro, or 100 with Premier... The free T3 Chat plan keeps the normal limit of 3."——这是 T3 自身唯一的"额度/配额"式限制，且可用 T3 Chat 账号提升。
- **多订阅池化（关键，对应"额度分配"）**（docs/user/usage.md → "Track subscription limits"）：
  - "**Usage → Limits** pools every subscription account it can see per provider, so with several Codex or Claude accounts across your enabled environments and hubs you read one number per window rather than a list." 每窗口卡片按账号分段显示剩余池子；账号按"next 5-hour refill"排序（最近先补的在前）。
  - "The same account signed in on more than one environment, or reported by a hub as well, counts once."（同一账号跨环境去重）
  - 覆盖 5 小时窗口与每周配额（weekly quota）：每周额度耗尽的账号其 session 贡献显示 0% left；补满取决于 reset times。
  - 多订阅池化实践（FAQ）："For a bigger pool, manage them outside T3 Code with a self-hosted proxy like CLIProxyAPI... I use 6 Claude subs and 3 Codex subs... After you set up a hub, T3 Code can show its pooled limits under Usage."——即额度池由 T3 展示/聚合，多账号池化本身可通过 CLIProxyAPI hub 在 T3 外部管理，T3 能读取该 hub 的合并额度。
  - **Usage 面板**：聚合 Codex/Claude Code/Grok Build/OpenCode/Antigravity/Pi/Muse Code/Cursor 历史，显示 token 用量、缓存节省、模型拆分、估算 API 等价成本；"These estimates are not your subscription bill."；服务器默认保留扫描历史 92 天（`usageHistoryRetentionDays` 可设 365 或 `"unlimited"`）。
  - Claude 5h 消耗说明（FAQ）："T3 Code drives Claude through Anthropic's Agent SDK... Since v0.1.7, Claude in T3 Code drains your 5h limit at the same rate as Claude Code."
  - API key / OpenRouter 也可：FAQ "Add another provider instance in Settings and give it its own keys and endpoint... Your subscription setup stays untouched."

---

## 6. 「与其他 harness 关系」证据汇总

- T3 Code 是**上层编排器/控制面**，被它控制的是各编码 agent（harness）；它自身不卖模型/token，复用用户已登录的订阅。来源 README + 官网 + FAQ（访问 2026-11-21）。
- 支持清单（README 原文）："Claude Code, Codex, Cursor, OpenCode, Grok Build, Antigravity, Kiro, Pi, Muse Code, fx, and any ACP agent." 官网标题强调 "Orchestrate Claude Code, Codex, Antigravity, OpenCode, Cursor, and Grok from one surface."
- 控制器官方式：通过 provider adapter（Claude Agent SDK、Codex CLI、Cursor SDK、ACP 等）实际启动/驱动 agent；V2 中把 T3 的 MCP server 注入每个 provider session，使 agent 能调用 `delegate_task` 创建子线程、编排其它 agent。来源 docs/orchestration-v2/orchestrator-mcp-server.md（访问 2026-11-21）。
- 反向：外部 agent（含你自己的终端 Codex、ChatGPT、MCP bot）也可通过 T3 环境的 `/mcp` 端点操作 T3。来源 docs/user/outside-agents.md（访问 2026-11-21）。
- 转发/脱敏：代码与 prompt 从本机直连 provider（Anthropic/OpenAI 等），不经 T3；T3 Connect 用 Cloudflare tunnel（`cloudflared`）只建立链路，不代理 HTTP/WS 会话；仅上报基础产品使用事件（provider、model、token 总量），可设 `T3CODE_TELEMETRY_ENABLED=false` 关闭。来源 FAQ（访问 2026-11-21）。

---

## 7. 待核验 / 覆盖缺口（诚实声明）

- 搜索引擎结果页未取到（Google 连接超时、Bing 302 到 cn.bing.com 后抽取为空、DuckDuckGo ECONNRESET），因此"是否存在其他同名但非 GitHub 的产品"未能通过通用搜索穷尽；候选确认依赖 GitHub API 精确命中 + 官方一手文档。
- 未实际安装运行 T3 Code（只读环境、无授权写操作），CLI 实际行为、额度面板 UI 表现无法验证。建议主代理验证命令（如需）：`npx t3@latest` 或 `curl -fsSL https://t3.codes/install.sh | sh` 后运行 `t3`。
- "同时并行 N 个 agent"的确切数字上限：官方文档未给出明确数值，报告中已标注为推断。
- FAQ 中引用的外部视频/gist（6 个 Claude + 3 个 Codex 订阅池化）为作者个人实践，非产品保证。

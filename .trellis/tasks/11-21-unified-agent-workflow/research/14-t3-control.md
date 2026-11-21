# T3 Code 无反代操控多 Agent 与额度分配调研（14-t3-control）

> 调研角色：T3 操控研究员（后台只读探查）。所有结论均给出本机绝对路径或文档 URL 出处；密钥/token 一律脱敏（仅展示结构、键名、前 8 字符 + 已脱敏），未读取任何 secret 值。未修改、删除任何被盘点文件。
>
> 目标：查清 `pingdotgg/t3code` 如何在不走反向代理（现状 8317 / 15721）的前提下操控各 agent 并分配额度。

---

## 0. 三问速答（结论先行）

| 问题 | 结论 | 核心出处 |
| --- | --- | --- |
| ① 各 agent 怎么接进 T3？能否各自直连自己的订阅/ key 而不经反代？ | **能**。T3 的接入单位是「provider instance」= driver + 独立凭据 + 独立环境变量；每个 instance 可单独设置 API key 与 custom base URL。Claude 用 `CLAUDE_CONFIG_DIR`、Codex 用 `CODEX_HOME`/shadow home、OpenCode 用 Server URL、ACP agent 自带登录。反代只是当前人为填在 endpoint 字段里的值，不是 T3 的强制架构。 | `https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/install.md` 第 241-243 行；`docs/user/providers-claude.md`；本机 `C:\Users\caocaobi\.t3\caches\claudeAgent.json`、`codex.json`、`antigravity.json` |
| ② Usage→Limits 是只读池化看板还是能按 agent 分配额度？ | **只读池化看板**。它把各 provider/hub 上报的订阅账号按窗口合并成一个剩余额度数字 + 每账号分段，只展示与刷新，没有按 agent 切分/调度额度的配置项。 | `docs/user/usage.md` 第 118-200 行；本机 `C:\Users\caocaobi\.t3\userdata\client-settings.json`（`loadBalancingEnabled: false`） |
| ③ opencodego 这类第三方 provider 能否直接配给多个 agent 共用？ | **能复用同一份后端，但不是 T3 内置 provider 类型**。做法是把 opencodego 的 OpenAI/Anthropic 兼容 base URL + key 分别填进多个 instance 的 endpoint/环境变量（本机 claudeAgent 与 codex 同时指向 `http://127.0.0.1:15721` 就是实证）。T3 没有「opencodego」这种内建 provider，也没有内置额度池/轮询（负载均衡当前关闭）。Antigravity 绑定 Google OAuth、不读自定义 base URL，无法原生改指 opencodego。 | `docs/user/install.md` 第 241-243 行；`docs/user/providers-opencode.md`；`docs/user/providers-acp.md`；本机 `settings.json` 的 `providerInstances` |

---

## 1. 探测范围与方法（实际执行的命令与结果）

### 1.1 联网通道

- `WebFetch https://t3.codes`、`WebFetch https://raw.githubusercontent.com/pingdotgg/t3code/main/README.md`：两次均返回「extraction model returned no text」，判定该通道不可用，改用 `curl`（见下）。
- `curl -sL --max-time 8 https://t3.codes`：取得首页 HTML。`<title>T3 Code | The open-source control plane for coding agents</title>`；`og:description` = "T3 Code. The open-source control plane for coding agents."；`og:image:alt` 列出支持 "Claude Code, Codex, Cursor, OpenCode, Grok and Antigravity"；JSON-LD 中 `publisher.sameAs` 含 `https://github.com/pingdotgg/t3code`，`license` = MIT，`price` = 0。
- `curl -sL --max-time 8 https://api.github.com/repos/pingdotgg/t3code`：`full_name: pingdotgg/t3code`，`default_branch: main`，`description: "The best way to control Claude Code, Codex and more from any computer or phone"`。
- `curl -sL --max-time 8 https://api.github.com/repos/pingdotgg/t3code/contents/docs`：`docs/README.md`、`docs/internals/`、`docs/operations/`、`docs/orchestration-v2/`、`docs/user/`。
- `curl -sL --max-time 8 https://t3.codes/sitemap.xml`：站点页面只有 `/download`、`/legal`、`/privacy-policy`、`/security-policy`、`/terms-of-service` 及各语言首页；**官网没有独立文档页，文档全在 GitHub 仓库 `docs/` 下**（`docs/README.md` 是文档索引）。
- `curl -sL --max-time 4 https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/README.md`：取得完整文档索引，据此逐个 raw 抓取下列页面（均成功）：
  `docs/user/usage.md`、`docs/user/install.md`、`docs/user/providers-claude.md`、`docs/user/providers-codex.md`、`docs/user/providers-opencode.md`、`docs/user/providers-acp.md`、`docs/user/outside-agents.md`、`docs/internals/providers.md`、`docs/internals/adding-a-provider.md`、`docs/internals/t3-connect.md`。
- `curl .../contents/docs/user`：返回 `API rate limit exceeded for 223.167.175.38`（GitHub 匿名 API 限流），因此子目录清单改从 `docs/README.md` 索引获取。

### 1.2 本机通道（全部只读）

执行过的探测命令（Git Bash / Python `-I`，单条均远低于 10 秒）：

1. `ls -la "/c/Users/caocaobi/AppData/Local/Programs/T3 Code/"` → `No such file or directory`（**任务给出的带空格路径不存在**）。
2. `ls -la "/c/Users/caocaobi/AppData/Local/Programs/"` → 发现实际安装目录 **`t3code`（小写、无空格）**。
3. 逐路径 `[ -e ... ]` 探测 `~/.t3-code`、`~/.t3code`、`~/.t3`、`~/AppData/Roaming/T3 Code`、`~/AppData/Roaming/t3-code`、`~/AppData/Roaming/T3Code`、`~/AppData/Local/T3 Code` → **仅 `C:\Users\caocaobi\.t3` 命中**，其余均 NOT FOUND（完整清单见第 7 节）。
4. `find C:\Users\caocaobi\.t3 -maxdepth 2 -type d/-type f`：得到目录与文件清单（见第 2 节）。
5. 三段脱敏 Python 只读脚本：`json.load` 提取各 `caches/*.json` 与 `userdata/*.json` 的**键名与结构**（值按密钥规则 mask）；`sqlite3.connect("file:...?mode=ro&immutable=1",uri=True)` 仅执行 `select name from sqlite_master where type='table'`，**未读任何表内容**。

---

## 2. 本机证据：T3 Code 的目录、注册与配置结构

### 2.1 安装目录（实测）

`C:\Users\caocaobi\AppData\Local\Programs\t3code\`

- `T3 Code (Beta).exe`（约 245 MB）、`Uninstall T3 Code (Beta).exe`
- `resources\app.asar`（20.6 MB）、`resources\server.asar`（266 MB）、`resources\app.asar.unpacked\`、`resources\server.asar.unpacked\`、`resources\node_modules\`
- `resources\server.asar.unpacked\node_modules\` 含 `@napi-rs/keyring-win32-x64-msvc`、`node-pty`、`@koromix/koffi-win32-x64` 等（说明凭据走 OS keyring、终端走 node-pty）。
- **未解包** app.asar / server.asar：任务仅授权 agy asar 解包到 `tmp-agy`，未授权解包 T3 的 asar；内部实现仅以官方 `docs/internals/` 为依据。

### 2.2 数据目录（实测）

`C:\Users\caocaobi\.t3\`（`HOME` 实测 `/c/Users/caocaobi`）

```
bin/t3.cmd
usage-host-id
caches/  acp-auth-*.json(2 个), acpRegistry_codebuddy_code.json, acpRegistry_glm_agent.json,
         antigravity.json, claudeAgent.json, codex.json, cursor.json, fx.json, grok.json,
         kiro.json, muse.json, opencode.json, pi.json
caches/acp-registry/registry.json, package-installs/{codebuddy-code,glm-acp-agent}-*.json
tools/codebuddy-code/2.185.0/, tools/glm-acp-agent/1.17.1/
userdata/settings.json, client-settings.json, model-manifest.json, server-runtime.json,
         shell-environment-cache.json, keybindings.json, desktop-settings.json 等
userdata/providers/antigravity/<sha256>/  (.t3-rule-copies.json, antigravity-acp, config, GEMINI.md)
userdata/secrets/*.bin  (asset-access-signing-key, cloud-relay-*, server-signing-key, mcp-oauth-* 等；仅列文件名)
userdata/statev2.sqlite, server-owner.sqlite, server-owner.sqlite-journal
worktrees/, userdata/logs/, userdata/clerk/, userdata/themes/, userdata/attachments/,
userdata/server-browser/, userdata/antigravity-tmp/
```

### 2.3 agent 注册方式：`providerInstances`（`C:\Users\caocaobi\.t3\userdata\settings.json`）

实测 `settings.json` 顶层含 `projectSettingsFolded`、`idleCompaction: "onReturn"`、`providerInstances`，其中 `providerInstances` 的**键名与结构**（脱敏后）为：

| instance 键 | driver | enabled | 附加 config |
| --- | --- | --- | --- |
| `antigravity` | `antigravity` | true | — |
| `pi` | `pi` | true | — |
| `acpRegistry_glm_agent` | `acpRegistry` | true | `agentId: glm-acp-agent`, `distribution: auto`, `registryIconUrl: https://cdn.agentclientprotocol.com/.../glm-acp-agent.svg` |
| `opencode` | `opencode` | true | — |
| `acpRegistry_codebuddy_code` | `acpRegistry` | true | `agentId: codebuddy-code`, `distribution: auto`, `registryIconUrl: https://cdn.agentclientprotocol.com/.../codebuddy-code.svg` |

**结论**：T3 的"agent 列表"就是 `providerInstances` 字典——每条目 = 一个 driver + 一份独立配置；同 driver 可开多个 instance（官方 `docs/internals/providers.md`：「Route work by instance, so two accounts using the same driver do not share mutable session or catalog state.」「Session state, catalogs, and credentials belong to a provider instance, not the driver.」）。

### 2.4 认证与 endpoint（关键实证，`caches/*.json`，值已脱敏）

| 文件 | auth.type | auth.label | auth.endpoint | groupKey | status | configurableProviders |
| --- | --- | --- | --- | --- | --- | --- |
| `claudeAgent.json` | `customEndpoint` | Custom API endpoint | **`http://127.0.0.1:15721`** | `claude:home:C:\Users\caocaobi\.claude` | ready | 无该字段 |
| `codex.json` | `apiKey` | OpenAI API Key | **`http://127.0.0.1:15721`** | `codex:home:C:\Users\caocaobi\.codex` | ready | 无该字段 |
| `antigravity.json` | `oauth-personal` | Google account | **无 endpoint 字段** | `antigravity:instance:antigravity` | ready | 无该字段 |
| `acpRegistry_glm_agent.json` | — | authenticated | — | `acpRegistry:instance:acpRegistry_glm_agent` | ready | **false** |
| `acpRegistry_codebuddy_code.json` | — | authenticated | — | `acpRegistry:instance:acpRegistry_codebuddy_code` | ready | **false** |
| `cursor.json` / `fx.json` / `grok.json` / `kiro.json` / `muse.json` | unknown | — | — | 各自 `*:instance:*` | disabled | 无 |
| `opencode.json` | unknown | — | — | `opencode:instance:opencode` | **error** | 无 |

同结构还包含 `usageLimits{checkedAt, windows[], unavailable{reason,message}}`、`models[]`（含 `slug/name/isDefault/capabilities`）、`slashCommands[]`、`skills[]`、`nativeSessions{canList,canLoad,canResume,canDelete}`、`versionAdvisory`、`compatibilityAdvisory` 等字段。

**直接结论**：
- 现状的 15721 反代确实写在 Claude/Codex 两个 instance 的 `auth.endpoint` 字段里——它是**可改的 instance 级配置**，不是 T3 硬编码。
- Antigravity 走 `oauth-personal`（Google 账号）且**没有 endpoint 字段**，即已在"直连且不走反代"状态——证明 T3 原生支持每 agent 自己的认证方式共存。
- 两个 ACP agent 的 `configurableProviders: false`，凭据由 agent 自己管理（`docs/user/providers-acp.md` 原文：「Browser and terminal sign-in leave credentials in the agent's own store.」）。

### 2.5 其他关键结构

- `C:\Users\caocaobi\.t3\userdata\model-manifest.json`：`manifest.compatibility[]`（按 driver 给版本兼容区间，如 codex `>=0.156.0 supported`、claudeAgent `>=2.1.280 supported`、opencode `>=1.14.19 <2.0.0 supported`）；`manifest.providers` 下 `codex`/`claudeAgent`/`antigravity` 各有 `profiles{}` + `models[]`，模型带 `adapter: {codex: {...}}` 或 `adapter: {claudeCode: {...}}`。当前模型清单：`codex: gpt-6-astra/gpt-6.1-sol/gpt-6-luna/...`；`claudeAgent: claude-fable-5-2/claude-opus-5-5/...`；`antigravity: gemini-4-carbon/gemini-4-argon/gemini-3.8-flash/...`（与主人背景中的 gemini-3.8-flash 吻合，但**具体额度数字不在 T3 配置里**）。
- `C:\Users\caocaobi\.t3\userdata\client-settings.json`：`loadBalancingEnabled: false`、`loadBalancingWeights: {}`（负载均衡默认关闭）；`providerModelPreferences`、`favorites` 等。
- `C:\Users\caocaobi\.t3\caches\acp-registry\registry.json`：`version: 1.0.0`，`agents[]` 含 `agoragentic-acp`、`amp-acp`、`antigravity-acp` 等，条目结构 `id/name/version/description/repository/website/license/distribution{npx|binary}/icon`，`extensions[]`。
- `C:\Users\caocaobi\.t3\userdata\statev2.sqlite`（只读列表名）含 `orchestration_v2_projection_subagents`、`orchestration_v2_thread_launch_workflows`、`orchestration_v2_projection_provider_sessions`、`orchestration_v2_projection_provider_turns`、`provider_session_runtime`、`scheduled_tasks` 等——说明委派/子代理/调度有持久化支撑，但没有"额度配额表"。
- `C:\Users\caocaobi\.t3\userdata\server-runtime.json`：`host`、`port`、`origin`、`serverVersion`、`ownerId` 等（值未展示）。

---

## 3. 官方文档证据（逐条带 URL）

### 3.1 每个 agent 独立配置凭据 / base URL —— 免反代直连的依据

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/install.md`（第 191-249 行）：

> "Open **Settings → Providers** in the web or desktop app, select the environment, and enable the provider you want. Installation, login, and configuration belong to that environment's machine..."
> Provider 表：Codex（Connect with ChatGPT 或 `codex login`）、Claude（`claude auth login`）、Cursor、Grok Build、Kiro、OpenCode（`opencode auth login`）、Antigravity（Google 登录）、Pi、Muse Code、fx。
> 第 241-243 行：**"Add another provider instance for a separate account or configuration. Each instance can have its own environment variables, such as API keys or a custom base URL. Mark secret values as sensitive; after saving, T3 Code does not display their original values."**

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/providers-claude.md`：

> "T3 Code uses Claude Code's login and configuration."
> "Use a separate Claude config directory for each account."（`CLAUDE_CONFIG_DIR=~/.claude_personal claude auth login`）
> "For presets that differ only in API keys or endpoints, use the instance's **Environment variables**. Variable assignments do not belong in **Launch arguments**."
> "On a remote connection, T3 Code uses the Claude configuration on the connected server."

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/providers-codex.md`：

> "Use your ChatGPT plan or an existing Codex CLI login to code in T3 Code."
> "Use an existing Codex login ... Run `codex login` on the environment's machine."
> "Connecting accounts through T3 Code leaves your CLI login unchanged."
> 多账号：`CODEX_HOME=~/.codex_personal codex login` + shadow home 共享 `~/.codex` sessions；或使用独立 `CODEX_HOME` 完全隔离。

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/providers-opencode.md`：

> "Leave **Server URL** empty to let T3 Code start OpenCode locally. A password in provider settings applies to both that server and T3 Code's connection."
> "To use an existing OpenCode server, set **Server URL** and its password in provider settings."
> "You can also add your Go API key as `OPENCODE_API_KEY` in the OpenCode instance's **Environment variables**"（该表述见于 usage.md）。
> OpenCode 1.x/2.x 自动识别，2.0.18+ 支持；T3 要求 1.14.19+。

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/providers-acp.md`：

> "Registry agents bring their own models, tools, and sign-in, while T3 Code provides projects, threads, checkpoints, and task delegation."
> "**Add a local command**: ... For DeepSeek Harness, use `dsh` with arguments `--profile` and `acp`."
> "Environment overrides apply to the command; **credentials and skills remain managed by the installed agent or its wrapper**."
> "Agents that use API keys through environment variables still take those keys in the instance's environment settings."
> "ACP does not describe account isolation, so adding another instance does not guarantee a separate account; use the agent's own configuration to isolate accounts when supported."

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/internals/providers.md`：

> "Route work by instance, so two accounts using the same driver do not share mutable session or catalog state."
> "Session state, catalogs, and credentials belong to a provider instance, not the driver. Remove ambient credentials the instance did not configure, so two instances cannot silently share an account or billing."
> Antigravity："separates account profiles per instance ... The launch environment removes ambient Google credentials, so an instance cannot silently use another account or billing project."

### 3.2 Usage→Limits 是只读池化看板

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/usage.md`（第 118-200 行「## Track subscription limits」）：

> 第 120 行：**"**Usage → Limits** pools every subscription account it can see per provider, so with several Codex or Claude accounts across your enabled environments and hubs you read one number per window rather than a list. Each window card shows how much of the pool is left and a bar with one segment per account..."**
> "The same account signed in on more than one environment, or reported by a hub as well, counts once."
> "Opening Limits checks the selected connected environments automatically. Each client waits at least five minutes between automatic checks..."
> "Pick `/usage-limits` ... It uses the same snapshot as **Usage → Limits**, so **it does not run the agent or refresh anything**."
> "OpenCode Go reports its session, weekly, and monthly allowance when OpenCode runs locally ... T3 cannot report limits for external OpenCode servers because their credentials belong to the remote server. You can also add your Go API key as `OPENCODE_API_KEY` in the OpenCode instance's **Environment variables**..."
> "Grok reports the remaining subscription allowance ... **Explicit `XAI_API_KEY` connections and custom authentication or endpoint configurations do not report subscription limits.**"
> "**API-key accounts may not report subscription limits. This also applies to Claude connections using a proxy through `ANTHROPIC_AUTH_TOKEN`.**"
> "## Connect a CLIProxyAPI hub ... enter its URL and management key. The hub's Codex, Claude, xAI (shown as Grok) and Antigravity accounts appear under **Usage → Limits** ... **This connection supplies usage information; configure the provider separately to send agent requests through the hub. A thread uses the hub's limits and reset times only when its provider's endpoint has the same address as the hub, for example `http://127.0.0.1:8317` for both.**"

**要点**：Limits 只有"读、刷新、按环境过滤、显示"语义；没有任何"给某 agent 分配 X token/额度"的设置。CLIProxyAPI hub 被明确限定为"usage information"，且要让限额在 thread 生效要求 **provider endpoint 与 hub 同地址（8317）**——这恰好解释了现状 8317 反代的由来：它是为了让 Limits 看板读到池化额度，而不是 T3 要求 agent 流量必须经它。

### 3.3 T3 Connect 不是 agent 反代

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/internals/t3-connect.md`：

> "T3 Connect uses Clerk for cloud identity. The relay manages environment links, credentials for reaching environments, and managed tunnel allocations. After bootstrap, clients send application traffic through the environment's tunnel hostname; **the relay Worker does not proxy their HTTP or WebSocket sessions**."
> "Managed tunnels expose only this server's own loopback HTTP origin."

即 T3 Connect 是"远程访问/设备认证层"，relay 不代理 agent 的 HTTP/WS；与"给 agent 配 provider"是两个层面。本机 `userdata/secrets/` 里的 `cloud-relay-*.bin`、`cloud-link-ed25519-key-pair.bin` 属这一层。

### 3.4 外部 agent 与委派

`https://raw.githubusercontent.com/pingdotgg/t3code/main/docs/user/outside-agents.md`：

> "Agents that T3 Code did not start can work with an environment through its MCP server ... Each agent signs in once, and you choose what it may do."（Read only / Supervised / Full access）
> "Copy MCP URL ... `https://<environment-address>/mcp`"
> "Some tools only work for an agent running inside a T3 thread ... subagents, secret requests, rendered HTML ... calling one returns an error saying it needs an agent running inside T3 Code."
> "To hand off work, start a thread with `t3_thread_launch`, then follow it with `t3_thread_wait` or `t3_thread_read`, instead of `create_threads` or **`delegate_task`**."
> Claude/Codex 接入示例：`claude mcp add --transport http t3 https://<environment-address>/mcp`；`codex mcp add t3 --url https://<environment-address>/mcp`。

`docs/README.md` 无独立的 `delegate_task` / 额度分配文档页；`delegate_task` 仅作为"thread 内 agent 才可用的 MCP 工具"被提及。

---

## 4. 三问详答

### 问题① 各 agent 怎么接进 T3？能否各自直连自己的订阅或 key 而不经反代？

**能，且这是 T3 的默认设计。** 接法是三层：

1. **内建 driver agent**（Codex / Claude / OpenCode / Antigravity / Cursor / Grok / Kiro / Pi / Muse / fx）：在 `Settings → Providers` 里为每个账号建一个 **provider instance**。安装与登录发生在"运行 T3 server 的那台机器"上：Claude `claude auth login`、Codex `codex login` 或 ChatGPT 连接、OpenCode `opencode auth login`、Antigravity 在设置里用 Google 登录（`docs/user/install.md:191-210`）。
2. **凭据注入方式**：每个 instance 有独立的 Environment variables（可填 API key、custom base URL），敏感值保存后不回显（`install.md:241-243`）；Claude 还可用 `CLAUDE_CONFIG_DIR` 分账号（`providers-claude.md`），Codex 用 `CODEX_HOME` + shadow home（`providers-codex.md`）。
3. **ACP agent**（含本机已装的 GLM Agent、Codebuddy Code，以及 DeepSeek Harness `dsh --profile acp`）：从 ACP Registry 添加或添加 Local ACP command；"bring their own models, tools, and sign-in"，凭据留在 agent 自己的 store，T3 只注入项目/线程/检查点/委派（`providers-acp.md`）。

**免反代的可行性实证（本机）**：`antigravity.json` 的 `auth.type = oauth-personal` 且无 `endpoint` 字段——它已经直连 Google 账号；`claudeAgent.json`/`codex.json` 的 endpoint 指向 `http://127.0.0.1:15721` 只是 instance 配置值，改成官方 base URL（或清空走各自 CLI 登录）即可直连。装了 ACP 的 agent 本来就自管登录，不经过任何反代。

**注意例外**：OpenCode 的"外部 server"模式（`providers-opencode.md`）本身就是一个 agent 自己的本地/远程服务地址，属于该 agent 的正常接入方式，不是 T3 强加的通用反代。

### 问题② Usage→Limits 是只读池化看板还是能按 agent 分配额度？

**是只读池化看板，不能按 agent 分配额度。**

- 它把"能看到的每个订阅账号"按 provider 聚合，每个窗口显示池剩余 + 每账号分段 + 重置时间 + credits（`usage.md:120-136`）；同一账号多处登录只算一次。
- `/usage-limits` 命令明确"uses the same snapshot ... does not run the agent or refresh anything"——只读。
- 唯一与"cf 额度/池"相关的设置是 CLIProxyAPI hub（`usage.md:183-191`）：它把 hub 里的 Codex/Claude/xAI/Antigravity 账号汇总进看板；**要 thread 采用 hub 的限额，必须让该 provider 的 endpoint 与 hub 同地址（如 8317）**。这只是"让看板读数归属到该 thread"，仍是展示层。
- 本机 `client-settings.json` 的 `loadBalancingEnabled: false` / `loadBalancingWeights: {}` 是唯一的"调度"相关开关，默认关闭，且是负载均衡权重，不是额度切分；T3 文档未把它描述为额度分配器。
- **额度仍由各订阅账户自身决定**：主人背景中的 GLM-5.3-Flash 每日 3 亿 / 周末 15 亿、agy 每周约 1.5 亿 Gemini-3.8-Flash、opencodego 100 美元、hy4-flash-free 无限——这些数值来自任务背景（主人亲授），**T3 配置里没有任何对应字段**（本机 model-manifest 只有模型 ID/兼容区间，usage 文档只有"读上报"）。T3 不承担"分配这些额度"的职责；分配只能在各 provider/key/账号侧做，再以 instance 为单位挂进 T3。
- 另一个硬限制：`usage.md` 明确 API-key 账号、自定义 endpoint（`ANTHROPIC_AUTH_TOKEN` 代理）、显式 `XAI_API_KEY` 等**不报告订阅额度**。所以把 Claude/Codex 改成直连 API key 后，Limits 看板对这些账号可能变空——这是"免反代"与"Limits 可见"之间的取舍，需要主人权衡。

### 问题③ opencodego 这类第三方 provider 能否直接配给多个 agent 共用？

**可以共用同一份后端，但要通过"多 instance 各填相同 base URL + key"实现，且不是 T3 原生 provider 类型。**

1. **可行性**：`install.md:241-243` 允许每个 instance 自带 env（API key / custom base URL）。因此 opencodego 的兼容端点可以分别填进：
   - `claudeAgent` instance → 走 customEndpoint（本机已填 `http://127.0.0.1:15721`，换成 opencodego 地址即可）；
   - `codex` instance → apiKey + custom base URL（本机同样指向 15721）；
   - `opencode` instance → Server URL + password，或 env `OPENCODE_API_KEY`；
   - ACP agent（GLM/Codebuddy/DeepSeek Harness）→ instance 的 Environment variables 传 key（`providers-acp.md`）。
   本机 claudeAgent + codex 同时指向 `http://127.0.0.1:15721` 已经是"两个 agent instance 共用一个 endpoint"的现场证据，只是目前共用的是反代而非 opencodego。
2. **限制一：没有"opencodego"这个 driver**。本机 `settings.json` 的 `providerInstances` 键只有 `antigravity / pi / acpRegistry_glm_agent / opencode / acpRegistry_codebuddy_code`；官方 driver 列表（`docs/user/install.md` 表格）也没有 opencodego。它是借 Claude/Codex/OpenCode/ACP instance 的 endpoint/key 字段"挂进去"的兼容后端。
3. **限制二：Antigravity 不能这样改**。本机 `antigravity.json` 是 `oauth-personal`、无 endpoint 字段；`docs/internals/providers.md` 说明它按 instance 隔离 Google profile、移除环境里的 Google 凭据。想让 agy 用 opencodego 不是 T3 原生路径（需改走 ACP/兼容层或改 agy 自身配置），本调研**未验证可行**。
4. **限制三：T3 不做额度切分/轮询**。多个 agent 复用同一份 opencodego 100 美元额度时，是"共用同一池、谁先用谁用"，T3 没有配额上限、优先级或轮询调度（`loadBalancingEnabled: false`）。若要给 hy4 子代理、GLM、agy 分别控额，只能在 opencodego / 各订阅侧建不同 key 或不同账号，再各挂一个 instance。

### 补充：T3 与"操控"相关的能力边界

- **并行/委派**：`statev2.sqlite` 有 `orchestration_v2_projection_subagents`、`orchestration_v2_thread_launch_workflows` 表；MCP 工具中 thread 内 agent 可用 subagents / `delegate_task`，外部 agent 只能用 `t3_thread_launch` + `t3_thread_wait/read`（`outside-agents.md`）。这与主人"hy4 无限做 20+ 并发子代理"的目标存在接口层关系，但 T3 侧的子代理能力受各 provider 的 capability flag 约束（`adding-a-provider.md`：能力按 provider 如实声明，缺失则回退到 portable handoff）。
- **不在 T3 内做额度分配**：报告层面建议把 T3 定位为"多 agent 统一控制平面 + 只读用量看板"，额度分配仍在 provider/key/账号侧完成。

---

## 5. 探测未命中 / 未能覆盖（gaps）

1. **WebFetch 通道失效**：`WebFetch` t3.codes 与 GitHub README 均返回空文本；已改用 `curl` 完成等价抓取，所有文档结论来自 `curl` 实测输出。
2. **GitHub API 匿名限流**：`contents/docs/user` 等子目录请求返回 `API rate limit exceeded`；子目录文件清单以 `docs/README.md` 索引替代，未逐目录枚举。
3. **官网无独立文档站**：`https://t3.codes/sitemap.xml` 仅含 download/legal/privacy/security/terms 页面，文档全部在 GitHub `docs/`，因此"t3.codes 官方文档各页（agents 配置、provider、usage、ACP、delegate_task、Connect）"这一表述在官网层不成立；实际来源是 GitHub raw 文档。
4. **未解包 T3 的 asar**：`app.asar`/`server.asar` 未解包（任务未授权；仅授权 agy asar 写入 `tmp-agy`），内部实现只依据公开 `docs/internals/`。
5. **未做实机改配置验证**：受"只读探查、禁止修改"约束，没有把 endpoint 改成官方地址后启动 T3 验证直连；"改成官方 endpoint 即可直连"是基于 `install.md:241-243` 的字段语义 + 本机 endpoint 为 instance 级字段 + antigravity 已直连的实证，属于**有依据的推断，未经实机跑通**。
6. **未读取任何密钥值**：`userdata/secrets/*.bin` 仅列文件名；`acp-auth-*.json` 的 `binding` 字段、sqlite 表内容均未读取。无法报告具体 key 归属/内容（按要求脱敏）。
7. **未找到 delegate_task 独立文档页**：`docs/README.md` 无对应条目；仅在 `outside-agents.md` 中出现"thread 内 agent 工具"的说明。
8. **背景额度数字无法在 T3 侧核对**：GLM 每日 3 亿/周末 15 亿、agy 每周 1.5 亿、opencodego 100 美元、hy4 无限等来自任务背景（主人亲授），T3 配置与官方文档中均不存在这些数值字段，无法在 T3 内验证或分配。

---

## 6. 探测过的精确路径清单（如实列出，未命中项）

**安装目录候选（仅 1 项命中）**：
- `C:\Users\caocaobi\AppData\Local\Programs\T3 Code\` → NOT FOUND（任务给的路径）
- `C:\Users\caocaobi\AppData\Local\Programs\t3code\` → **命中**

**数据目录候选（仅 1 项命中）**：
- `C:\Users\caocaobi\.t3-code` → NOT FOUND
- `C:\Users\caocaobi\.t3code` → NOT FOUND
- `C:\Users\caocaobi\.t3` → **命中**
- `C:\Users\caocaobi\AppData\Roaming\T3 Code` → NOT FOUND
- `C:\Users\caocaobi\AppData\Roaming\t3-code` → NOT FOUND
- `C:\Users\caocaobi\AppData\Roaming\T3Code` → NOT FOUND
- `C:\Users\caocaobi\AppData\Local\T3 Code` → NOT FOUND

（报告完）

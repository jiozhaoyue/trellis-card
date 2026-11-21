# 05 - Antigravity / WorkBuddy / dsh webui 本机定位与配置盘点

> 探查日期：2026-11-21。只读盘点；所有路径为绝对路径。API key / token 均已脱敏。
> 结论先行：三款工具本机均存在。**Antigravity = Google Antigravity（VS Code 系，2.34.0）**；**WorkBuddy = 腾讯 WorkBuddy（5.11.3 / 安装目录版本串 37.10.3-43）**；**dsh = DeepSeek Harness 的 web profile（@deepseek-ai/dsh-web-app），非独立产品**。
> 关于「agy 用 swarm 子代理」：在 Antigravity 内**未发现名为 swarm 的功能/开关/扩展**；但发现同机安装的 superpowers 扩展提供并行子代理能力（详见 Antigravity §4）。

---

## 一、Antigravity（agy）

### 1. 定位结果（均已命中）

安装与运行目录：
- `C:\Users\caocaobi\AppData\Local\Programs\antigravity\`（主程序 `Antigravity.exe`，246 MB，2026-11-21 04:24 编译；同目录 `Uninstall Antigravity.exe`、`version` 内容为 `2.34.0`）
- `C:\Users\caocaobi\AppData\Local\Programs\Antigravity IDE\`（另一套 `Antigravity IDE.exe`，210 MB，注册为 `Antigravity IDE (User) 2.7.0`；带 `unins000.exe`，Inno Setup 安装）
- `C:\Users\caocaobi\AppData\Local\Antigravity\`（运行时支持目录：`bin\`、`python\`、`staging\`）
- `C:\Users\caocaobi\AppData\Roaming\Antigravity\`（用户数据主目录，VS Code 风格）
- `C:\Users\caocaobi\.antigravity\`（CLI/扩展目录：仅 `argv.json` + `extensions\`）

用户配置目录要点（`C:\Users\caocaobi\AppData\Roaming\Antigravity\`）：
- `User\settings.json`（8090 字节，最新 11-03）、`User\mcp.json`、`User\chatLanguageModels.json`、`User\mcp\`（13 个 MCP server 缓存子目录）、`User\globalStorage\`（`agent-host-config.json`、`agent-host-storage.json`、`agent-host.db`、`state.vscdb`、`storage.json`）
- `User\profiles\`（`-4cdcc552`、`-66f55c6`、`builtin`）、`User\workspaceStorage\`、`User\History\`、`User\keybindings.json`、`User\agent-sessions.code-workspace`
- `app_storage.json`、`Local State`、`Preferences`、`DevToolsActivePort`、`credential-user-scope`、`Workspaces\`、`logs\`、`bin\`

开始菜单快捷方式（用户级 `C:\Users\caocaobi\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\`）：
- `Antigravity.lnk`、`Antigravity.lnk.bak-direct-20261119`、`Antigravity.lnk.bak-proxy10808`
- `Antigravity IDE\Antigravity IDE.lnk`、`Antigravity Tools.lnk`
- 公共开始菜单 `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\`：**无命中**

注册表（PowerShell 核验 `HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*`）：
- `Antigravity 2.34.0`（HKCU）
- `Antigravity IDE (User) 2.7.0`，InstallLocation `C:\Users\caocaobi\AppData\Local\Programs\Antigravity IDE\`
- `Antigravity Tools 5.0.4-beta.9`，InstallLocation `C:\Users\caocaobi\AppData\Local\Antigravity Tools\`（该目录本轮未单独展开验证）
- HKLM 卸载键中**未发现** Antigravity 条目

辅助桥接（非 Antigravity 本体，但与其启动/模型注入相关）：
- `C:\Users\caocaobi\AppData\Local\Programs\agy-bridge\`：脚本 `launch-agy.cmd`（设 `HTTP_PROXY/HTTPS_PROXY=http://127.0.0.1:7897` 后 `call antigravity %*`）、`launch-ide.cmd`（在 `antigravity-add-model\` 下 `npm run proxy:start -- --port 51002`，设 `CLOUD_CODE_URL=http://127.0.0.1:51002` 后启动 `Antigravity IDE.exe`）、`launch-desktop.cmd/.vbs`、`autostart.vbs`、`launch-vscode.cmd`
- `C:\Users\caocaobi\AppData\Local\Programs\agbridge\`：`agbridge.exe`（15.7 MB）
- `agy-bridge\antigravity-add-model\` 是一个带 `.git` 的开源项目副本（README_zh.md、CHANGELOG.md 等），疑似用于给 Antigravity 注入自定义模型/代理（**推断**）

### 2. 配置明细

`C:\Users\caocaobi\.antigravity\argv.json`：`locale=zh-cn`，`enable-crash-reporter=true`，`enable-proposed-api=["SmallMain.vscode-unify-chat-provider"]`。

`C:\Users\caocaobi\AppData\Roaming\Antigravity\User\settings.json` 关键项：
- `security.workspace.trust.untrustedFiles = "open"`；`chat.agent.maxRequests = 1000`；`chat.permissions.default = "autoApprove"`；`chat.tools.terminal.autoApprove` 与 `chat.tools.urls.autoApprove` 有细粒度白名单（git 只读命令、Get-ChildItem/Get-Content/npm build/test/lint 等放行；rm/rmdir/del/kill/curl/wget/eval/chmod/chown/Remove-Item 拒绝）
- `chat.instructionsFilesLocations = {".github/instructions": true}`（规则文件从 `.github/instructions` 读取）
- `chat.mcp.serverSampling`：3 个 MCP server（Microsoft Docs MCP Server、Code 中的全局 com.microsoft/azure、Azure MCP、microsoftdocs/mcp）的 `allowedModels` 白名单，模型涵盖 copilot/gpt-5.x、claude、gemini、grok 等；`chat.mcp.gallery.enabled=true`
- `gitlens.ai.vscode.model = "copilot:gpt-4.1"`
- `unifyChatProvider.endpoints`（**含密钥，已脱敏**）：
  - `google-ai-studio`，name `类脑-GG`，baseUrl `https://gcli.ggchan.dev`，apiKey `$UCPSECRET:2ad55389-****-****-****-553e16a84f17$`
  - `command-code`，baseUrl `https://api.commandcode.ai/provider`，apiKey `$UCPSECRET:9b895387-****-****-****-5eefc04363f9$`
- `extensions.supportAgentsWindow = {"SmallMain.vscode-unify-chat-provider": true}`；`workbench.browser.enableChatTools="true"`
- `yaml.schemas` 指向 `C:\Users\caocaobi\.antigravity\extensions\continue.continue-2.0.0-win32-x64\config-yaml-schema.json`

`C:\Users\caocaobi\AppData\Roaming\Antigravity\User\chatLanguageModels.json`：`Copilot` vendor=copilot（`gpt-5.3-codex` reasoningEffort=`xhigh`）；`Custom Endpoint` vendor=customendpoint，apiType=chat-completions，模型条目为空占位（maxInputTokens=128000, maxOutputTokens=16000, toolCalling/vision=true）。

`C:\Users\caocaobi\AppData\Roaming\Antigravity\User\mcp.json`（13 个 server + inputs 声明）：
- stdio：`microsoft/markitdown`（uvx markitdown-mcp@0.0.1a4）、`io.github.upstash/context7`（npx，env `CONTEXT7_API_KEY=${input:...}`，password=true）、`com.microsoft/azure`（dnx Azure.Mcp@2.0.0-beta.16）、`microsoft/playwright-mcp`、`io.github.bytebase/dbhub`（大量 `${input:DB_*}` / SSH_* 占位）、`awesome-copilot`（docker）、`io.github.ChromeDevTools/chrome-devtools-mcp@0.21.0`、`io.github.wonderwhy-er/desktop-commander@0.2.38`、`io.github.microsoft/awesome-copilot`（docker）
- http：`io.github.github/github-mcp-server`（api.githubcopilot.com/mcp/）、`microsoftdocs/mcp`（learn.microsoft.com/api/mcp）、`otakuroom`（`http://localhost:4850/mcp`）、`makenotion/notion-mcp-server`、`com.supabase/mcp`
- 所有 API key / 密码均以 `${input:ID}` 占位，无明文密钥

`C:\Users\caocaobi\AppData\Roaming\Antigravity\User\globalStorage\agent-host-config.json`（agent 主机总配置）关键项：
- `codexAgentEnabled=true`、`byokModelsEnabled=true`、`byokUtilityModelDefault="mainAgent"`、`agentOrchestrationLimits="on"`、`githubMcpServerEnabled=true`、`mcpToolRoutingEnabled=false`、`mcpConnectorsEnabled=false`、`defaultShell="C:\Program Files\PowerShell\7\pwsh.exe"`
- `searchSubagent=false`、`toolSearchEnabled=true`、`toolSearchDeferThreshold=1`、`tgrep=true`、`hydraFusion=true`、`hydraFusionV2=true`、`ensemble=false`、`ensembleIntelligenceUsesHydraFusion=false`
- `agentMerge.*`：`enabled=false`，但 `addressReviews/fixCI/resolveConflicts/replyAttribution=true`，`mergePullRequest="never"`，`mergeMethod="auto"`
- `skillCharBudget=30000`、`memory=false`、`localMemory=false`、`sandbox.enabled="off"`、`systemProxyEnabled=true`、`telemetryLevel="all"`
- `editAutoApprovePatterns` 中显式**拒绝**编辑 `**/.github/agents/**`、`**/.claude/agents/**`、`**/.codex/agents/**`、`**/.claude/settings.json`、`**/.codex/config.toml`、`**/.mcp.json` 等（即 agent/规则文件受保护）
- `terminalAutoApproveRules`：大量只读命令放行（git/docker/npm/pnpm 查询、PowerShell Get-*），rm/kill/curl/wget/Invoke-WebRequest/jq/xargs/eval 等拒绝

`agent-host-config.json:296` 另见工作区引用 `file:///d%3A/Repo/VPS-repo/Agent-repo.code-workspace`（外部工作区，未展开）。

### 3. 扩展中与 agent/rules 相关的部分

`C:\Users\caocaobi\.antigravity\extensions\`（约 120 个 VS Code 扩展）里与 agent/规则强相关者：
- `google.google-antigravity-1.8.0`、`google.google-antigravity-1.9.0`（Antigravity 核心扩展）
- `dwaintr.superpowers-vscode-1.0.0`、`beilunyang.cursor-rules-0.2.0`、`rfsales.speckit-assistant-0.1.4`、`hisn0w.spec-kit-vscode-0.2.9`
- `anthropic.claude-code-2.1.263-win32-x64`、`openai.chatgpt-26.1007.21434`、`openai.codex-audio-26.1007.21434`、`saoudrizwan.claude-dev-4.1.25`、`continue.continue-2.0.0-win32-x64`
- `smallmain.vscode-unify-chat-provider-8.10.0 / 8.14.0`、`andrewbutson.github-copilot-llm-gateway-1.11.0`
- `.obsolete` 文件记录了扩展废弃状态（未逐条展开）

### 4. swarm / 并行子代理能力摘要（重点）

**事实**：在 Antigravity 的用户数据目录（`AppData\Roaming\Antigravity\User`，`grep -ril "swarm" --include="*.json"`）中，swarm 只出现在 3 个历史/会话状态文件里：
- `User\History\794c0e99\entries.json`
- `User\workspaceStorage\38bb69ab471fdc38e904fc93d0bc32d4\chatEditingSessions\557222d8-c43e-451a-854e-77ee8b318785\state.json`
- `User\workspaceStorage\85c2ede8938dae3c77815cbfb8bda503\chatEditingSessions\26b65852-2f1c-489e-979c-a21db94ad6f5\state.json`
（属于聊天/编辑历史内容，**不是功能开关或配置项**；未逐字展开全文。）

**事实**：Antigravity 扩展列表中**无任何名字含 swarm 的扩展**；配置中无 `swarm` 键。与并行子代理最接近的开关是 `agentOrchestrationLimits="on"`、`searchSubagent=false`、`hydraFusion/hydraFusionV2=true`（见 §2）。

**事实**：同一 `.antigravity\extensions\dwaintr.superpowers-vscode-1.0.0\skills\` 提供 14 个 skill，其中与并行子代理直接相关：
- `dispatching-parallel-agents\SKILL.md`：「You delegate tasks to specialized agents with isolated context... Dispatch one agent per independent problem domain. Let them work concurrently.」「should never inherit your session's context or history — you construct exactly what they need.」
- `subagent-driven-development\SKILL.md`：「Execute plan by dispatching fresh subagent per task, with two-stage review after each: spec compliance review first, then code quality review.」
- 其余：`using-superpowers`、`brainstorming`、`writing-plans`、`executing-plans`、`systematic-debugging`、`test-driven-development`、`using-git-worktrees`、`requesting-code-review`、`receiving-code-review`、`verification-before-completion`、`finishing-a-development-branch`、`writing-skills`。

**推断（非事实）**：主人说的「agy 用 swarm 子代理」，在本机最可能落到 superpowers 的 `dispatching-parallel-agents` / `subagent-driven-development`，或 Antigravity 自带的 `agentOrchestrationLimits` / hydraFusion 编排；也可能是指会话历史里提到的 swarm 概念。主代理需自行确认语义。

---

## 二、WorkBuddy

### 1. 定位结果（均已命中）

- 安装目录：`C:\Users\caocaobi\AppData\Local\Programs\WorkBuddy\`（主程序 `WorkBuddy.exe`，204 MB，2026-11-13 00:57；`Uninstall WorkBuddy.exe`、`version` = `37.10.3-43`；`RepairApp.exe`、`WorkBuddyShareTarget.msix`、`share-target\`、`Assets\`、`locales\`、`resources\`）
- 配置主目录：`C:\Users\caocaobi\.workbuddy\`
- `C:\Users\caocaobi\AppData\Roaming\WorkBuddy\`：存在但为空
- `C:\Users\caocaobi\AppData\Local\WorkBuddy\`：仅 `logs\`（`main.log` 427 KB、`renderer.log`，均为 2026-08-18 旧日志）
- `C:\Users\caocaobi\.workbuddy-key-fallback\connector-keys\`
- 开始菜单：`C:\Users\caocaobi\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\WorkBuddy.lnk`；公共开始菜单无命中
- 注册表（PowerShell HKCU 卸载键）：`WorkBuddy 5.11.3`（InstallLocation 为空）；HKLM 卸载键**未发现** WorkBuddy

### 2. 配置明细（`C:\Users\caocaobi\.workbuddy\`）

顶层关键文件/目录：
- `settings.json`（38181 字节，11-17）、`models.json`、`workbuddy.db`(+shm/wal)、`edge-sync-mapping-v4.db` 系列、`mcp-tool-list.json`（49 KB）、`mcp-approvals.json`、`failover.json`、`usage-log.json`
- 身份/规则文件：`BOOTSTRAP.md`、`IDENTITY.md`、`SOUL.md`、`USER.md`（均 08-18，模板状态）
- 目录：`skills\`、`teams\`（空）、`plugins\`、`connectors\`、`connectors-marketplace\`、`projects\`、`sessions\`、`memory\`、`plans\`、`tasks\`、`audit-log\`、`traces\`、`storage\`、`app\`、`binaries\`（内含 node/PortableGit/python）、`workspace\`、`logs\`、`vendor\`、`editor-sdk-sandbox-ws\`、`unified-asset\` 等
- `device-id`、`device-id.machine`、`keyblob`、`credential 相关 .json`（未读取内容）

`models.json`（**含密钥，已脱敏**）：仅 1 个自定义模型
- id/name `opencodego/deepseek-v4.1-flash`，vendor `Custom`，url `http://127.0.0.1:8317/v1`，apiKey `sk-lxgBAlB****GhdYDVr7R1gk36zgQ`，supportsToolCall/Images/Reasoning=true，reasoning efforts [medium, low, high, xhigh, max]，maxInputTokens=1000000，maxOutputTokens=128000。
（即 WorkBuddy 当前挂在本地 127.0.0.1:8317 的 opencodego 代理上。）

`settings.json` 相关事实：
- 文件预设路径（grep 命中行）：`~/AppData/Local/AgentConnectors/`（:4）、`~/.agents/skills/`（:612，isDirectory=true，read=allow）、`~/.agent-browser/`（:846）
- 已启用/禁用内置项（:1266-1274）：`sheetagent@workbuddy-builtin=true`、`workbuddy-sheetagent@workbuddy-builtin=true`；`document-skills@cb_teams_marketplace=false`、`agent-browser@codebuddy-plugins-official=false`、`finance-data@cb_teams_marketplace=false`
- 未在本文件中发现 `swarm`、`subagent`、`team orchestration` 类开关（仅 `cb_teams_marketplace` 这一 marketplace 名称）

### 3. 规则/技能摘要

`C:\Users\caocaobi\.workbuddy\` 根目录 4 个 md（内容为英文模板，均未填入实际身份信息）：
- `BOOTSTRAP.md`：引导对话脚本，要求建立 soul/identity/user profile，结尾「Delete this file」；强调视角规则（"you are X"=agent 名，"I am X"=用户名）
- `IDENTITY.md`：占位模板（Name/Creature/Vibe/Emoji 均未填）
- `SOUL.md`：行为准则模板——「Be genuinely helpful, not performatively helpful」「Have opinions」「Be resourceful before asking」「Earn trust through competence」「Remember you're a guest」；Boundaries：私密信息不外泄、外部动作先问、群聊谨慎；Continuity：每次会话重启，靠这些文件持久化
- `USER.md`：用户画像占位模板（Name/What to call them/Pronouns/City/Notes/Context 均未填）

`C:\Users\caocaobi\.workbuddy\skills\`（2 个）：
- `grill-me\SKILL.md`：v1.0.0，来源 `github.com/mattpocock/skills`，allowed-tools `Read,Grep`，description_zh「深度追问式方案审查：逐层拆解设计决策，直到达成共识」；每问先给推荐答案再问、能通过 codebase 自查的就用 Read/Grep 自己查
- `grilling\SKILL.md`：中文「严格拷问」，每轮只问一个最关键问题、事实先自行确认、决策权归用户、未形成共享理解不开始执行

外部 skills（被 WorkBuddy settings 引用）：`C:\Users\caocaobi\.agents\skills\`（大量条目，含指向 `C:\Users\caocaobi\.copilot\installed-plugins\superpowers-marketplace\superpowers\skills\` 的 brainstorming/executing-plans/systematic-debugging 软链，以及指向 `C:\Users\caocaobi\.cc-switch\skills\` 的 diagnose/docx/pdf/pptx/frontend-design 等软链）。

---

## 三、dsh webui

### 1. 定位结果

**dsh 不是独立安装目录，而是 DeepSeek Harness 的 profile 体系。**
- 配置目录：`C:\Users\caocaobi\.dsh\`（存在，2026-10-22 最后改动）
- 安装目录：`C:\Users\caocaobi\AppData\Local\Programs\DeepSeek Harness\`（`DeepSeek Harness.exe` 244 MB，`Uninstall DeepSeek Harness.exe`，`version` = 0.2.0-rc.2 附近）
- 注册表：
  - HKLM 卸载键 `Deepseek-Harness-Desktop 0.2.6`
  - HKCU 卸载键 `DeepSeek Harness 0.2.0-rc.2`，InstallLocation `C:\Users\caocaobi\AppData\Local\Programs\DeepSeek Harness`
- 工作区：`C:\Users\caocaobi\Documents\Deepseek-Harness-Desktop`（见 `.dsh\storages\workspace.json`）
- 开始菜单：**无** dsh/DeepSeek 快捷方式命中
- 未发现名为 `dsh` 的独立可执行文件/独立安装目录

### 2. 配置明细（`C:\Users\caocaobi\.dsh\`）

- `.credentials.yaml`（478 字节，含 `version:`/`records:` 键，**未读取值，视为敏感**）、`.anonymous-user-id`、`settings.yaml.imported`（`ui-onboarding: welcomeNoticeVersion: 2026-08-13.1`）、`device-id*`、`failover`、`session_projcache.json`、`workspace.json`、`workbuddy` 无关
- `profiles\web\package.json`：`name: dsh-profile-web`，`dsh.profile.bundles = ["@deepseek-ai/dsh-base", "@deepseek-ai/dsh-web-app"]` → **证实 webui 存在**
- `profiles\web\cordis.yml`：仅注释，说明「tree composed as patches: bundles → cordis.patch.yml → --patch overlays；Edit cordis.patch.yml, not this file」
- `profiles\web\cordis.patch.yml`：含 2 个 insert patch——`dshd-desktop-plugin-install`（指向 `file:///C:/Users/caocaobi/.dsh/profiles/web/desktop-plugins/install-dsh-plugin/install-dsh-plugin.mjs`）与 `dsh-market`（`dshmarket`）
- `profiles\desktop\`：同样 4 文件（cordis.yml/cordis.patch.yml/package.json/pnpm-workspace.yaml）
- `profiles\node_modules\`：含 `@deepseek-ai`、`@anthropic-ai`、`@modelcontextprotocol`、`@google`、`@mistralai` 等包
- `sessions\--C-Users-caocaobi-Documents-Deepseek-Harness-Desktop--\`、`storages\session_projcache`、`no-workspace\`、`.pideck\`

### 3. swarm/agent/rules

在 dsh 配置中**未发现** swarm、agent、rules 专用文件（本轮只做浅层枚举与关键文件读取，未递归深挖 node_modules）。`@modelcontextprotocol` 包存在说明其支持 MCP 生态（**推断**）。

---

## 四、已探测未命中清单（否定结论的范围）

| 目标 | 已探测路径/方式 | 结果 |
|---|---|---|
| dsh 独立安装目录 | `C:\Users\caocaobi\AppData\Roaming\dsh`、`...\AppData\Local\dsh`、`...\AppData\Local\Programs\dsh`、`...Programs\DSH`、`C:\Program Files\dsh`、`C:\Program Files (x86)\dsh`、`ls Programs \| grep -i dsh` | 全部不存在/无匹配；实际形态是 `.dsh` + DeepSeek Harness |
| dsh/DeepSeek 开始菜单快捷方式 | 用户级与公共开始菜单 `find -maxdepth 3 -iname` | 无命中 |
| WorkBuddy Roaming 配置 | `C:\Users\caocaobi\AppData\Roaming\WorkBuddy` | 存在但为空 |
| WorkBuddy swarm 开关 | `grep -iE "swarm\|subagent\|orchestrat\|delegate"` 于 `.workbuddy\settings.json` | 无命中 |
| Antigravity swarm 功能/扩展 | `grep -ril "swarm" --include="*.json"` 于 `AppData\Roaming\Antigravity\User`；扩展名 grep swarm | 仅 3 个历史/会话 json 命中（非配置）；扩展名无命中 |
| Antigravity / WorkBuddy 在 HKLM 卸载键 | PowerShell `HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*` | 未发现（Antigravity 仅 HKCU，WorkBuddy 仅 HKCU） |
| 公共开始菜单三工具快捷方式 | `C:\ProgramData\Microsoft\Windows\Start Menu\Programs` | 无命中 |

限制说明：未使用全盘搜索；未展开 `.workbuddy\blobs`、`sessions`、`app\*`、`logs` 等大数据目录的逐文件内容；未读取 `.dsh\.credentials.yaml`、各 `*.db`/`state.vscdb` 的二进制内容；未核验 `C:\Users\caocaobi\AppData\Local\Antigravity Tools\`（仅注册表显示存在）。以上如需深入，请主代理决定后再派探查。

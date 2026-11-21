# 04 — Codex App 与 OpenCode 全机配置探查（第零波）

> 探查时间：2026-11-21　探查者：scout（只读）
> 硬约束实测：单条前台命令均 ≤10 秒（find/wc/node/python 均秒级返回，无超时降级发生）；未写任何配置，仅写本独占报告文件。
> 路径映射实测：Git Bash 下 `/c/Users/caocaobi` ⇔ `C:\Users\caocaobi` 三者（`/c/...`、`C:/...`、`C:\...`）均可达。
> 脱敏声明：下文所有 API key / token / password 均以 `****` 遮盖，仅保留可辨识前缀与长度。

---

## 一、探测清单（逐路径实测结果）

| 目标路径 | 结果 | 关键内容 |
| :--- | :--- | :--- |
| `C:\Users\caocaobi\.codex\` | 存在（大量内容） | config.toml、AGENTS.md、agents/、skills/、plugins/、sessions/、多个 sqlite 状态库等 |
| ├ `config.toml` | 存在，56 行 | 主配置，见二 |
| ├ `AGENTS.md` | 存在，174 行 | 全局规则（实例版），见二 |
| ├ `agents\` | 存在 | `default.toml`(28 行)、`vps-ops.toml`(51 行)，见四 |
| ├ `prompts\` | **不存在**（`find -iname "*prompt*"` @ maxdepth2 无命中） | — |
| ├ `hooks.json` | 存在，1260 B | PostToolUse / Stop 钩子，见二 |
| ├ `browser\config.toml` | 存在，1 行 | `full_cdp_access_enabled = true` |
| ├ `computer-use\config.json` | 存在 | accnetColor/locale 等 GUI 文案 |
| ├ `.codex-global-state.json` | 存在，11415 B | Electron 桌面会话/窗口状态，见五 |
| ├ `auth.json` | 存在 | auth_mode=apikey；OPENAI_API_KEY 长度 1（几乎空） |
| ├ `skills\` | 存在 | 20 个符号链接 + `.system/` 7 个，见四 |
| ├ `plugins\cache\` | 存在 | openai-bundled / openai-curated / openai-primary-runtime，见四 |
| ├ `sessions\` | 存在 | 2026/05–10 分月目录 |
| ├ 数据库 | 存在 | goals_1 / logs_2 / memories_1 / queue_1 / state_5 / thread_history_1 .sqlite(+wal) |
| `C:\Users\caocaobi\.config\opencode\` | 存在 | `opencode.json`、`service.json`、`AGENTS.md`（3 文件） |
| `C:\Users\caocaobi\.opencode\` | **不存在**（ls 报 not-present） | — |
| `C:\Users\caocaobi\AGENTS.md`（全局根） | **不存在**（ls 报 NOT-FOUND） | 注意：全局规则实际落在 `.codex/AGENTS.md`、`.agents/AGENTS.md`、`.config/opencode/AGENTS.md` |
| `C:\Users\caocaobi\.agents\` | 存在（git 仓） | AGENTS.md（与 .codex 版同构）、mcp_config.json、skills/、skills_disabled/、.skill-lock.json |
| `C:\Users\caocaobi\AppData\Roaming\` | 存在 | 见下 |
| ├ `Codex\` | 存在（Electron GUI） | Local State、Preferences、Cache、Network、web/ 等 |
| ├ `Codex++\` | 存在（第三方增强） | user_scripts.json、updates/（CodexPlusPlus 安装包） |
| ├ `ChatGPT Codex Tools\` | 存在 | user_scripts/ |
| ├ `ai.opencode.desktop\` | 存在（Electron GUI） | opencode.settings、window-state-*.json、drafts.sqlite、cli/2.3.2-x64/opencode-cli.exe、logs/ 等 |
| `C:\Users\caocaobi\AppData\Local\` | 存在 | 见下 |
| ├ `Programs\ai.opencode.desktop\` | 存在 | `OpenCode.exe`（GUI 主程序） |
| ├ `Programs\Codex++\` | 存在 | `codex-plus-plus.exe` |
| ├ `Programs\OpenAI\Codex\`、`OpenAI\Codex\bin\` | 存在 | CLI 二进制 + 版本化 bin（node_repl.exe / codex.exe / node.exe） |
| ├ `Codex\Logs\`、`@opencodedesktop-updater\`（含 pending 更新包）、`Temp\opencode\` | 存在 | 更新/日志 |
| ├ `com.bigpizzav3.codexplusplus*`、`com.yynxxxxx.codexx`、`com.jia-ethan.codex-keysmith-gui`、`codex-keysmith\` | 存在 | 第 3 方 GUI 配套（见五） |
| `C:\Users\caocaobi\.codex-session-delete\` | 存在 | Codex++ 的会话管理增强目录，settings.json 等，见五 |
| `C:\Users\caocaobi\.codexx\` / `.codex-global-state*.bak` 等 | 存在 | codexx.db、状态备份（旁支，非主配置） |

结论：主人所述「Codex App（GUI）+ OpenCode（GUI）在用」在磁盘上得到完全印证——两套应用均安装为 Electron GUI（Roaming 下有各自的 Electron userData），且 CLI 二进制也存在但主人声明不用。全局规则没有落在 `C:\Users\caocaobi\AGENTS.md`，而是落在三个 harness 各自目录。

---

## 二、Codex 配置明细

### 2.1 `C:\Users\caocaobi\.codex\config.toml`（56 行）
- 主模型：`model = "gpt-5.6-sol"`，`model_reasoning_effort = "high"`（:1-2）。
- 模型目录：`model_catalog_json = 'C:\Users\caocaobi\.codex\cc-switch-model-catalog.json'`（:3）——cc-switch 提供的目录文件，含 `models` 键。
- **API 走本地代理**：`openai_base_url = "http://127.0.0.1:15721/v1"`（:4）。
- provider：`[model_providers.custom]`（:6-10）name=custom、base_url 同上、`wire_api = "responses"`、`experimental_bearer_token = "PROXY_MANAGED"`（占位符，非真实 key，由本地代理托管）。
- `[features] default_mode_request_user_input = true`（:11-12）——默认请求用户输入模式开启（与「提问而非猜测」规则呼应）。
- `[windows] sandbox = "unelevated"`（:14-15）——Windows 非提权沙箱。
- `[agents]`（:44-46）：`default_subagent_model = "cline-pass/deepseek-v4.1-flash-1017"`、`default_subagent_reasoning_effort = "low"`——子代理走第三方 provider 的 deepseek 路由。
- `[marketplaces.openai-bundled]`（:48-51）：source_type=local，source 指向 `.tmp\bundled-marketplaces\openai-bundled`，last_updated 2026-11-12。
- `[mcp_servers]` 见四。

### 2.2 `C:\Users\caocaobi\.codex\AGENTS.md`（174 行，全局规则实例版）
开头一句话摘要：用户级全局强制规则；首条为 IRON-RULE:REPORT-ALL-WRITES v1（所有配置写入/工具调用必须全程出声）。
关键内容：
- 铁律 0（:1-10）：禁止静默工具调用；写任何 harness 配置前先报备绝对路径与原因；写完读回校验；适用 pi/Codex/Gemini/Cursor/Copilot/OpenCode/DeepSeek，不含 Claude 类。
- 三处同步（:14-16）：`~/.claude/CLAUDE.md`、`~/.codex/AGENTS.md`、`~/.agents/AGENTS.md`。
- 检索先行双通道（:18-28）；diff 工具（:30-32）；重大决策先提问（:34-39）；Trellis 计划先行（:41-46）；PARDON 高风险门禁（:68-78）；前端偏好 nocdn/htmlone/htmlc2r（:81-87）；真源仓私有+每次推送（:90-97）；Trellis 任务卫生（:102-114）。
- NONBLOCK-EXEC-RULES（:116-132）：单命令 10 秒硬上限、全并行、长任务后台化、禁递归全盘扫描——**本次探查严格遵守**。
- AI-SELF-TEST-BAN（:135-143）：禁 AI 自测/提示词互喂。
- 前端设计产出铁律（:146-174）：强制先调用设计技能链（impeccable / design-taste-frontend / frontend-design 等）、禁 AI slop、UI 文本禁开发向内容。

### 2.3 `C:\Users\caocaobi\.codex\hooks.json`（钩子）
- `PostToolUse` matcher=`Edit|Write|apply_patch`：调 `.agents\skills\impeccable\scripts\impeccable.cmd hook`，timeout 5s，statusMessage="Checking UI changes"。
- `Stop`：同样 impeccable hook，timeout 30s，statusMessage="Design deep pass"。
二者均有 `command`（POSIX）与 `commandWindows`（cmd /c）双版本——GUI 跨平台证据。

### 2.4 其他 Codex 文件
- `browser\config.toml`：`full_cdp_access_enabled = true`（完整 CDP 访问 → 浏览器插件/GUI 浏览器控制）。
- `computer-use\config.json`：`{"accentColor":"#339cff","direction":"ltr","locale":"zh-CN","strings":{"usingComputer":"Codex is using your computer","escToCancel":"Esc to cancel"}}`——Computer Use GUI 本地化文案。
- `auth.json`：`auth_mode=apikey`，`OPENAI_API_KEY` 长度=1（近乎空；实际鉴权走 2.1 的本地代理 + bearer=PROXY_MANAGED）。
- `rules\default.rules`（9 行）：全部 `decision="allow"` 的 prefix_rule（npm install / pytest / pip install / cargo test / docker / 两个指定 PowerShell 启动/停止进程）——**审批白名单**。
- `version.json`：latest_version=0.155.1。

---

## 三、OpenCode 配置明细

### 3.1 `C:\Users\caocaobi\.config\opencode\opencode.json`（66 行）
- `plugins`：`["D:/Repo/Harness-repo/opencode/plugins/max-effort-gate"]`——本地插件（最大推理门禁）。
- `mcp`：
  - `"servers": {}`（空）；
  - `"everything"`：`type=remote`、`url=http://127.0.0.1:8285/`、`enabled=true`（:5-12）。
- `provider.opencodego`（:13-65）：
  - npm=`@ai-sdk/openai-compatible`，name=`OpenCode Go`；
  - baseURL=`https://opencode.ai/zen/go/v1`，apiKey=`oc_sk_ffa26117f231_****`（脱敏，原值 52 字符），`setCacheKey=true`；
  - 模型 1 `deepseek-v4.1-flash`：context 1,000,000 / output 384,000，多模态 input=[text,image] output=[text]，reasoning=true，variants=low/medium/high/max（reasoningEffort 对应）；
  - 模型 2 `hy4-flash-free`（即本 scout 所用）：context 1,048,576 / output 65,536，input=[text,image] output=[text]，reasoning=true。
- 无 `agents` 段、无显式 `permission` 段 → OpenCode 侧未见自定义 agent 角色或权限配置（全文件实测 66 行已通读）。

### 3.2 `C:\Users\caocaobi\.config\opencode\service.json`（64 B）
- 仅 `{"password": "lzEawJUdQ****"}`（脱敏，原值 40 字符）——GUI/服务端鉴权口令。

### 3.3 `C:\Users\caocaobi\.config\opencode\AGENTS.md`（885 B）
- 仅含 IRON-RULE:REPORT-ALL-WRITES v1 一节（与 2.2 的 :1-10 逐字相同），无其他规则。

### 3.4 OpenCode GUI 安装形态
- GUI 主程序：`C:\Users\caocaobi\AppData\Local\Programs\ai.opencode.desktop\OpenCode.exe`（Electron）。
- GUI userData：`C:\Users\caocaobi\AppData\Roaming\ai.opencode.desktop\`（opencode.settings / window-state / drafts.sqlite / logs / WebStorage / Session Storage 等）。
- `opencode.settings`：`{"firstLaunchOnboardingComplete": true, "windowIds":["0423adce-d335-4c15-b486-aef1a9d34d3e"], "backgroundColor":"#121212"}`。
- `window-state-0423adce-....json`：`{"x":183,"y":31,"width":634,"height":632,"displayBounds":{1920?→实测 {"x":0,"y":0,"width":1280,"height":800}},"isMaximized":true,"isFullScreen":false}`。
- 内置 CLI：`AppData\Roaming\ai.opencode.desktop\cli\2.3.2-x64\opencode-cli.exe`（CLI 2.3.2-x64，随 GUI 分发）。
- 更新器：`AppData\Local\@opencodedesktop-updater\`（pending 有 `opencode-desktop-win-x64.exe` + update-info.json）。

---

## 四、MCP / agents / skills 清单

### 4.1 MCP 配置汇总（实测三处）

| 来源文件 | MCP 名称 | 类型 | 地址/命令 | 备注 |
| :--- | :--- | :--- | :--- | :--- |
| `.codex\config.toml:19-20` | otakuroom-main | url | `http://localhost:4850/mcp` | 本地 Python MCP（otakuroom_audit） |
| `.codex\config.toml:22-38` | node_repl | command | `...\OpenAI\Codex\bin\34ab3e1324cc55b5\node_repl.exe` | startup_timeout 120s；env 含 BROWSER_USE_* / CODEX_CLI_PATH / NODE_REPL_TRUSTED_*；GUI 浏览器控制（in-app browser + Chrome Plugin） |
| `.codex\config.toml:40-42` | tinyfish | url | `https://agent.tinyfish.ai/mcp?...` | bearer_token_env_var=`TINYFISH_API_KEY` |
| `.codex\config.toml:53-56` | everything | url | `http://127.0.0.1:8285/` | startup 30s / tool timeout 60s |
| `.config\opencode\opencode.json:7-11` | everything | remote | `http://127.0.0.1:8285/` | enabled=true；servers={} |
| `.agents\mcp_config.json` | everything | serverUrl | `http://127.0.0.1:8285/` | timeout 8s（skill 同步器用） |

MCP 认证痕迹：`.codex\mcp-oauth-locks\`（file-store.lock、secrets-store.lock）——MCP OAuth 本地锁。

### 4.2 Agent 角色定义（Codex `agents/` 目录，共 2 个）
1. `C:\Users\caocaobi\.codex\agents\default.toml`（name=default）
   - 开头一句话摘要（:3）："One-shot read-only scout with high reasoning effort."
   - developer_instructions 中文：通用子代理/一次性探子，只读不改、不做方案取舍；产出直接交主代理，首行写 complete/partial/blocked；给 file:line 证据；事实与推断分开；仅一次 FINAL_ANSWER、执行期禁 MESSAGE；超时/阻塞标 blocked。
   - `model_reasoning_effort="high"`；`[features] image_generation=false`。
2. `C:\Users\caocaobi\.codex\agents\vps-ops.toml`（name=vps-ops）
   - 开头一句话摘要（:2）："VPS（vps00 / 20.214.156.116）运维专用 agent。用于查看服务器状态、部署更新、日志排障、磁盘清理。仅当任务涉及 vps00 服务器运维时使用本 agent。"
   - developer_instructions：vps00（azureuser，密钥 `C:\Users\caocaobi\vps00.pem`）运维手册；服务清单（xray/caddy/nginx/docker compose）；安全规则（删前确认、.env 不回显、内存仅 841M、全中文）。
- 每角色开头一句话摘要已逐条读取（任务 3 完成）。
- OpenCode 侧：config 无 `agent` 定义段，未发现自定义角色（范围：`.config/opencode/` 全目录 3 文件 + `~/.opencode/` 不存在）。

### 4.3 Skills 清单

**Codex 用户级 skills（`C:\Users\caocaobi\.codex\skills\`，20 个符号链接，全部指向 `C:\Users\caocaobi\.cc-switch\skills\`）**：
brainstorming、diagnose、docx、executing-plans、fe-offline-design、fe-ui-inspect、find-skills、frontend-design、handoff、impeccable、pdf、powershell-windows、pptx、skill-compass、skill-creator、systematic-debugging、verification-before-completion、write-a-skill、writing-plans、xlsx。
（cc-switch skills 源目录实测共 152 个条目，Codex 只激活了上述 20 个的符号链接。）

**Codex 系统级 skills（`C:\Users\caocaobi\.codex\skills\.system\`，7 个）**：create-statusline、imagegen、openai-docs、review-agent、skill-creator、skill-installer（+.system 标记目录）。

**Codex 插件缓存（GUI 插件 marketplace，版本化）**：
- openai-bundled：browser（26.616.81150）、browser-use（0.1.0-alpha2）、computer-use（26.616.81150）、sites（0.1.16）
- openai-curated：figma（11c74d6b）
- openai-primary-runtime：documents / pdf / presentations / spreadsheets / template-creator（均 26.630.12135）

**共享 skills 库（`C:\Users\caocaobi\.agents\skills\`，git 仓，13 个启用）**：
a11y-debugging、banner-design、brand、chrome-devtools、design、design-system、design-taste-frontend、microsoft-foundry、slides、ui-styling、ui-ux-pro-max、web-interface-guidelines、.skill-learning。
另有 `skills_disabled\`：azure-* 系列、lark-* 系列、firewall、apache 等（大量禁用，未逐条计数）。
`.skill-lock.json`：defaultTargetAgents.global 列出 50+ harness（含 codex/opencode/cline 等），project=[claude-code]——skill 同步器的目标矩阵。

### 4.4 权限/审批配置汇总
- Codex `rules\default.rules`：9 条 allow 白名单（见 2.4）。
- Codex `config.toml`：`[windows] sandbox="unelevated"`；`default_mode_request_user_input=true`（默认让用户确认）。
- Codex AGENTS.md：PARDON 门禁——删除/安装包/重构/歧义必须显式确认（:68-78）。
- OpenCode：config 内未见 permission 段；有 `plugins/max-effort-gate` 本地插件（推断为推理强度门禁，未读插件源码，标注为推断）。
- Codex hooks：impeccable 设计检测 POST 写钩子（见 2.3）。

---

## 五、GUI 专属能力线索（会话管理 / 界面功能）

### 5.1 Codex App（GUI）
- **桌面状态**：`.codex\.codex-global-state.json` 为 Electron 全局状态，键含 `active-workspace-roots`、`selected-project`、`electron-main-window-bounds`、`project-order`、`projectless-thread-ids`、`queued-follow-ups`、`thread-project-assignments`、`thread-workspace-root-hints`、`project-writable-roots`、`electron-persisted-atom-state` 等。
  - 实测：`electron-main-window-bounds={"x":421,"y":174,"width":1082,"height":855,"isMaximized":false}`；`selected-project.type=local`；`project-order` 含多个 `D:\Repo\...` 路径（`project-writable-roots` 以 projectId 为键）。
  - 推断（标注）：这些键表明 GUI 有「项目/工作区切换、按项目隔离的线程与可写根、无项目线程、排队后续指令（queued-follow-ups）」能力——非 CLI 形态能力。
- **Computer Use**：`computer-use\config.json` 的本地化串 "Codex is using your computer" / "Esc to cancel" + `.codex\computer-use-turn-ended\`（带轮次 UUID 的结束态文件）→ GUI 内 computer-use 能力及回合结束态持久化。
- **浏览器**：`browser\config.toml` full CDP access；mcp node_repl 的 env 明示 "Control the in-app browser in conjunction with the Browser Plugin"、"Control the Chrome browser ... Prefer this over Computer Use" → GUI 内嵌浏览器 + Chrome 插件控制（会话/界面功能）。
- **Codex++ 第三方增强（`.codex-session-delete\settings.json`，键实测）**：会话管理类 `codexAppSessionDelete`、`codexAppMarkdownExport`、`codexAppSessionShare`、`codexAppConversationView`、`codexAppThreadIdBadge`、`codexAppThreadScrollRestore`、`codexAppActivityOverlayRight`；界面类 `codexAppForceChineseLocale=true`、`codexAppTypingEffect`、`codexAppNativeMenuPlacement`、`codexAppDreamSkin*`（梦想皮肤主题）、`codexAppPetRealMouseLook`、`codexAppImageOverlay*`、`codexAppStepwise*`（分步骤生成）、`codexAppAnswerOutlineEnabled`、`codexAppWhaleWidgetEnabled`；provider 类 `providerSyncEnabled=true`、`providerSyncSavedProviders/ManualProviders/LastSelectedProvider`、`relayProfilesEnabled=true`；`codexAppPath=C:\Portable\Codex-win-x64-26.616.81150`。
  - 实测值：dictation.enabled=false（provider=api/groq whisper 系）；codexGoalsEnabled=false；codexAppConversationView=false；codexAppForceChineseLocale=true。
  - 推断（标注）：Codex++ 是套在 Codex App 上的 GUI 增强层，提供会话删除/导出/分享、皮肤、覆盖层、语音输入等 CLI 无对应的界面功能。
- **会话可移植**：`external_agent_session_imports.json` 有 14 条 records（字段 source_path/content_sha256/imported_thread_id/imported_at/source_modified_at），来源为 `.claude\projects\...\*.jsonl` → GUI 支持把 Claude 会话导入为 Codex 线程。
- **记忆/目标/队列**：goals_1 / memories_1 / queue_1 / state_5 / thread_history_1 sqlite → GUI 侧目标、记忆、队列、线程历史的持久化（未读表结构，仅据库名与 global-state 键推断）。
- **Electron userData**：`AppData\Roaming\Codex\`（Local State、Preferences、web/、Cache 等）+ `AppData\Local\Codex\Logs\` → 确认是 GUI 桌面应用而非纯 CLI。

### 5.2 OpenCode（GUI）
- **桌面形态**：`AppData\Local\Programs\ai.opencode.desktop\OpenCode.exe`（Electron）+ `AppData\Roaming\ai.opencode.desktop\`（WebStorage / Session Storage / drafts.sqlite 466944 B / logs / Network / GPU 缓存等）→ 带草稿箱与完整 Web 存储的 GUI。
- **窗口/onboarding**：opencode.settings 记录 windowIds 与 backgroundColor；window-state 记录位置/最大化状态 → 窗口状态持久化。
- **会话/草稿**：`drafts.sqlite`（467 KB）推断为未发送草稿持久化；`cli/2.3.2-x64/opencode-cli.exe` 随 GUI 捆绑（推断：GUI 内部调度 CLI，而非用户主动用 CLI）。
- **更新**：`@opencodedesktop-updater` 含 pending 安装包 → GUI 自动更新机制。
- **规则注入面**：仅 `~/.config/opencode/AGENTS.md`（铁律 0 一节）——OpenCode GUI 会话的全局指令入口，比 Codex 的 AGENTS.md 精简得多。
- **GUI 专属能力证据强度**：比 Codex 弱（Codex 有明确的 thread/project/queued-follow-ups/computer-use/in-app-browser 键与 Codex++ 大量界面开关；OpenCode 侧只有窗口/草稿/更新这类通用 Electron 线索）。推断：OpenCode GUI 的会话管理细节存放在 Electron 存储（Local State / WebStorage），本次未解码其内容。

---

## 六、未覆盖与存疑（如实报告）
- 未解码 `AppData\Roaming\{Codex,ai.opencode.desktop}\Local State / Preferences / Preferences / WebStorage / drafts.sqlite / logs/` 的二进制/JSON 内容（多为 Electron 内部数据，超出只读文本探查范围）。
- 未读 `plugins\cache\` 各插件的 manifest 源码（仅据目录名与版本推断能力）。
- 未读 sqlite 库表结构（state_5/goals_1/memories_1 等），GUI 会话细节仅据 global-state 键名推断，已逐条标注「推断」。
- `.codex-session-delete\settings.json` 中 relay/weixin/stepwise 的 apiKey/token 字段一律未取值展示（脱敏/未读）。
- OpenCode `opencode.json` 的 apiKey 与 `service.json` 的 password 已脱敏；真实值在源文件中，主代理如需核验请直接读原文件对应行。
- `prompts/`（Codex）与 `C:\Users\caocaobi\AGENTS.md`（全局根）经实测不存在——已在上表标注搜索式与范围。

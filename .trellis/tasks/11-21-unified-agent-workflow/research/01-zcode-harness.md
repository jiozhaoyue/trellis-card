# 第零波全机探查：zcode harness 配置盘点

> 探查时间：2026-11-21　探查范围：`C:\Users\caocaobi\.zcode\` 全目录（分层 ls，未递归全盘）
> 说明：本报告全部事实均来自实际探测；推断单独标注。API key/token 一律脱敏（前 8 字符 + 已脱敏）。

---

## 一、目录树（分层，均实际探测）

### 1.1 顶层 `C:\Users\caocaobi\.zcode\`（14 项）

| 条目 | 类型 | 出处 |
|---|---|---|
| `AGENTS.md` | 文件 14872B | `C:\Users\caocaobi\.zcode\AGENTS.md` |
| `agents\` | 目录 | `C:\Users\caocaobi\.zcode\agents\` |
| `backup\` | 目录 | `C:\Users\caocaobi\.zcode\backup\` |
| `cli\` | 目录 | `C:\Users\caocaobi\.zcode\cli\` |
| `commands\` | 目录 | `C:\Users\caocaobi\.zcode\commands\` |
| `hooks\` | 目录 | `C:\Users\caocaobi\.zcode\hooks\` |
| `plugin-workspace\` | 目录（空） | `C:\Users\caocaobi\.zcode\plugin-workspace\` |
| `preinstalled-tools\` | 目录 | `C:\Users\caocaobi\.zcode\preinstalled-tools\` |
| `security\` | 目录 | `C:\Users\caocaobi\.zcode\security\` |
| `skills\` | 目录（全为符号链接） | `C:\Users\caocaobi\.zcode\skills\` |
| `v2\` | 目录（核心配置所在） | `C:\Users\caocaobi\.zcode\v2\` |
| `workspace\` | 目录 | `C:\Users\caocaobi\.zcode\workspace\` |
| `db\`？ | 无（顶层无 db 目录） | 已 ls 顶层，未见 |

**事实**：顶层没有 `memories\`、没有 `config.json`、没有 `settings.json`、没有 `.mcp.json`。任务书点名的 `memories\` 实际位于 `cli\memories\`（见 1.3），`config` 实际位于 `cli\config.json`。

### 1.2 `skills\`（35 个符号链接，全部指向外部）

出处：`C:\Users\caocaobi\.zcode\skills\`（ls -la 全量）

- 指向 `~/.claude/skills/` 的（30 个）：`a11y-debugging`、`banner-design`、`brainstorming`、`brand`、`chrome-devtools`、`design`、`design-system`、`design-taste-frontend`、`diagnose`、`docx`、`executing-plans`、`fe-offline-design`、`fe-ui-inspect`、`find-skills`、`frontend-design`、`handoff`、`impeccable`、`pdf`、`powershell-windows`、`pptx`、`skill-compass`、`skill-creator`、`slides`、`systematic-debugging`、`ui-styling`、`ui-ux-pro-max`、`verification-before-completion`、`web-interface-guidelines`、`write-a-skill`、`writing-plans`、`xlsx`（注：其中 `design` 与 `design-system` 各一个，实际 31 个链接指向 claude，含 `png` 无；逐条见下方统计）
- 指向 `~/.codex/skills/.system/` 的（4 个）：`imagegen`、`openai-docs`、`review-agent`、`skill-installer`

**事实（重要）**：`.zcode/skills/` 下没有任何实体 SKILL.md 目录，全部是 symlink，本体在 `C:\Users\caocaobi\claude\skills\`（写作时路径 `C:\Users\caocaobi\.claude\skills\`）与 `C:\Users\caocaobi\.codex\skills\.system\`。逐项摘要见第二节。

### 1.3 `cli\` 目录（13 项）

出处：`C:\Users\caocaobi\.zcode\cli\`（ls -la）

| 条目 | 类型 | 说明 |
|---|---|---|
| `config.json` | 文件 3886B | 全局配置（插件开关 + hooks）；**无 `mcp` 键** |
| `agents\` | 目录 | 11 个 `sess_*` 会话子目录 |
| `artifacts\` | 目录 | — |
| `db\` | 目录 | `db.sqlite` 402706432B + `-shm` + `-wal` 5207712B |
| `exec\` | 目录 | `bash-startup\`、`shell-snapshots\` |
| `image-cache\` | 目录 | — |
| `log\` | 目录 | — |
| `memories\` | 目录 | 含 `projects\`（9 个项目记忆子目录） |
| `memory-diagnostics\` | 目录 | 大量 `memory-*.jsonl`（运行时生成）+ `records.lock` |
| `node-fallback\` | 目录 | — |
| `plugins\` | 目录 | 见 1.4 |
| `rollout\` | 目录 | 3 个 `model-io-*.jsonl`（模型 IO 日志，含流程痕迹） |

`cli\memories\projects\` 子目录（9 个）：`adb-repo-595f18057760e475`、`harness-repo-b5223e2c8c6c38e0`、`mnpdb-website-efcdb64f39908623`、`proxy-repo-55d92e62af2e80ba`、`st-chatfilesys-rebuild-7c588a8f586c4afa`、`st-pack-transfer-0974958abb021688`、`st-shujuku-rebuild-270d9b860d044695`、`temp-repo-714508a3b55c3a0e`、`trellis-card-f9b28e49a9ed8432`。出处：`C:\Users\caocaobi\.zcode\cli\memories\projects\`

### 1.4 `cli\plugins\`

出处：`C:\Users\caocaobi\.zcode\cli\plugins\`

- `installed_plugins.json` 1526B — 已安装插件清单
- `known_marketplaces.json` 894B — 市场清单
- `cache\`（含 `zcode-plugins-official\`）— 插件实体
- `data\`（17 个 `<name>@zcode-plugins-official` 目录）
- `marketplaces\`（含 `zcode-plugins-official\`，内有 `bundled-marketplace.json` 14361B、`cdn-marketplace.json` 101798B、`marketplace.json` 115325B）

`cli\plugins\data\` 17 项：`browser-use`、`computer-use`、`design`、`documents`、`github`、`image-search`、`node-repl-host`、`pdf`、`plugin-creator`、`presentations`、`skill-creator`、`spreadsheets`、`video2code`、`visualize`、`zcode-guide`、`zcode-site`（均带 `@zcode-plugins-official` 后缀）。出处：`C:\Users\caocaobi\.zcode\cli\plugins\data\`

### 1.5 `hooks\` 目录（6 项）

出处：`C:\Users\caocaobi\.zcode\hooks\`（ls -la）

| 文件 | 大小 | 说明 |
|---|---|---|
| `delegate-project-hook.mjs` | 3245B | 全局项目钩子委托器 |
| `delegate-project-hook.mjs.bak-20261031` | 2757B | 备份 |
| `goal-continuation.mjs` | 3885B | Stop 事件目标延续钩子 |
| `goal-continuation.mjs.bak-20261031` | 3328B | 备份 |
| `model-gate-state.json` | 904B | 模型时间门状态 |
| `model-time-gate.mjs` | 6102B | UserPromptSubmit 模型门 |

### 1.6 `v2\` 目录（核心配置，25+ 项）

出处：`C:\Users\caocaobi\.zcode\v2\`（ls -la）

关键文件：
- `provider_config.json` 2322B — **模型/provider 配置**
- `setting.json` 5492B — 全局 UI/行为设置（含 `dynamicWorkflowMode`）
- `credentials.json` 2782B — 凭证（仅含 `zcodejwttoken` 键）
- `credential-source` 3B — 内容 `os`
- `agents-state.json` 182B + `.bak`
- `bot-config.v3.json` / `bot-state.v3.json` 各 33B（`bots: []`）
- `onboarding-record.json` 392B
- `telemetry-state.json` 96B
- `tasks-index.sqlite` 1384448B + `-shm` + `-wal` 4223032B
- 目录：`agent-config\`（含 `claude\`）、`cache\`、`certs\`、`checkpoints\`、`crash\`、`logs\`、`runtime\`、`bots-runtime-locks\`、`visualizations\`

### 1.7 `agents\`（10 个 .md 角色定义）

出处：`C:\Users\caocaobi\.zcode\agents\`（ls -la）

`impeccable-asset-producer.md`、`impeccable-documenter.md`、`impeccable-finish-reviewer.md`、`impeccable-manual-edit-applier.md`、`scout.md`、`verify-core.md`、`verify-docs.md`、`verify-rules.md`、`verify-test.md`、`verify-ui-redteam.md`

### 1.8 `commands\ccg\`（23 个 .md 命令）

出处：`C:\Users\caocaobi\.zcode\commands\ccg\`（ls -la）

`adsense-site-auditor.md`、`bt-panel.md`、`clean-branches.md`、`commit.md`、`context.md`、`frontend-design.md`、`gen-docs.md`、`go.md`、`hi.md`、`init.md`、`rollback.md`、`scrapling.md`、`seo-page-builder.md`、`spec-impl.md`、`spec-init.md`、`spec-plan.md`、`spec-research.md`、`spec-review.md`、`verify-change.md`、`verify-module.md`、`verify-quality.md`、`verify-security.md`、`worktree.md`

### 1.9 其他子目录

出处：各目录 ls -la

- `backup\`：5 个备份目录（`cli-1792767611591-…`、`cli-1795081926940-…`、`tasks_index-…`×2、`tasks_schema-…`）
- `security\`：单文件 `workspace-hook-trust-v1.json` 44737B（工作区 hook 信任记录）
- `preinstalled-tools\production\`：`bin\`、`tools\`
- `workspace\`：4 个会话目录（`1793414799754-…`、`1795175081341-…`、`default`、`draft-d4eebaba-…`）
- `plugin-workspace\`：空目录

---

## 二、逐 skill 一句话摘要

出处：各 SKILL.md 的 frontmatter `name`/`description`，路径为符号链接解引用后的本体 `C:\Users\caocaobi\.claude\skills\<name>\SKILL.md`（codex 系为 `C:\Users\caocaobi\.codex\skills\.system\<name>\SKILL.md`）。三条折叠描述（`>-`/`>`）已展开取义。

| skill | 一句话用途 | 来源体系 |
|---|---|---|
| a11y-debugging | 用 Chrome DevTools MCP 按 web.dev 规范做无障碍审计（语义 HTML/ARIA/焦点/触控目标/对比度） | claude |
| banner-design | 为社媒/广告/网站 hero/印刷设计横幅，多艺术方向+可选生成视觉 | claude |
| brainstorming | 任何创作前必用：探索意图、需求与设计再实现 | claude |
| brand | 品牌声音、视觉识别、信息框架、资产管理与一致性 | claude |
| chrome-devtools | 经 MCP 用 Chrome DevTools 调试网页、自动化、性能与网络分析（`--slim` 模式不适用） | claude |
| design | 综合设计：品牌/设计 token/UI/logo/CIP/HTML 演示/横幅/图标/社交图 | claude |
| design-system | 三层 token（primitive→semantic→component）、组件规范与strategic 幻灯片生成 | claude |
| design-taste-frontend | tasteskill 2.5.1 反套话前端：一人一系统、真实照片/产品 UI、带浏览器校验与 finish gate | claude |
| diagnose | 硬 bug/性能回退的纪律化诊断闭环：复现→最小化→假设→插桩→修复→回归 | claude |
| docx | 创建/读取/编辑/操作 Word .docx（目录/标题/页码/信头/修订/批注） | claude |
| executing-plans | 在独立会话执行书面实现计划并设置复核检查点 | claude |
| fe-offline-design | 现代前端高质+离线规范：无 CDN、单文件自包含、双击即运行，吸收反套话原则 | claude |
| fe-ui-inspect | 大型前端/复杂 UI 诊断：优先 Playwright/DevTools 代码化提取 DOM/样式/盒模型，减少视觉截图依赖 | claude |
| find-skills | 帮用户发现并安装可安装 skill（"how do I do X"/"find a skill for X"） | claude |
| frontend-design | 创建高设计质量的产出级前端界面，避免通用 AI 审美 | claude |
| handoff | 将会话压缩成交接文档供另一代理接手 | claude |
| imagegen | 需要 AI 生成位图（照片/插画/纹理/精灵/样机/透明抠图）时生成或编辑 | codex system |
| impeccable | 前端界面的设计/重设计/评审/审计/打磨/简化/动效增强（UX/层级/排版/色彩/动效/无障碍/响应式） | claude |
| openai-docs | Codex/Work 行为与 API 首次接入答疑、功能定位与配置排障 | codex system |
| pdf | PDF 读写/合并/拆分/旋转/水印/表单/加密/OCR 等全操作 | claude |
| powershell-windows | PowerShell Windows 模式：关键陷阱、运算符语法、错误处理 | claude |
| pptx | 任何涉及 .pptx 的创建/解析/编辑/合并拆分 | claude |
| review-agent | 对指定代码变更做只读、缺陷优先的评审并返回所有可操作发现 | codex system |
| skill-compass | 评估 skill 质量、找最弱维度并定向改进，跟踪使用识别闲置/风险 skill | claude |
| skill-creator | 创建/改进 skill、跑 eval、基准测试、优化描述触发精度 | claude |
| skill-installer | 从精选列表或 GitHub 安装 Codex skill 到 `$CODEX_HOME/skills` | codex system |
| slides | 用 Chart.js、设计 token、响应式布局与文案公式创建 strategic HTML 演示 | claude |
| systematic-debugging | 遇 bug/测试失败/异常时、在提修复前使用 | claude |
| ui-styling | 用 shadcn/ui + Tailwind 构建美观无障碍 UI（含主题/暗色/海报/画布视觉） | claude |
| ui-ux-pro-max | Web/移动/桌面 UI/UX 设计智能，带 80 样式/192 调色板/74 字体配对/120 UX 准则等可检索本地数据 | claude |
| verification-before-completion | 声称完成/提交/PR 前必须运行验证命令并确认输出（证据先于断言） | claude |
| web-interface-guidelines | Vercel Web Interface Guidelines：构建/评审 UI 的 MUST/SHOULD/NEVER 规则，配对 frontend-design/impeccable | claude |
| write-a-skill | 创建结构良好、渐进披露、带捆绑资源的 agent skill | claude |
| writing-plans | 有 spec/需求时、在多步任务写代码前使用 | claude |
| xlsx | 以电子表格为主输入/输出时的创建/编辑/清洗/格式/图表/转换（.xlsx/.xlsm/.csv/.tsv） | claude |

**统计**：`.zcode/skills/` 共 35 个符号链接；其中 31 个指向 `~/.claude/skills/`，4 个指向 `~/.codex/skills/.system/`。上表逐项来自实际 ls + frontmatter 读取。

---

## 三、MCP / 模型 / 工作流 / hooks 配置

### 3.1 MCP 配置

**关键事实**：全局用户配置 `C:\Users\caocaobi\.zcode\cli\config.json` 中**没有 `mcp` 键**（已 grep 验证，输出 `NO mcp key`）。MCP 配置全部来自**插件**的 `.mcp.json`。

实际探测到的 MCP 配置文件（`grep -rl "mcpServers"` 全 `.zcode` 后逐文件确认）：

| 文件（绝对路径） | 内容摘要 |
|---|---|
| `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\android-emulator\0.1.2\.mcp.json` | `mcpServers.android-emulator`：`node ${CLAUDE_PLUGIN_ROOT}/dist/mcp/server.js`，cwd `${CLAUDE_PROJECT_DIR}`，env 为 `ANDROID_PLUGIN_*`（sdk_path/default_avd/api_level 等 user_config） |
| `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\android-emulator\0.1.3\.mcp.json` | 同上（0.1.3 版本） |
| `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\image-search\0.1.1\.mcp.json` | `mcpServers.image_search`：`type: http`，url `${ZCODE_BASE_URL}/api/v1/mcp/server/image_search`，auth `type: zcode_official` / `provider: jwt_token`，timeoutMs 90000 |
| `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\ios-simulator\0.1.0\.mcp.json` | `mcpServers.ios-simulator`：`node .../dist/mcp/server.js`，env `IOS_SIM_*` |
| `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\video2code\0.6.1\.mcp.json` | `mcpServers.runtime` 与 `mcpServers.video`：均 `type: stdio`/`python3`，脚本 `${CLAUDE_PLUGIN_ROOT}/mcp/{runtime_server.py,video_server.py}`，timeoutMs 600000/300000 |

**其他命中 `mcpServers` 字样的文件（非有效 MCP 配置，多为文档/日志/元数据）**：多个 `plugin.json`、`zcode-guide` 的诊断 skill（如 `diagnosing-mcp\SKILL.md`、`zcode-configuration-guide\SKILL.md`）、`skills\chrome-devtools\SKILL.md`、`skills\openai-docs\references\mcp-diagnostics.md`、`cli\agents\sess_...\metadata.json`、`cli\rollout\model-io-*.jsonl`、`v2\logs\2026-11-20.log`。出处：全仓 `grep -rl -i "mcpServers"` 输出。

**插件市场源**（`C:\Users\caocaobi\.zcode\cli\plugins\known_marketplaces.json`）：
- `zcode-plugins-official`：url `https://cdn-zcode.z.ai/zcode/official-plugin/marketplace.json`，pluginCount 76
- `claude-plugins-official`：github `anthropics/claude-plugins-official`，pluginCount 0

**已显式安装插件**（`C:\Users\caocaobi\.zcode\cli\plugins\installed_plugins.json`）：仅 2 个——`github@zcode-plugins-official` v0.1.4、`video2code@zcode-plugins-official` v0.6.1，均 source=url(zip, cdn-zcode.z.ai)、scope=user。

**插件启用状态**（`C:\Users\caocaobi\.zcode\cli\config.json` 的 `plugins.enabledPlugins`）：
- 启用 true：`github`、`figma`（来自 claude-plugins-official）、`design`、`obsidian`、`video2code`、`visualize`
- 禁用 false：`spreadsheets`、`pdf`、`documents`、`presentations`、`computer-use`
- `visualizeDefaultOffMigrated: true`

### 3.2 模型 / provider 配置

出处：`C:\Users\caocaobi\.zcode\v2\provider_config.json`

- `schemaVersion: 1`
- `providerOrder: ["new-provider"]`（唯一 provider）
- provider `new-provider`（名称「新供应商」）：`group: standard-personal`；`access.type: api-key`；`apiKey: sk-lxgBA…已脱敏`（原值已隐去，仅留前 8 字符）；`api.type: anthropic-messages`，`baseUrl: http://127.0.0.1:8317`（本地代理）
- `personalModelIds` / `modelOrder`（各 10 项，顺序一致）：`cline-pass/deepseek-v4.1-flash`、`deepseek-v4.1-flash`、`hy4-flash-free`、`deepseek-v4.1-flash-free`、`glm-5.3-flash-free`、`opencodego/hy4-flash-free`、`opencodego/deepseek-v4.1-flash-free`、`opencodego/glm-5.3-flash-free`、`opencodego/deepseek-v4.1-flash`、`opencodego/glm-5.3`
- `modelConfigRules.providerModelRules`（3 项）：`opencodego/hy4-flash-free`（enabled true，`inputFormat.supportsImage: true`）、`opencodego/deepseek-v4.1-flash`（enabled true）、`opencodego/glm-5.3`（enabled true）；均绑定 providerId `new-provider`
- `manualProviderModelRules: []`

出处：`C:\Users\caocaobi\.zcode\v2\credentials.json`：仅含键 `zcodejwttoken`（值未读取/未记录，脱敏处理）。`C:\Users\caocaobi\.zcode\v2\credential-source`：内容 `os`。

出处：`C:\Users\caocaobi\.zcode\v2\setting.json`：
- `dynamicWorkflowMode: "alwaysOn"`
- `enabledBuiltinAgentCliProviders: ["glm"]`
- `memoryEnabled: true`、`agentAlwaysBackgroundEnabled: true`、`toolSearchMode: auto`、`nativeSearchEnhancementsEnabled: true`
- `providerFamilyDomain: "bigmodel"`；`providerFamilyConnectionSelections.bigmodel.kind: "individual-coding-plan"`
- `zcodeInteractionBehavior: "guide"`
- `sourceServers: []`、`connectionProfiles: []`（无远程 MCP/source server）
- `webRemoteControlRelayV2Device.endpointOrigin: https://zcode.z.ai`（含 deviceSid/userId，属标识非 token）

出处：`C:\Users\caocaobi\.zcode\hooks\model-gate-state.json`：`openSnapshot` 记录上述 10 个 personalModelIds/modelOrder，`enabled: {"opencodego/deepseek-v4.1-flash": true}`，`lastPhase: "open"`，`lastCheck: 2026-11-21T12:11:57.320Z`。

出处：`C:\Users\caocaobi\.zcode\v2\agents-state.json`：`builtInModelOverrides: {}`、`disabledAgentIds: []`、`pluginAgentModelSelectionOverrides: {}`（无覆盖）。

### 3.3 工作流 / hooks 配置

**hooks 配置文件**（`C:\Users\caocaobi\.zcode\cli\config.json` 的 `hooks`，`enabled: true`）——4 类事件，全部经 `C:/nvm4w/nodejs/node.exe` 执行：

| 事件 | matcher | 脚本（绝对路径） | timeoutMs |
|---|---|---|---|
| SessionStart | `startup\|clear\|compact` | `C:\Users\caocaobi\.zcode\hooks\delegate-project-hook.mjs` + 参数 `session-start.py` `${ZCODE_PROJECT_DIR}` | 45000 |
| SessionStart | `startup\|clear\|compact` | `C:\Users\caocaobi\.agents\fe-design-rules.mjs` | 10000 |
| SessionStart | `startup\|clear\|compact` | `D:\Repo\Harness-repo\zcode\max-effort-gate.mjs` | 10000 |
| UserPromptSubmit | 无 | `C:\Users\caocaobi\.zcode\hooks\delegate-project-hook.mjs` + `inject-workflow-state.py` `${ZCODE_PROJECT_DIR}` | 20000 |
| UserPromptSubmit | 无 | `C:\Users\caocaobi\.zcode\hooks\model-time-gate.mjs` | 10000 |
| PreToolUse | `Agent\|Task` | `C:\Users\caocaobi\.zcode\hooks\delegate-project-hook.mjs` + `inject-subagent-context.py` `${ZCODE_PROJECT_DIR}` | 35000 |
| PreToolUse | `Bash` | `C:\Users\caocaobi\.zcode\hooks\delegate-project-hook.mjs` + `inject-shell-session-context.py` `${ZCODE_PROJECT_DIR}` | 8000 |
| Stop | 无 | `C:\Users\caocaobi\.zcode\hooks\goal-continuation.mjs` `${ZCODE_PROJECT_DIR}` | 20000 |

**钩子委托机制**（`C:\Users\caocaobi\.zcode\hooks\delegate-project-hook.mjs:1-19` 注释逐字）：「项目级 `.zcode/config.json` 的 hooks 会被『工作区信任门』阻止（`config_project_hooks_pending_trust`），因此把全部事件注册在全局配置（`~/.zcode/cli/config.json`），由本委托器按项目转发：项目存在 `.zcode/hooks/<script>`（如 Trellis 项目）→ 以 python 运行；不存在 → 静默放行 exit 0。」铁律 fail-open（`:10-11`）。项目目录解析 `resolveProjectDir()`（`:38-54`）：候选 = 显式参数 > `ZCODE_PROJECT_DIR` > `CLAUDE_PROJECT_DIR` > cwd 及向上最多 8 层祖先，逐个校验 `<dir>/.zcode/hooks/<scriptName>` 真实存在，取首个命中。

**goal-continuation 机制**（`C:\Users\caocaobi\.zcode\hooks\goal-continuation.mjs:7-8,20`）：读取 `<项目目录>/.zcode/goal-state.json`；`state.complete===true` 或当前时间 ≥ `state.deadlineEpoch` 放行，否则阻止 Stop 并要求继续（`:74-79` 提示读取 `goal-state.json` 了解目标/计划/进度，`heartbeatEpoch` 为最后活跃时间）。

**model-time-gate 机制**（`C:\Users\caocaobi\.zcode\hooks\model-time-gate.mjs:27-28`）：读 `~/.zcode/v2/provider_config.json`（CFG）与 `~/.zcode/hooks/model-gate-state.json`（STATE）；按时间锁相 locked/open，切换时改写 provider_config 的 `personalModelIds`/`modelOrder` 与 modelRules 的 `enabled`（`:83-117`）。可用环境变量 `MODEL_GATE_CFG`/`MODEL_GATE_STATE`/`MODEL_GATE_NOW` 覆盖（`:19,27-28,34`）。

**工作流相关文件探测结果**：
- `find -maxdepth 3 -iname "*workflow*"` 在 `.zcode` 下**无命中**（输出为空）。
- `dynamicWorkflowMode: "alwaysOn"` 位于 `C:\Users\caocaobi\.zcode\v2\setting.json:49`。
- 工作流状态注入脚本 `inject-workflow-state.py` 由 hook 引用，但其本体在项目侧 `<project>/.zcode/hooks/`，不在 `.zcode` 全局目录内（委托器 design）。
- `Cli rollout` 日志 `C:\Users\caocaobi\.zcode\cli\rollout\model-io-*.jsonl`（3 个）记录模型 IO，含 subagent/actor 会话痕迹——仅确认存在，未逐行解析其内容。

**全局 AGENTS.md 中与 agent 工作流相关的铁律**（出处 `C:\Users\caocaobi\.zcode\AGENTS.md`）：
- `:130`：仓内专用角色 `.zcode/agents/*.md` 的 frontmatter 必须写死 `model: "new-provider/opencodego/hy4-flash-free"`，缺 `model` 视为未完成。
- `:135`：任务派发严格遵循三级梯队：内置角色 → 仓内专用角色（`.zcode/agents/*.md`）→ 主代理亲自执行，严禁跨级跳跃。
- `:201`：新通用铁律须同一次工作内同步落到三层：本文件（zcode 全局）、项目铁律真源 `.trellis/spec/guides/iron-rules.md`、项目 harness 提示词（项目 `AGENTS.md`）。
- 第 11 节（`:~110-140`）「全部子代理蜂群协同规则（zcode 专享且全项目通用）」含 11.1 免费模型强绑定、11.2 三级派发顺序、11.3 任务自包含与主代理非阻塞并发。

---

## 四、加载机制（哪些目录自动加载）

**权威来源**：内置插件 `zcode-configuration-guide` 技能 `C:\Users\caocaobi\.zcode\cli\plugins\cache\zcode-plugins-official\zcode-guide\0.3.0\skills\zcode-configuration-guide\SKILL.md`（下称指南）。以下为其逐字要点 + 行号。

### 4.1 主配置文件（用户作用域）

- 用户配置：`~/.zcode/cli/config.json` —— 存 MCP servers、hooks、插件启用/禁用状态、skill/command 禁用覆盖（指南 `:21`）。**即 `C:\Users\caocaobi\.zcode\cli\config.json`**（已确认存在，有 `plugins`+`hooks`，无 `mcp`）。
- 工作区配置：`<repo>/.zcode/config.json`（或 `<repo>/zcode.json`）（指南 `:22`）。
- 用户指令：`~/.zcode/AGENTS.md`（指南 `:23`）→ `C:\Users\caocaobi\.zcode\AGENTS.md`。
- 工作区指令：`<repo>/AGENTS.md`（指南 `:24`）。

### 4.2 五类资源的自动加载目录与冲突规则（指南 `:28-37` 表）

- **Skills**：目录 + `SKILL.md`。用户 `~/.zcode/skills/`、`~/.agents/skills/`；工作区 `<repo>/.zcode/skills/`、`<repo>/.agents/skills/`。按文件路径识别，**同名第一个胜出（用户优先）**。
- **Commands**：`.md` 文件。用户 `~/.zcode/commands/`、`~/.agents/commands/`；工作区 `<repo>/.zcode/commands/`、`<repo>/.agents/commands/`。按规范化命令名去重，**第一个胜出（用户覆盖工作区）**。本机 `C:\Users\caocaobi\.zcode\commands\ccg\` 即此类。
- **MCP**：`~/.zcode/cli/config.json` → `mcp.servers`（回退 `~/.agents/mcp.json` → `mcpServers`）；工作区 `<repo>/.zcode/config.json` → `mcp.servers`（回退 `<repo>/.agents/mcp.json` → `mcpServers`）。**用户覆盖工作区**；工作区服务器默认受信任并自动连接。`.agents/mcp.json` 是兼容回退——同一 scope 先读 `.zcode`，仅当该 scope 无 MCP server 才回退（指南 `:37`）。
- **Hooks**：`~/.zcode/cli/config.json` → `hooks`；工作区 `<repo>/.zcode/config.json` → `hooks`。**配置文件 hooks 必须 `hooks.enabled: true`**（默认禁用）；插件 hooks 追加。
- **Plugins**：从市场安装，启用/禁用状态存于 `~/.zcode/cli/config.json`；插件可贡献 skills/commands/hooks/mcp servers/agents。
- **Instructions**：`~/.zcode/AGENTS.md` 先注入，再注入 `<repo>/AGENTS.md`（工作区在后，可收窄/覆盖用户默认）（指南 `:46`）。

### 4.3 发现顺序（指南 `:49-63`）

Skills 与 commands 的扫描顺序（越靠前优先级越高）：
1. 显式配置的 roots
2. 用户 `~/.zcode/skills`（或 `commands`）
3. 用户 `~/.agents/skills`
4. 工作区 `.zcode/skills`（从当前目录向上到仓库根，每层都算）
5. 工作区 `.agents/skills`
6. 已启用插件 roots（最低）

同一层内 `.zcode` 先于 `.agents`；更深的工作目录位置优先于仓库根。Skills 全部被发现但只加载第一个；commands 嵌套目录以冒号连接（`review/code.md` → `/review:code`）。

### 4.4 MCP 合并与自动连接（指南 `:65-68`）

- 同名 server 覆盖顺序：CLI override → environment → user → workspace → system defaults（用户覆盖工作区）；插件提供的 server 为基层，被显式配置覆盖。
- 自动连接：所有 scope（user、workspace、plugin、environment、CLI）的 MCP server 在会话启动时**受信任并自动连接**。

### 4.5 Hooks 要点（指南 `:70-73`）

- 支持且仅支持七个事件：`SessionStart`、`UserPromptSubmit`、`PreToolUse`、`PermissionRequest`、`PostToolUse`、`PostToolUseFailure`、`Stop`。
- 配置文件 hooks 需 `hooks.enabled: true`；任一插件贡献 hook 时 hook runner 自动启用。

### 4.6 Plugins 要点（指南 `:75-80`）

- manifest 为 `.zcode-plugin/plugin.json`（兼容名 `.claude-plugin/`、`.codex-plugin/` 也识别），最小只需 `name`（匹配 `^[a-z0-9][a-z0-9._-]{0,127}$`）。
- 组件字段 `commands`、`skills`、`hooks`、`mcpServers`、`agents`（可为目录名/数组/内联）；`channels`、`lspServers`、`outputStyles`、`settings` 仅记录不执行。
- 内置插件可禁用不可卸载。

### 4.7 本机自动加载目录归纳（事实 + 推断）

**事实（已实际存在的自动加载候选）**：
- `C:\Users\caocaobi\.zcode\AGENTS.md` —— 用户默认指令，全局加载。
- `C:\Users\caocaobi\.zcode\skills\` —— 用户 skill 目录（35 个 symlink），自动发现。
- `C:\Users\caocaobi\.zcode\commands\ccg\` —— 用户命令目录，自动发现（命令名形如 `/ccg:xxx`——**推断**，基于指南 `:63` 的嵌套目录命名规则）。
- `C:\Users\caocaobi\.zcode\cli\config.json` —— 用户配置（hooks + 插件开关）。
- `C:\Users\caocaobi\.zcode\cli\plugins\cache\...\.mcp.json` —— 插件贡献的 MCP，随插件启用自动连接。
- `C:\Users\caocaobi\.zcode\hooks\` —— 全局钩子脚本所在地，被 `cli/config.json` 的 hooks 显式引用（非目录自动扫描，而是配置引用）。

**未探测到（已明确检索）**：
- `~/.zcode/cli/config.json` 内**无 `mcp.servers`**（grep 无命中）。
- `.zcode` 顶层、`cli\` 下**未发现** `mcp.json`/`.mcp.json`/`settings.json`（`find -maxdepth 4` 检索无命中）。
- `.zcode` 全树（maxdepth 3）**未发现**文件名含 `workflow` 的文件。
- `~/.agents/skills/`、`~/.agents/commands/`、`~/.agents/mcp.json` 未纳入本次探查范围（任务书限定 `.zcode\`）；指南说明它们是回退目录，其实际状态**无法从本次探查确认**。

---

## 五、存疑与未能验证项

1. `provider_config.json` 的 `apiKey` 仅保留前 8 字符 `sk-lxgBA…` 用于核验，原值已脱敏未记录（按要求）。
2. `credentials.json` 的 `zcodejwttoken` 值未读取（脱敏策略），仅确认键存在。
3. `cli\db\db.sqlite`（402MB）、`cli\agents\sess_*`、`cli\rollout\model-io-*.jsonl`、`v2\tasks-index.sqlite*`、`cli\memory-diagnostics\*.jsonl`、`security\workspace-hook-trust-v1.json`（44KB）体积/数量大，本次仅确认存在与结构，未逐条解析内容。
4. `~/.agents/` 系列目录（指南中的回退/共享目录）不在任务书范围内，未探查。
5. 输入 symlink 指向的 `~/.claude/skills/` 与 `~/.codex/skills/` 本体，本次只读了 frontmatter/开头，未通读全文。
6. 关于「哪些目录自动加载」的结论以内置指南 SKILL.md 为据（属产品自带文档，属可信的一手说明）；本机实际生效顺序未经运行时验证（需启动会话观察日志方可证实——**无法验证**，建议主代理结合 `v2\logs\` 复核）。

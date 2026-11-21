# DSH / T3 Code / CC Switch 三工具配置全量重扫报告

> 扫描日期：2026-11-21。范围：`C:/Users/caocaobi/.dsh/`、`C:/Users/caocaobi/.t3/`、`C:/Users/caocaobi/.cc-switch/`，以及 DeepSeek Harness 安装目录。
> 性质：**只读探查**。除本报告外未修改、删除任何被盘点文件。
> 脱敏规则：API key / token / secret 类字段一律仅保留前 8 字符并标注「已脱敏」；endpoint / URL 原值保留。
> 出处规则：每条结论均附绝对路径；JSON / 数据库结论注明所执行命令。

---

## 0. 探测方法与已探测路径清单

### 0.1 根目录实测（命令 `ls -la <path>`）

| 路径 | 结果 |
| --- | --- |
| `C:/Users/caocaobi/.dsh/` | 命中，含 `.credentials.yaml`、`profiles/`、`sessions/`、`storages/`、`.pideck/`、`no-workspace/`、`.anonymous-user-id`、`settings.yaml.imported` |
| `C:/Users/caocaobi/.t3/` | 命中，含 `bin/`、`caches/`、`tools/`、`userdata/`、`worktrees/`、`usage-host-id` |
| `C:/Users/caocaobi/.cc-switch/` | 命中，含 `cc-switch.db`（57,487,360 字节）、`settings.json`（2,633 字节）、`skills/`、`backups/`、`logs/` 等 |
| `C:/Users/caocaobi/Documents/Deepseek-Harness-Desktop` | 命中（空工作区目录） |
| `C:/Users/caocaobi/AppData/Roaming/Deepseek-Harness-Desktop` | 命中（Electron 用户数据目录，含 config.json / credentials.json / runtime/0.2.6） |
| `C:/Users/caocaobi/AppData/Local/deepseek-harness-desktop-updater` | 命中（仅 installer.exe） |
| `C:/Users/caocaobi/AppData/Local/Deepseek-Harness-Desktop` | **未命中** |

### 0.2 规则类文件规模（命令 `find ... | wc -l`，均排除 node_modules）

- `C:/Users/caocaobi/.cc-switch/`：规则类文件（AGENTS.md / SKILL.md / README / rules/*.md）共 **371** 个，其中 SKILL.md **216** 个、skills 顶层目录 151 个、自带 AGENTS.md 4 个、fastify rules 19 个。
- `C:/Users/caocaobi/.t3/`：规则类文件共 **18** 个（均在 antigravity provider 内置目录）。
- `C:/Users/caocaobi/.dsh/profiles/web`：4 个配置文件 + dshmarket 插件 README/package.json。

### 0.3 全读铁令执行情况

本报告涉及的规则类文件均用 Read 工具读全文（长文件分段读完），逐条列出出处：

| 文件（绝对路径） | 行数 | 读取方式 |
| --- | --- | --- |
| `C:/Users/caocaobi/.t3/userdata/providers/antigravity/ac0a3dfd...c32/GEMINI.md` | 40 | Read 工具全文（1–40 行） |
| `C:/Users/caocaobi/.t3/userdata/providers/antigravity/ac0a3dfd...c32/antigravity-acp/builtin/skills/agy-customizations/SKILL.md` | 106 | Read 工具全文（1–106 行） |
| `C:/Users/caocaobi/.t3/userdata/providers/antigravity/ac0a3dfd...c32/antigravity-acp/builtin/skills/migrate-agent-settings/SKILL.md` | 197 | Read 工具全文（1–197 行） |
| `C:/Users/caocaobi/.t3/userdata/providers/antigravity/ac0a3dfd...c32/antigravity-acp/builtin/skills/antigravity_guide/SKILL.md` | 55 | Read 工具全文（1–55 行） |
| `C:/Users/caocaobi/.cc-switch/skills/client-license-validation-bypass/SKILL.md` | 413 | Read 工具分两段全文（1–209、210–413 行） |
| `C:/Users/caocaobi/.cc-switch/skills/skill-compass/AGENTS.md` | 18 | Read 工具全文 |

说明：cc-switch 其余 200+ 个 SKILL.md 属第三方通用技能库（设计/SEO/逆向/文档等，与三工具配置身份无直接关系），受“10 秒硬死线 + 不发散”约束未逐字全读；本报告不引用它们的正文规则。已探测并列出其精确规模（0.2 节），如主人要求逐字全读可再分批进行。

---

## 1. DeepSeek Harness（`.dsh`）配置盘点

出处目录：`C:/Users/caocaobi/.dsh/`（命令 `ls -la`、`find -maxdepth 3`）。

### 1.1 profiles/web（`C:/Users/caocaobi/.dsh/profiles/web/`，UTF-8 全文读取）

- `cordis.yml`（出处同上目录）：注释明确「profile root 为空 entry list，树由 package.json 的 bundles + cordis.patch.yml + --patch 叠加组成，请编辑 cordis.patch.yml」。正文为 `[]`。
- `cordis.patch.yml`：两个 insert 条目——`dshd-desktop-plugin-install`（加载 `file:///C:/Users/caocaobi/.dsh/profiles/web/desktop-plugins/install-dsh-plugin/install-dsh-plugin.mjs`）、`dsh-market`（加载插件市场 `dshmarket`）。
- `pnpm-workspace.yaml`：`packages: [.]`、`nodeLinker: hoisted`、`autoInstallPeers: false`。
- `package.json`：`name: dsh-profile-web`，bundle 为 `@deepseek-ai/dsh-base` + `@deepseek-ai/dsh-web-app`。
- `desktop-plugins/dshmarket/package.json`：插件市场 `dshmarket` v1.14.0，仓库 `github.com/dsh-market/dsh-market`，peer 依赖 `@deepseek-ai/cordis ^4.0.1`。
- `desktop-plugins/dshmarket/README.zh.md`：说明这是装在 DeepSeek Harness 里的插件市场，设置 → 插件市场；强调只允许安装 awesome-dsh-plugin 精选来源、构建脚本默认禁止执行、安装接口只接受同源 POST、备份可能含密钥会提醒、WebDAV 仅限 https 且密码不落盘、重启接口要求环回地址。

### 1.2 profiles/desktop（`C:/Users/caocaobi/.dsh/profiles/desktop/`，UTF-8 全文读取）

- `cordis.yml`：与 web 同构的空 entry list。
- `cordis.patch.yml`：5 个配置块——`ui-settings-general`（welcomeNoticeVersion 2026-08-13.1）、`agent-default-model`（provider=deepseek-account，model=deepseek-flash，reasoningEffort=high）、`ui-settings-account`（purpose=development，developerTools=true）、`ui-chat`、`ui-settings`。
- `package.json`：`name: dsh-profile-desktop`，bundles 同 web（`dsh-base` + `dsh-web-app`）。
- `settings.yaml.imported`：`ui-onboarding.welcomeNoticeVersion: 2026-08-13.1`。

### 1.3 credentials（只列名不读值）

- `C:/Users/caocaobi/.dsh/.credentials.yaml`（478 字节）：用 `python -I` 正则仅提取键名，共 3 条记录结构：`version`、`records[]` 下每条 `kind` + `payload`，payload 内出现 `version` / `secret`、`id`、`version` / `token` / `issuer`。**所有值均未读取、未写入报告**。
- `C:/Users/caocaobi/.dsh/profiles/node_modules/`：装有 `@deepseek-ai/dsh-*`、`cordis` 等大量运行时包（仅列目录，未读源码配置）。

### 1.4 sessions / storages（仅结构探测）

- `C:/Users/caocaobi/.dsh/sessions/--C-Users-caocaobi-Documents-Deepseek-Harness-Desktop--/` 下有 2 个会话目录（session-d5617baa…、session-f52e259b…）。
- `C:/Users/caocaobi/.dsh/storages/`：含 `session_projcache.json`、`workspace.json`、`session_projcache/sessions/*.json`（2 份）。未读内容（会话正文不属配置范围）。

---

## 2. T3 Code（`C:/Users/caocaobi/.t3/`）配置盘点

### 2.1 userdata/settings.json 全文（972 字节，命令 `python -I` 读取并打印全文）

出处：`C:/Users/caocaobi/.t3/userdata/settings.json`。顶层键：`projectSettingsFolded=true`、`idleCompaction=onReturn`、`providerInstances`。

`providerInstances` 共 **5 个实例**：

| 实例 ID | driver | displayName | enabled | 关键 config |
| --- | --- | --- | --- | --- |
| `antigravity` | antigravity | — | true | — |
| `pi` | pi | — | true | — |
| `acpRegistry_glm_agent` | acpRegistry | GLM Agent | true | agentId=glm-acp-agent，distribution=auto，registryIconUrl=`https://cdn.agentclientprotocol.com/registry/v1/latest/glm-acp-agent.svg` |
| `opencode` | opencode | — | true | — |
| `acpRegistry_codebuddy_code` | acpRegistry | Codebuddy Code | true | agentId=codebuddy-code，distribution=auto，registryIconUrl=`https://cdn.agentclientprotocol.com/registry/v1/latest/codebuddy-code.svg` |

**重要澄清（针对任务描述的「loadBalancing 键」）**：`C:/Users/caocaobi/.t3/userdata/settings.json` 中**不存在** `loadBalancing` 键。全局搜索（命令 `grep -ril ... "loadBalancing\|load_balancing" .../.t3/userdata .../.t3/caches`，排除日志/bin/sqlite）只命中 `C:/Users/caocaobi/.t3/userdata/client-settings.json`，其中实际键为：
- `loadBalancingEnabled = false`（出处：`client-settings.json`）
- `loadBalancingWeights = {}`（出处：同上）
即 T3 当前**未启用负载均衡**，权重表为空。

### 2.2 caches 三个 auth 结构（命令 `python -I` 逐字段遍历，token 脱敏）

| 缓存文件（绝对路径） | displayName / 版本 / 状态 | auth.status | auth.type | auth.label | auth.endpoint |
| --- | --- | --- | --- | --- | --- |
| `C:/Users/caocaobi/.t3/caches/claudeAgent.json` | Claude / 2.1.329 / ready | authenticated | customEndpoint | Custom API endpoint | `http://127.0.0.1:15721` |
| `C:/Users/caocaobi/.t3/caches/codex.json` | Codex / 0.171.0 / ready | authenticated | apiKey | OpenAI API Key | `http://127.0.0.1:15721` |
| `C:/Users/caocaobi/.t3/caches/antigravity.json` | Antigravity / 无版本 / ready | authenticated | oauth-personal | Google account | 无 endpoint 字段（OAuth 个人账号，无需本地代理） |

- claudeAgent.json 与 codex.json 的 `auth` 对象只有 4 个字段：status / type / label / endpoint，**无明文 token 字段**（凭证由本地代理托管）。
- antigravity.json 额外字段：`supportedRuntimeModes=[approval-required, auto-accept-edits, full-access]`、`supportsConversationRollback=true`、`supportsTextGeneration=true`。
- 交叉印证：`http://127.0.0.1:15721` 正是 CC Switch 本地代理的监听地址（见 3.2 节 proxy_config），说明 Claude/Codex 两路径已接入 CC Switch 本地代理；antigravity 走 Google OAuth 直连，未走代理。

### 2.3 acpRegistry 实例缓存（命令 `python -I`）

- `C:/Users/caocaobi/.t3/caches/acpRegistry_codebuddy_code.json`：instanceId=acpRegistry_codebuddy_code，driver=acpRegistry，显示名 Codebuddy Code，version=2.185.0，status=ready，auth={status: authenticated, canLogout: false}，setup.canAuthenticate=true，文档 `https://www.codebuddy.cn/cli/`。
- `C:/Users/caocaobi/.t3/caches/acpRegistry_glm_agent.json`：instanceId=acpRegistry_glm_agent，version=1.17.1，status=ready，auth={status: authenticated, canLogout: false}，文档 `https://github.com/stefandevo/glm-acp-agent`。
- `C:/Users/caocaobi/.t3/caches/acp-registry/registry.json`：version=1.0.0，含 agents / extensions 两数组（75,532 字节，ACPs 官方注册表快照；列出 agoragentic-acp 等条目）。
- `C:/Users/caocaobi/.t3/tools/`：`codebuddy-code/2.185.0`、`glm-acp-agent/1.17.1` 两个 ACP 运行时，与上面缓存版本一致。

### 2.4 规则类文件全读要点（出处见 0.3 表）

- `.../GEMINI.md:1-10`：铁律 IRON-RULE:REPORT-ALL-WRITES v1（2026-11-11 用户铁律，禁止删除）——任何配置写入与工具调用必须全程出声；写 AGENTS.md / GEMINI.md / harness 配置前先文字报备绝对路径、内容、原因；写完立即汇报并读回校验；适用于 pi/Codex/Gemini/Cursor/Copilot/OpenCode/DeepSeek 等，**不含 Claude 类**。
- `.../GEMINI.md:12-21`：问答必须用交互式 ask_question 工具且聚合多问题；修改文件必须且只能用 `replace_file_content` 精准局部替换；严禁终端命令（含 node -e / python -c / 重定向 / echo / cat）写源码配置。
- `.../GEMINI.md:23-38`：NONBLOCK-EXEC-RULES v1——构建/安装/测试/下载/全盘扫描不得前台阻塞；命令多工具并行发；单命令硬上限 10 秒；长任务后台化（Start-Process / Start-Job / nohup）；禁 Start-Sleep / sleep / tail -f / 轮询；禁无界递归扫描。
- `.../agy-customizations/SKILL.md:19-29`：定制类型速查——Rules(GEMINI.md/AGENTS.md)、Skills(skills/<name>/SKILL.md)、Plugins、Hooks(hooks.json)、MCP(mcp_config.json)。
- `.../agy-customizations/SKILL.md:33-55`：发现位置——workspace `.agents/`、层级规则 `GEMINI.md`/`AGENTS.md`/`.agents/rules/*.md`、全局 `~/.gemini/config/`；逐层向仓库根加载。
- `.../agy-customizations/SKILL.md:58-75`：加载优先级——workspace 项目 > 声明配置(skills.json/plugins.json) > 全局发现 > 内置 > 全局声明。
- `.../migrate-agent-settings/SKILL.md:24-35`：迁移源映射表——Claude Code(`~/.claude.json`、`~/.claude/skills`、`~/.claude/CLAUDE.md`)、Codex(`~/.codex/config.toml`、`AGENTS.md`)、Cursor(`.cursor/mcp.json`、`.cursor/rules/*.mdc`)、Gemini CLI(`~/.gemini/settings.json`、`GEMINI.md`)→ 汇总入 `~/.gemini/config/plugins/<name>/`。
- `.../migrate-agent-settings/SKILL.md:59-60`：迁移时**绝不在聊天里打印密钥**（token/API key/password/Authorization），只按键名引用——与本报告脱敏原则一致。
- `.../antigravity_guide/SKILL.md:8-28`：AGY 四个 surface 必读对应参考文档（CLI/IDE/2.0/SDK）。
- `.../antigravity_guide/SKILL.md:32-55`：最新文档须在线获取，列出官方 sitemap（skills/rules/hooks/plugins/sidecars/mcp/permissions/sandbox 等页面）。

---

## 3. CC Switch（`C:/Users/caocaobi/.cc-switch/`）配置盘点

### 3.1 settings.json 全文（2,633 字节，命令 `python -I` 打印全文）

出处：`C:/Users/caocaobi/.cc-switch/settings.json` 全文，要点：

- 托盘/窗口：`showInTray=true`、`minimizeToTrayOnClose=true`、`useAppWindowControls=false`、`launchOnStartup=true`、`silentStartup=true`、`nativeTrayMenu=false`。
- 集成：`enableClaudePluginIntegration=true`、`skipClaudeOnboarding=true`、`enableLocalProxy=true`、`proxyConfirmed=true`、`usageConfirmed=true`。
- 用量面板：`usageDashboardRefreshIntervalMs=5000`；requestLogColumns={cost:false, duration:true, hitRate:true, provider:false}。
- 会话：`sessionAutoSyncEnabled=true`、`sessionContentSearchEnabled=false`。
- 故障切换：`enableFailoverToggle=false`。
- Codex 保护：`preserveCodexOfficialAuthOnSwitch=true`、`codexQuotaProtection={enabled:true, fiveHourThreshold:95, weeklyThreshold:98}`、`codexProxyWithoutOfficialLogin=false`、`unifyCodexSessionHistory=false`、`codexStackClassicTools=true`。
- 版本/语言：`whatsNewSeenVersion=4.0.37`、`language=zh`。
- `visibleApps`（true 者）：claude、claude-desktop、codex、gemini、grokbuild、opencode、openclaw、hermes、pi、mcode、kimi、dsh、agy、copilot、workbuddy；**omp=false**。
- 当前供应商 UUID：`currentProviderClaude=4c632ec3-19ca-4fe4-9c1e-2b2443231174`（ccmesh）、`currentProviderClaudeDesktop=dd89ec3d-ed22-42c2-9084-986e66925232`（Local-CPA）、`currentProviderCodex=13759eb2-8449-47d4-bacc-998f98f8c19f`（Local-CPA）、`currentProviderGemini=105aa8ad-ac7f-4738-bcff-04e56f02c078`（GG公益站）。
- 技能同步：`skillSyncMethod=auto`、`skillStorageLocation=cc_switch`、`preferredTerminal=wt`。
- `localMigrations`：codexThirdPartyHistoryProviderBucketV1（2026-06-08）、codexProviderTemplateV1（2026-06-08）、codexLegacyOfficialHistoryBucketV1（2026-10-17，targetProviderId=openai，codexConfigDir=`\\?\C:\Users\caocaobi\.codex`）、codexQuotaProtectionDefaultOnV1=true。

### 3.2 cc-switch.db 表结构与关键数据（命令 `python -I` + sqlite3 `mode=ro` 只读 URI）

出处：`C:/Users/caocaobi/.cc-switch/cc-switch.db`（57,487,360 字节）。执行方式：`sqlite3.connect("file:C:/Users/caocaobi/.cc-switch/cc-switch.db?mode=ro", uri=True)`，全程只读。

**17 张表/视图及行数**（`SELECT name FROM sqlite_master` + `SELECT COUNT(*)`）：

| 表名 | 行数 | 表用途（据列名） |
| --- | --- | --- |
| providers | 23 | 供应商主表 |
| provider_endpoints | 15 | 供应商端点 |
| proxy_config | 4 | 本地代理配置 |
| provider_health | 2 | 健康状态 |
| settings | 12 | 键值设置 |
| mcp_servers | 11 | MCP 服务 |
| model_pricing | 243 | 模型定价 |
| profiles | 0 | 配置档案（空） |
| prompts | 1 | 提示词 |
| proxy_live_backup | 0 | 代理备份（空） |
| proxy_request_logs | 70,871 | 代理请求日志 |
| session_log_sync | 1,915 | 会话日志同步 |
| session_usage_dedup | 38,123 | 用量去重 |
| skill_repos | 17 | 技能仓库 |
| skills | 148 | 技能记录 |
| stream_check_logs | 0 | 流式检测日志（空） |
| usage_daily_rollups | 459 | 每日用量汇总 |

**providers 关键列**：id、app_type、name、settings_config、website_url、category、created_at、sort_index、notes、icon、icon_color、meta、is_current、in_failover_queue、cost_multiplier、limit_daily_usd、limit_monthly_usd、provider_type。仅列 `settings_config` 的 JSON 键名（如 env / auth / config / modelCatalog / apiKey / baseUrl / headers / models / provider / npm / options），**未读取其中 key 值**。

- 23 条供应商按 app 分布：claude 8、claude-desktop 6、codex 6、gemini 2、pi 2、kimi 2、opencode 1（部分跨 app 共用 id）。
- 具名供应商：GG公益站、君の公益-Claude/GPT、AnyRouter-Claude/GPT、opencodego、CPAMP、ccmesh、Linuxdo-千刀、Local-newapi、Local-CPA、CCmesh(pi)、Local CPA (Cline Pass)、Kimi Official、OpenCode Go、Claude Official、OpenAI Official、Google Official、Claude Desktop Official。
- 官方种子供应商（category=official）：claude-official、codex-official、gemini-official、claude-desktop-official、managed:kimi-code。
- `is_current=1` 共 5 条（对应 3.1 的四个 currentProvider* + claude-desktop 的 Local-CPA）；`in_failover_queue` 全为 0（与 settings.json `enableFailoverToggle=false` 一致）。

**provider_endpoints 15 条（url 原值，含 key 查询参数则脱敏；实测无一含 key）**：

| provider_id（简写） | app | url |
| --- | --- | --- |
| 105aa8ad…（GG公益站） | gemini | `https://gcli.ggchan.dev/v1` |
| 13759eb2…（Local-CPA） | codex | `http://127.0.0.1:8317` |
| 4c632ec3…（ccmesh） | claude | `http://127.0.0.1:3060` |
| 840ff6e7…（AnyRouter） | claude / claude-desktop | `https://anyrouter.top` |
| 8ddbd049…（opencodego） | claude | `https://opencode.ai/zen/go` |
| 9832ced4…（君の公益） | claude / claude-desktop | `https://muyuan.do` |
| 9b625682…（CPAMP） | claude | `http://localhost:18317` |
| ace53ab6…（Local-newapi） | codex | `http://localhost:3001/v1/chat/completions` |
| be1bd35e…（AnyRouter-GPT） | codex | `https://anyrouter.top` |
| dd89ec3d…（Local-CPA） | claude-desktop | `http://127.0.0.1:8317/v1` |
| e15ce5bc…（君の公益-GPT） | codex | `https://muyuan.do` |
| e5bd3f97…（Linuxdo-千刀） | claude-desktop | `https://api.zzzcoding.org` |
| opencodego | opencode | `https://opencode.ai/zen/go/v1` |

**proxy_config 4 行（app_type: claude / codex / gemini / grokbuild）**：

- 全部 `proxy_enabled=1`、`listen_address=127.0.0.1`、`listen_port=15721`、`enable_logging=1`、`max_retries=6`、`pricing_model_source=response`、`auto_failover_enabled=0`、`live_takeover_active=0`。
- `enabled=1` 仅 claude、codex；gemini、grokbuild 为 0。
- 熔断参数：claude `circuit_failure_threshold=8`、`circuit_timeout_seconds=90`；codex/gemini/grokbuild 为 4 / 60 秒。
- 更新时间均为 `2026-11-20 15:47:02`。

**settings 表 12 键（key 全列名，value 仅标签/预览；敏感值脱敏）**：claude_desktop_gateway_token（值预览 `ccs-2c...[已脱敏]`）、common_config_claude、common_config_codex、common_config_gemini、common_config_legacy_migrated_v1、common_config_opencode、default_skill_repos_initialized、gemini_common_config_credentials_scrubbed_v1、official_providers_seeded、optimizer_config、stream_check_config、universal_providers。

### 3.3 cc-switch 规则类文件（规模见 0.2，全读者见 0.3）

- `C:/Users/caocaobi/.cc-switch/skills/skill-compass/AGENTS.md:6-14`：Required Rules——分支名 ASCII kebab-case、PR 标题 ASCII ≤70 字符、提交信息 ASCII conventional commit、代码与技术文件（.js/.ts/.json/.yml/schema）英文、SKILL.md 与 commands/*.md 模板英文静态存放（运行时按用户语言翻译）、i18n 资源集中在 `oc/src/locale.ts`、测试夹具在独立仓库。
- `C:/Users/caocaobi/.cc-switch/skills/client-license-validation-bypass/SKILL.md`（413 字全读）：《客户端许可/激活/卡密校验攻击手册》，含 G-Auth 授权门（:19-34：每接新目标先问授权，无授权立即停止；授权逐目标确认）、G0–G6 执行顺序门（:38-66）、静态/动态解剖、端点接管（含 netsh 抢回环）、金样回放/透明中继、取载荷、厂商防护清单（:314-324）与术语表（:391-403）。**这是第三方安全测试技能文档，本任务仅盘点未执行其中任何操作**。

---

## 4. DeepSeek Harness 安装目录配置文件清单

### 4.1 Electron 用户数据层（`C:/Users/caocaobi/AppData/Roaming/Deepseek-Harness-Desktop/`）

顶层关键配置（命令 `python -I` 读 JSON 并仅列键）：

- `config.json`（568 字节，出处同目录）：`workspace=C:\Users\caocaobi\Documents\Deepseek-Harness-Desktop`、`host=127.0.0.1`、`port=3080`、`closeToTray=true`、`openAtLogin=false`、`theme=deepseek`、`locale=zh`、`remoteEnabled=false`、`remotePort=3180`、`remoteMode=lan`、`harnessAutoRestart=true`、`harnessRestartMaxAttempts=3`、`harnessRestartBaseDelayMs=1000`、`pluginRecovery={skipUserPlugins:false, reason:"", at:"", appVersion:""}`。
- `credentials.json`（126 字节，出处同目录）：键名 `apiKey`、`baseUrl`（空）、`githubToken`、`remoteToken`、`remoteRelayToken`、`remoteDevices`——**所有值未读取**，按脱敏铁律仅列键名。
- 其余为 Electron 标准数据目录：Preferences、Local State、Network/Cookies、Local Storage/leveldb、Session Storage、SharedStorage、DIPS、blob_storage、Cache、Code Cache、DawnGraphiteCache、DawnWebGPUCache、GPUCache、Shared Dictionary、SharedStorage-wal 等（仅列清单，未读内容）。

### 4.2 Harness 运行时（`C:/Users/caocaobi/AppData/Roaming/Deepseek-Harness-Desktop/runtime/0.2.6/`）

版本 0.2.6，根目录配置文件：`package.json`（隐含于 pnpm 工作区）、`.gitlab-ci.yml`、`.jscpd.json`、`.oxlintrc.json`、`.oxlintrc.staged.json`、`knip.json`、`lefthook.yml`；子项目配置：`apps/cli/{package.json,tsconfig.json,README.i18n.yaml}`、`apps/web/{package.json,tsconfig.json}`、`native/landlock-run/{package.json,tsconfig.json,tsconfig.base.json,README.i18n.yaml}`、`native/README.i18n.yaml`；node_modules 内有 `.modules.yaml`、`.package-map.json`、`.pnpm/lock.yaml`、`.pnpm-workspace-state-v1.json`。

### 4.3 更新器（`C:/Users/caocaobi/AppData/Local/deepseek-harness-desktop-updater/`）

仅 `installer.exe`（无可读配置文件）。

---

## 5. 交叉结论（三工具协同关系）

1. **CC Switch 是本地代理枢纽**：`cc-switch.db.proxy_config` 中 claude/codex 在 `127.0.0.1:15721` 启用代理（出处：3.2），恰与 T3 的 claudeAgent.json / codex.json 的 `auth.endpoint=http://127.0.0.1:15721` 一致（出处：2.2）——T3 的 Claude/Codex 实例经 CC Switch 代理出网。
2. **T3 antigravity 不走该代理**：auth.type=oauth-personal、无 endpoint 字段（出处：2.2）。
3. **CC Switch 自身 claude/codex 当前供应商**：均为 Local-CPA（本地端点 `127.0.0.1:8317` / `127.0.0.1:8317/v1`）；claude 另有 ccmesh 走 `127.0.0.1:3060`（出处：3.1、3.2）。
4. **T3 未启用负载均衡**：`loadBalancingEnabled=false`、`loadBalancingWeights={}`（出处：`C:/Users/caocaobi/.t3/userdata/client-settings.json`）。
5. **DSH 与 CC Switch 互相可见**：CC Switch `settings.json.visibleApps.dsh=true`，且 cc-switch.db 的 mcp_servers / skills 表均有 `enabled_dsh` 列；DSH web profile 插入 dshmarket 插件市场（出处：1.1、3.1、3.2）。
6. **CC Switch 已关闭故障切换**（settings.json `enableFailoverToggle=false` 且 providers 的 in_failover_queue 全 0），代理熔断阈值 claude=8/90s、codex=4/60s（出处：3.1、3.2）。

---

## 6. 未覆盖 / 局限（gaps）

1. cc-switch 的 216 个 SKILL.md、其余规则文件（371 个规则类文件）未逐字全读——它们是通用技能库，与三工具配置身份无直接关系；报告仅引用了全读者（0.3 表）。如需逐字全读，须分批进行以遵守单命令 10 秒限制。
2. `.dsh/.credentials.yaml` 及 Harness `credentials.json` 按任务要求「只列名不读值」，未记录任何凭证值；cc-switch.db 的 `settings_config` 内 key 仅提取 JSON 键名，未读值（统一脱敏）。
3. `.dsh/sessions/`、`.dsh/storages/`、t3 的日志（*.ndjson）、sqlite（statev2.sqlite 等）、`skills/` 正文、acp-auth-*.json 缓存内容未深入读取——不属本次配置盘点范围；acp-auth 缓存含 token，按脱敏原则未读取。
4. `providers` 下 antigravity 内置目录中其余 SKILL.md（native_swarm、plugin、permissioned-github 等约 10 个）及 swarm README 未逐字全读；本报告引用的 t3 规则已列于 0.3 表。
5. DeepSeek Harness 的 `Documents` 工作区为空（仅目录本身），无用户级 AGENTS.md / CLAUDE.md / GEMINI.md；Harness 顶层未见独立 AGENTS.md / CLAUDE.md（已用 find 探测规则文件名，命中仅为插件市场 README）。
6. 所有命令均为只读查询（ls / find / grep / python -I 读取 / sqlite mode=ro），未运行任何写操作；报告文件是本次唯一写入。

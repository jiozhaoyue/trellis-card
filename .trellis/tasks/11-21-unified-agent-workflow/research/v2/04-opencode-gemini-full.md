# OpenCode 与 Gemini CLI 配置全量重扫报告（v2）

- 报告编号：04
- 扫描时间：2026-11-21
- 扫描性质：**只读探查**，未修改、删除任何被盘点文件；唯一写入为本报告文件
- 全读铁令执行情况：凡规则/说明类文件（`AGENTS.md`、`GEMINI.md`）均已用 Read 工具读取全文至末行，非仅读开头

---

## 一、探测清单（路径均实测，未命中如实记录）

| 目标路径 | 结果 | 实测命令 |
| --- | --- | --- |
| `C:/Users/caocaobi/.config/opencode/` | 命中，含 3 文件 | `ls -la "C:/Users/caocaobi/.config/opencode/"` |
| `C:/Users/caocaobi/.opencode/` | **未命中**：`No such file or directory`（复核上次未命中，属实） | `ls -la "C:/Users/caocaobi/.opencode/"` |
| `C:/Users/caocaobi/.gemini/` | 命中，含多文件与多子目录 | `ls -la "C:/Users/caocaobi/.gemini/"` |
| `C:/Users/caocaobi/AppData/Local/ai.opencode.desktop` | **未命中**：`No such file or directory` | `ls -d .../AppData/Local/ai.opencode.desktop` |
| `C:/Users/caocaobi/AppData/Roaming/ai.opencode.desktop` | 命中（GUI 配置直接散在根目录，**无 userData 子目录**） | `ls -la .../Roaming/ai.opencode.desktop` 与 `ls -la .../userData/` |

---

## 二、`.config/opencode/` 全文（3 文件，key 脱敏）

### 2.1 `C:/Users/caocaobi/.config/opencode/AGENTS.md`（全文 10 行，已读至第 10 行末）

来源标记：`<!-- IRON-RULE:REPORT-ALL-WRITES v1 (2026-11-11 用户铁律，禁止删除) -->`（第 1 行）。

逐条规则提炼（出处：该文件对应行号）：

1. **铁律 0：任何配置写入与工具调用，必须全程出声（不可静默）**（第 2 行）。
2. 第 4 行：禁止静默工具调用——只要使用工具，同一条回复必须包含可读文本，说明「正在做什么、看到什么、下一步」，不得只发工具调用。
3. 第 5 行：写任何 `AGENTS.md` / `GEMINI.md` / harness 配置前，必须先文字报备**绝对路径**、要改的内容、原因。
4. 第 6 行：写完必须立刻文字汇报实际写入结果、关键 diff 摘要，并**读回校验**（grep 到标记）。
5. 第 7–8 行：适用范围为 pi / Codex / Gemini / Cursor / Copilot / OpenCode / DeepSeek 等全部 harness 指令文件；**不含 Claude 类**（`CLAUDE.md` / `~/.claude/**`）。
6. 第 9 行：违反本条视为任务未完成；宁可不改，也不静默改。
7. 第 10 行：以 `<!-- /IRON-RULE:REPORT-ALL-WRITES -->` 结束标记收尾。

### 2.2 `C:/Users/caocaobi/.config/opencode/opencode.json`（全文 66 行，已读至末行）

结构与关键项（出处：该文件对应行号）：

- 第 2–4 行：`plugins` 数组载入单个插件 `D:/Repo/Harness-repo/opencode/plugins/max-effort-gate`。
- 第 5–12 行：`mcp` 配置——`servers` 为空对象；另有 `everything` 项，`type=remote`、`url=http://127.0.0.1:8285/`、`enabled=true`（注意该项写在 `mcp` 层级而非 `servers` 内）。
- 第 13–14 行：`provider` 下唯一 provider 为 `opencodego`。
- 第 15–17 行：`npm=@ai-sdk/openai-compatible`、`name=OpenCode Go`、`baseURL=https://opencode.ai/zen/go/v1`。
- **第 19 行：`apiKey` = `oc_sk_ff`+已脱敏**（原值已按铁律遮蔽，仅保留前 8 字符 `oc_sk_ff`），另 `setCacheKey=true`（第 20 行）。
- 第 22–45 行：模型 `deepseek-v4.1-flash`——`context=1000000`、`output=384000`；输入模态 text+image、输出 text；`reasoning=true`；4 档 variants：`low/medium/high/max` 对应 `reasoningEffort` 同名值（第 39–44 行）。
- 第 46–62 行：模型 `hy4-flash-free`——`context=1048576`、`output=65536`；输入模态 text+image、输出 text；`reasoning=true`；**无 variants 配置**（与 deepseek 模型的关键差异）。
- 两模型均由同一 provider `opencodego` 提供，共用同一 baseURL 与 apiKey。

### 2.3 `C:/Users/caocaobi/.config/opencode/service.json`（全文 3 行，已读至末行）

- 第 2 行：`password` = `lzEawJUd`+已脱敏（前 8 字符 `lzEawJUd`，其余遮蔽）。用途推测为本地服务连接口令，报告不作越界断言。

---

## 三、`.gemini/GEMINI.md` 全文逐条提炼（40 行，已读至第 40 行末）

文件末行实测 `wc -l` = 40 行（命令：`wc -l "C:/Users/caocaobi/.gemini/GEMINI.md"`），全文已读。

### 3.1 铁律区块（第 1–10 行，与 OpenCode AGENTS.md 同源）

来源标记同为 `IRON-RULE:REPORT-ALL-WRITES v1 (2026-11-11 用户铁律，禁止删除)`（第 1 行），逐条内容与 2.1 完全一致：全程出声（第 4 行）、写前报备绝对路径/内容/原因（第 5 行）、写完汇报并读回校验（第 6 行）、适用 harness 清单且排除 Claude 类（第 7–8 行）、违反即未完成（第 9 行）、结束标记（第 10 行）。

### 3.2 Global Agent Guidelines（第 12–21 行）

- 第 12 行标题 `# Global Agent Guidelines`。
- 第 14–16 行 **问答交互规范 (Interactive Ask Question Mandate)**：遇需用户决策/澄清/确认配置/选择技术路线/任何需用户输入时，**必须使用交互式问答工具 `ask_question`**，严禁纯文本让用户手动打字回复（第 15 行）；每次提问必须**聚合多个问题**，一次性呈现（第 16 行）。
- 第 18–21 行 **代码编辑与文件修改规范 (Strict Diff & Prohibit Command Writing Mandate)**：
  - 第 19 行：修改任何现有文件**必须且只能**调用 `replace_file_content` 做精准局部块级替换（diff），严禁大面积重写或整文件覆盖。
  - 第 20 行：**绝对禁止**用终端命令（`run_command`、PowerShell、bash、`node -e`、`python -c`、`echo`、`cat <<EOF`、重定向 `>`/`>>`、文件系统 API 脚本等）直接修改/创建/写入项目源码、配置与数据文件。
  - 第 21 行：所有代码变动必须有明确 diff 记录以便审查与回滚。

### 3.3 NONBLOCK-EXEC-RULES v1（第 23–39 行）

来源标记 `<!-- NONBLOCK-EXEC-RULES v1 （用户强制指令写入，任何会话必须遵守） -->`（第 23 行），标题「命令执行铁律：非阻塞 / 全并行 / 单命令 10 秒硬上限」（第 24 行），逐条：

1. 第 26 行：禁止阻塞式前台运行长任务（构建、安装 npm/pnpm/pip/uv/cargo/dotnet/pipx、测试、下载、全盘扫描、镜像拉取、编译、打包）。
2. 第 27 行：一切命令并行——多个独立操作必须在同一消息一次性并行发出（多 tool call / Promise.all / 后台齐发），禁止逐个串行等待。
3. 第 28 行：单条命令硬上限 10 秒，超时即失败，须缩小范围（限定目录、`-Depth`、`--filter`、分片）后重跑，禁止原样重试。
4. 第 29–32 行：长任务必须后台化——Windows 用 `Start-Process -NoNewWindow -RedirectStandardOutput/Error` 或 `Start-Job`；*nix 用 `nohup ... &` / `setsid` / `--detach`；拿 PID 立刻返回，只读日志尾部，绝不等待进程结束。
5. 第 33 行：禁止等待型命令——`Start-Sleep` / `sleep` / `timeout` / `ping -t` / `tail -f` / `watch` / 轮询循环一律禁用；需等待时交回用户或放进后台任务。
6. 第 34 行：禁止递归全盘扫描——不得对用户主目录/盘根做无界 `-Recurse`，须限定目录 + `-Depth` + `-ErrorAction SilentlyContinue`，或改用索引/glob 工具。
7. 第 35 行：禁止探索性 `--help` / 重复探测；已知信息不重复查询，文档只读一次。
8. 第 36 行：超时即失败，不是重试信号；先降级范围或换思路，不得盲目重复同一命令。
9. 第 37 行：耗时不可预估的操作先声明——确需长时间同步执行，必须先告知用户并取得同意，否则默认后台化。
10. 第 39 行：以 `<!-- /NONBLOCK-EXEC-RULES -->` 收尾。

---

## 四、`.gemini/settings.json` 全文（63 行，已读至末行）

出处：`C:/Users/caocaobi/.gemini/settings.json`

- 第 2–6 行 `security.auth.selectedType = "gemini-api-key"`：认证方式为 Gemini API key。
- 第 7–35 行 `mcpServers`，共 3 个：
  1. `tavern-surfaces`（第 8–16 行）：命令 `C:\Users\caocaobi\.mcpcell\bin\mcpcell-run.exe`，参数 `-- python D:/Repo/Tavern-repo/tavern-harness/mcp/tavern-surfaces.py`，`timeout=60000`。
  2. `figma`（第 17–27 行）：同一 `mcpcell-run.exe`，参数指向 `C:\nvm4w\nodejs\node.exe` 执行 `C:\Users\caocaobi\.mcpcell\wrappers\figma-shim.mjs`，带 `--stdio --image-dir C:\Users\caocaobi\.mcpcell\figma-images`。
  3. `tinyfish`（第 28–34 行）：HTTP MCP，`X-API-Key` 取自环境变量 `${TINYFISH_API_KEY}`（仅引用变量，非明文 key），`httpUrl=https://agent.tinyfish.ai/mcp?source=tinyfish_cli&client=gemini-cli`，`timeout=60000`。
- 第 36–62 行 `hooks`：
  - `BeforeTool`（第 37–49 行）：matcher `^run_shell_command$`，hook `impeccable-session`，type=command，在目标脚本存在时执行 `impeccable.cmd hook`，`timeout=5000`。
  - `AfterAgent`（第 50–61 行）：hook `impeccable-completion`，执行同一 `impeccable.cmd hook`，`timeout=30000`。
  - 两 hook 脚本路径均为 `C:\Users\caocaobi\.gemini\skills\impeccable\scripts\impeccable.cmd`（第 44、56 行）。

### 4.1 `.gemini/.env` 变量名（值已脱敏）

- 实测命令：`grep -oE '^[A-Za-z_][A-Za-z0-9_]*=' "C:/Users/caocaobi/.gemini/.env"`，仅提取变量名、未读取值。
- 命中变量：`GEMINI_API_KEY`、`GEMINI_MODEL`、`GOOGLE_GEMINI_BASE_URL`（均来自 `C:/Users/caocaobi/.gemini/.env`）。

---

## 五、`.gemini/antigravity/` 子目录结构总览（仅列结构，不深挖 native_swarm）

出处：`ls -la "C:/Users/caocaobi/.gemini/antigravity/"` 与 `find ... -maxdepth 4 -iname '*swarm*'`。

顶层条目：

- 目录：`.ide-proxy`、`annotations`、`bin`、`brain`、`builtin`、`cache`、`context_state`、`conversations`、`crashes`、`daemon`、`html_artifacts`、`implicit`、`knowledge`、`lib`、`log`、`mcp`、`persistent_terminals`、`plugin_data`、`presence`、`sidecar_data`、`voice_chats`、`worktrees`。
- 文件：`agyhub_summaries_proto.pb`、`antigravity_state.pbtxt`、`conversation_summaries.db`、`custom_models.json`、`custom_plan_v1.json`、`installation_id`、`mcp_config.json` 及两个 `mcp_config.json.bak-*`、`pricing_ledger_v1.json`/`.bak.json`、`token_usage_archive_v1.json`/`.bak.json`、`token_usage_archive_v2.json`/`.bak.json`。
- 符号链接：`cli.log -> log/cli-20261116_120715.log`；`skills -> /c/Users/caocaobi/.gemini/config/skills`。

swarm 相关位置（仅定位，内容留给 06 号专组）：

- `C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm`（本轮明确要求不深挖）、`builtin/skills/swarm_monitor`、`swarm_narrator`、`swarm_pane`。
- `C:/Users/caocaobi/.gemini/antigravity/builtin/plugins/swarm`。
- `C:/Users/caocaobi/.gemini/antigravity/plugin_data/swarm`、`sidecar_data/swarm`、`sidecar_data/swarm/swarm_board`。
- 另有 8 处 `brain/<uuid>/.system_generated/swarm`（按约未进入其中）。

`builtin/` 子结构：`keep.txt`、`plugins/`、`skills/`；`skills/` 下列 15 项：`agy-customizations`、`antigravity_guide`、`automation`、`generative_ui`、`mcp-app-development`、`migrate-agent-settings`、`migrate-workflows`、`native_swarm`、`permissioned-github`、`plugin`、`run-workflow`、`swarm_monitor`、`swarm_narrator`、`swarm_pane`、`ui-plugin-navigation`。

---

## 六、OpenCode GUI（`ai.opencode.desktop`）配置全文

出处目录：`C:/Users/caocaobi/AppData/Roaming/ai.opencode.desktop/`（无 `userData` 子目录，配置直接位于根）。以下文本文件均已 Read 全文：

1. `Local State`：Electron 级配置——`os_crypt.audit_enabled=true`，`os_crypt.encrypted_key` = `RFBBUEkB`+已脱敏（前 8 字符 `RFBBUEkB`，其余遮蔽）；`uninstall_metrics.installation_date2="1794845246"`。
2. `Preferences`（57 字节）：仅 `{"spellcheck":{"dictionaries":["en-US"],"dictionary":""}}`。
3. `opencode.settings`（134 字节）：`firstLaunchOnboardingComplete=true`、`windowIds=["0423adce-d335-4c15-b486-aef1a9d34d3e"]`、`backgroundColor="#121212"`。
4. `window-state-0423adce-d335-4c15-b486-aef1a9d34d3e.json`（137 字节）：`x=183, y=31, width=634, height=632`、`displayBounds=1280x800`、`isMaximized=true`、`isFullScreen=false`。
5. `cli/2.3.2-x64/` 内含 `opencode-cli.exe`——GUI 捆绑的 OpenCode CLI 版本为 **2.3.2-x64**（出处：`ls .../cli/2.3.2-x64/`）。

其余为二进制/缓存类（DIPS、drafts.sqlite、GPUCache、Network、各 Cache 目录等），非配置文本，未做全文读取。

---

## 七、关键结论汇总

1. OpenCode CLI 全局配置 provider 为 `opencodego`，底层走 `@ai-sdk/openai-compatible` + `https://opencode.ai/zen/go/v1`，含 deepseek-v4.1-flash 与 hy4-flash-free 两模型，共用脱敏 apiKey（`oc_sk_ff`+已脱敏）——出处：`C:/Users/caocaobi/.config/opencode/opencode.json:13-62`。
2. hy4-flash-free 上下文 1048576、输出 65536，无 variants；deepseek-v4.1-flash 上下文 1000000、输出 384000，含 4 档 reasoningEffort——出处同上 `:23-62`。
3. OpenCode 与 Gemini 双端均写入同源「铁律 0：全程出声」规则，且明确排除 Claude 类文件——出处：`C:/Users/caocaobi/.config/opencode/AGENTS.md:1-10` 与 `C:/Users/caocaobi/.gemini/GEMINI.md:1-10`。
4. Gemini 侧新增两组强规则：`ask_question` 聚合提问 + `replace_file_content` 强制 diff/禁命令行写文件（`GEMINI.md:14-21`），以及 NONBLOCK-EXEC-RULES v1 的非阻塞/全并行/10 秒上限（`GEMINI.md:23-39`）。
5. Gemini settings 认证为 `gemini-api-key`，挂 3 个 MCP（tavern-surfaces、figma、tinyfish）与 2 个 impeccable hook（`settings.json:2-62`）。
6. `C:/Users/caocaobi/.opencode/` 实测不存在（复核上次未命中属实）——本轮已精确探测。
7. GUI 位于 Roaming 而非 Local，且**无 userData 子目录**，关键配置为 4 个 json/文本文件 + 捆绑 CLI 2.3.2-x64。
8. native_swarm 位于 `antigravity/builtin/skills/native_swarm`，按约仅列结构、未深挖，留给 06 号专组。

---

## 八、未覆盖 / 缺口（gaps）

- `C:/Users/caocaobi/.opencode/`：路径不存在，无法盘点（已实测记录）。
- `AppData/Local/ai.opencode.desktop`：路径不存在，GUI 仅有 Roaming 一份。
- GUI `userData` 子目录：不存在，实际配置位于应用根，已按实际结构盘点。
- `.gemini/antigravity/native_swarm` 及其 8 处 `brain/*/.system_generated/swarm`：按约仅定位不深挖，交 06 号专组。
- GUI 的 `drafts.sqlite`、`DIPS`、`*.db`、Cache 等二进制文件未做全文读取（非文本配置）。
- `opencode.json` 中 `everything` MCP 写在 `mcp` 顶层而非 `servers` 内，是否为有效配置需运行状态验证，本只读报告不作断言。

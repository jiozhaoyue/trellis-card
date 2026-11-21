# 09 · Harness-repo（治理中控）全量全读报告

- 盘点根目录：`D:/Repo/Harness-repo/`（git 仓库，分支 HEAD，主分支 main）
- 盘点性质：**只读探查**，未修改/删除任何被盘点文件；唯一写入为本文
- 全读方式：所有 AGENTS.md / CLAUDE.md / copilot-instructions.md / SKILL.md / 规则说明类文件均用 Read 工具逐行读完全文（长文分段），未出现只读开头 30 行的情况
- 单条命令约束：所有前台命令均为瞬时返回的 `ls` / `find -maxdepth` / `wc` / `grep` / `for` 小范围枚举，无一条超过 10 秒；未使用全盘递归扫描
- 敏感信息：对全部目标文件执行了 `grep -rniE "api[_-]?key|token|secret|password|Bearer |ghp_|sk-"`，仅命中 `SKILLS/everything-search/config/search.json:32` 的空 `password` 字段与 `scripts/harness.ps1:15` 的变量名 `-Tokens $Rest`，**未发现任何真实凭据**，故本报告无需要脱敏的 key/token
- 只读核验：盘点结束执行 `cd /d/Repo/Harness-repo && git status --short` 回看，发现该仓库**本来就存在多处未提交改动**（`.gitignore`、`.vscode/mcp.json`、`AGENTS.md`、多个 `scripts/*.ps1` 被标记 M，`.agents/`、`.codex/` 为未跟踪）。本次盘点全程仅用 `ls`/`find -maxdepth`/`wc`/`grep`/`Read` 只读操作，未写入该仓库任何文件；这些改动是盘点前既已存在的状态，特此如实记录，避免误判。

---

## 0. 路径实测清单（先探测，不猜测）

任务点名的全部目标路径均实测存在：

| 目标 | 实测结果 | 行数 |
| --- | --- | --- |
| `AGENTS.md` | 存在 | 32 |
| `CLAUDE.md` | 存在 | 5 |
| `.github/copilot-instructions.md` | 存在 | 33 |
| `.github/skills/` 下 SKILL.md | 存在 8 个实体 + 1 个符号链接（everything-search） | 见第 3 节 |
| `antigrivity/AGENTS.md` | 存在 | 48 |
| `claude/AGENTS.md` | 存在 | 26 |
| `codex/AGENTS.md` | 存在 | 26 |
| `zcode/AGENTS.md` | 存在 | 26 |
| `zcode/max-effort-gate.mjs` | 存在 | 49 |
| `scripts/distribute-agy-config.ps1` | 存在 | 144 |
| `scripts/distribute-harness.ps1` | 存在 | 112 |
| `scripts/harness.ps1` | 存在 | 30 |
| `.trellis/` | 存在，治理型结构完整 | 见第 6 节 |
| `opencode.json` | 存在 | 9 |

探测命令（均已执行）：
- `ls -la /d/Repo/Harness-repo/`（根目录全貌）
- `ls -la /d/Repo/Harness-repo/.github/`、`/.github/skills/`、`/scripts/`、`/.trellis/`
- `for d in antigrivity claude codex zcode; do ls -la .../ | grep -Ei "AGENTS|max-effort|\.mjs|\.md"; done`
- `for f in antigrivity/AGENTS.md claude/AGENTS.md codex/AGENTS.md zcode/AGENTS.md zcode/max-effort-gate.mjs opencode.json; do [ -f ... ]; wc -l ...; done`
- `find /d/Repo/Harness-repo/.github/skills -type f -name "SKILL.md"`（列出 9 个）
- `find /d/Repo/Harness-repo/.trellis -maxdepth 4 -type f` 与 `-maxdepth 3 -type d`

**探测不中清单：无**——任务点名文件全部命中。唯一需要注意的事实偏差见第 9 节"事实校正"。

---

## 1. 根 AGENTS.md —— CyberDomain 工作区规则（全文逐节提炼）

出处：`D:/Repo/Harness-repo/AGENTS.md`

1. **Scope（第 3–4 行）**：本文件定义由 Copilot 兼容代理共享的工作区级行为。
2. **Core Rules（第 6–13 行）**：
   - 以 `.github/copilot-instructions.md` 为首要治理来源（第 7 行）。
   - Skills 从 `.github/skills/<name>/SKILL.md` 自动发现（第 8 行）。
   - 高风险操作使用 ALLOW/DENY 审批闸门（第 9 行）。
   - 优先工作区级配置，最小化项目级覆盖（第 10 行）。
   - 核心工程原则遵循 `docs/harness/core-principles.md`：Plan before code、Specs injected、Persist everything（第 11 行）。
   - 思维指南指向 `docs/harness/cross-layer-contract.md`、`code-reuse-guard.md`、`subagent-dispatch-guard.md`（第 12 行）。
   - **子代理边界**：子代理禁止执行 `git commit` / `git push` / `git merge`（第 13 行）。
3. **Layering（第 15–18 行）**：工作区层 `.github/`、`.vscode/`；用户层 `%APPDATA%/Code/User/prompts`；项目级覆盖可选且应最小化。
4. **Everything 检索默认策略（第 20–31 行，由 `scripts/harness.ps1 everything-search register` 托管、禁止手改的块）**：本机找文件优先调用 `everything` MCP（`search_in_folder` / `search_everywhere` / `grep`）；已知目录用 `search_in_folder`，未知路径先 `search_everywhere` 再收窄；MCP 不可用时用中控命令 `scripts/harness.ps1 everything-search search -Query "..." -Limit 20`，按 HTTP REST → `es.exe` 自动回退；任何搜索必须有上限（默认 20–30、硬上限 200），禁止无界 `Get-ChildItem -Recurse` / `find /` / `dir /s`；按正文找代码优先带行号 `grep`，不用 `content:` 扫全盘；MCP 端点 `http://127.0.0.1:8285/` 仅本机访问，禁止暴露局域网。

## 2. CLAUDE.md 与 copilot-instructions.md（全文）

### 2.1 `D:/Repo/Harness-repo/CLAUDE.md`（5 行）
SPECKIT 块（第 1–4 行）：`<!-- SPECKIT START -->` 到 `<!-- SPECKIT END -->` 之间仅一句——关于项目使用的技术、项目结构、shell 命令等重要上下文，请阅读当前计划（read the current plan）。即 CLAUDE.md 本身不承载规则，把上下文引导到"当前 plan"。

### 2.2 `D:/Repo/Harness-repo/.github/copilot-instructions.md`（33 行）
- 标题 "CyberDomain V3 - Copilot 铁律层"，含 `<magic> 铁律在线，PARDON 已就绪 </magic>`（第 1–3 行）。
- **【COPILOT 独占】Skills（第 5–7 行）**：Skills 位于 `.github/skills/`，VS Code 从 SKILL.md 的 YAML frontmatter 自动发现，无需手动注册。
- **PARDON 机制（第 9–26 行，绝对强制无例外）**：以下任一场景前必须立即调用 `vscode_askQuestions` 弹窗等待授权，不得跳过、不得用终端代替（第 11 行）：
  | 触发场景（第 13–20 行） | 说明 |
  | --- | --- |
  | 每次回复结束时（无论任务大小） | 必须弹窗询问后续任务 |
  | 读取 `-档案室/` 内任何文件 | 可能含账号令牌 |
  | 删除 / 覆盖任何文件 | 不可逆操作 |
  | 修改 `.github/` 核心配置 | 高风险治理区 |
  | 安装任何包（pip / npm 等） | 可能破坏环境 |
  | 不确定该怎么做时 | 先问，不猜 |
  - `vscode_askQuestions` 调用规范（第 22–26 行）：必须允许自由文本输入（禁止 `allowFreeformInput: false`）；必须提供 ALLOW / DENY 预设按钮；收到 ALLOW 后才执行，DENY 或无回应立即停止。
- **通用规则（第 30–32 行）**：架构、行为准则、分层读取、路径规范、`-where_continue` 同步法则见根目录 `AGENTS.md`。

---

## 3. `.github/skills/` 全部 SKILL.md 逐个全文提炼（9 个）

统一 frontmatter 惯例：`name` / `description` / `version` / `language: zh-CN` / `scope: workspace` / `owner`（harness 或 custom）/ `triggers`。

1. **`code-review/SKILL.md`（44 行）** `code-review-custom` v1.1.0：代码审查助手，激活于审查 PR/变更集、手动请求、提交前检查；工作流为代码分析（安全漏洞/性能/风格/缺失测试/文档缺口）→ 风险分级 critical/major/minor → 生成建议（原因+修复方式+示例片段）；输出四段式（关键问题/主要问题/次要建议/正向反馈）；约束：不生成无意义装饰性代码、不主动生成大段文档、结论必须给出证据位置（文件与片段）。（第 1–44 行）
2. **`harness-brainstorm/SKILL.md`（38 行）**：需求澄清与轻重分流。核心分流：简单/单点/答疑 → Inline 直接推进；复杂/跨模块/多阶段 → 进入规划模式写 PRD 与技术方案。跨层与复用自检引用 `docs/harness/cross-layer-contract.md` 与 `code-reuse-guard.md`。产出规范：目标与非目标、关键设计决策与技术权衡、验收与验证清单。（第 21–39 行）
3. **`harness-check/SKILL.md`（44 行）**：质量审计与自愈防线。先用 `git diff` / `git status` 确定变更范围；分流：机械型小问题（lint 格式、遗漏基础类型、未用导入/死分支）原地自愈并记录日志；架构与设计偏离（数据层边界违规、公共 API 格式破坏、权限校验缺失）**严禁静默魔改**，必须标注 `file:line` 上报主会话裁决；报告模板含检查文件数/自动修复项/待人工裁决/验证测试 PASS/FAIL。（第 21–45 行）
4. **`harness-retrospect/SKILL.md`（38 行）**：经验反哺规范。**必须收录**：跨模块/跨层契约、架构硬约束、高频避坑指南、公共代码规范；**禁止收录**：瞬时业务参数、单次调试琐事、空洞说教。工作流：萃取 1~3 条长期价值经验 → 按准入准则过滤裁决 → 写入文档或 Spec 索引。（第 21–39 行）
5. **`intent-alignment/SKILL.md`（46 行）**：人机意图对齐与多代理调度。意图对齐：查证前置（代码能查清的绝不提问）；用 `ask_question` 单次合并 2~4 个正交决策点、每项带 `(Recommended)` 推荐选项与权衡说明，用户确认前阻止动代码。子代理调度：适格任务（单文件/单函数编辑、模式检索、独立单测、Lint/类型修复），严禁跨模块架构/API 协议/DB Schema 改动；派发时指定轻量模型（flash/flash_lite）、携带绝对路径与 `file:line` 输出契约、明确禁止 `git commit`/`git push`；主代理抽查关键出处后合并汇报。（第 22–47 行）
6. **`pardon-approval/SKILL.md`（34 行）**：PARDON 授权。必须触发：删除/覆盖文件、修改 `.github` 核心配置、安装依赖、不确定下一步、每次认为回复应当结束时。规范：必须用 `vscode_askQuestions`，必须含 ALLOW/DENY，必须允许自由输入；**永不停止会话**——想停止必须询问用户是否结束对话且用户选 allow 才能停，否则一直等待自由输入并按其继续。（第 21–35 行）
7. **`refactor-analysis/SKILL.md`（45 行）** `refactor-analysis-custom` v1.1.0：重构助手。激活于圈复杂度过高、重复率高、性能请求、技术债治理；工作流为分析指标（圈复杂度/重复率/函数长度/参数数量/耦合度）→ 生成方案（提取方法/简化条件/拆分模块/优化依赖）→ 安全落地（小步提交/回归测试/性能对比）；指标目标：圈复杂度 ≤10、重复率 <5%、函数长度 <50 行、参数数量 ≤4；约束：保持向后兼容、不引入无关重写、变更可验证。（第 21–46 行）
8. **`test-generation/SKILL.md`（49 行）** `test-generation-custom` v1.1.0：测试生成。激活于新函数完成、重构后、手动补齐；工作流分析输入/输出/依赖/异常分支 → 生成正常/边界/错误/异常用例 → 按项目框架组织目录命名；覆盖率目标：最低 80%、关键路径 100%、错误路径 ≥90%；支持 pytest/unittest、Jest/Mocha、JUnit/TestNG；约束：不生成空壳测试、每条断言对应明确行为、优先覆盖高风险分支。（第 21–50 行）
9. **`everything-search/SKILL.md`（88 行）**——注意：`.github/skills/everything-search` 是指向 `/d/Repo/Harness-repo/SKILLS/everything-search` 的**符号链接**（`ls -la` 实测确认）。内容：Everything 本地索引检索，MCP → HTTP → CLI 三级回退；已知目录用 `search_in_folder`，未知路径 `search_everywhere`（最小 pattern 长度 2），按正文用带行号 `grep`，不用 `content:` 扫全盘；中控命令族 `scripts/harness.ps1 everything-search status/search/install -Apply`，支持 `-Query/-Path/-Sort/-Type/-Mode/-Limit/-Json`；输出 JSON 含 ok/mode/query/path/count/results/attempts；安全边界：MCP 端点仅监听 `127.0.0.1:8285` 不改 `0.0.0.0`、`read_file` 自带敏感路径黑名单、`mcp_global_search` 可收紧、结果路径是宿主机绝对路径；参考 references 四份文档与 `config/search.json`（端点唯一来源）。（第 1–89 行）

   该 skill 的参考文档也按规则文件全文读取：
   - `SKILLS/everything-search/config/agent-instructions.md`（10 行）：与根 AGENTS.md 的 Everything 块同文的托管注入块。
   - `SKILLS/everything-search/references/agent-usage.md`（29 行）：工具选择（`search_in_folder`/`search_everywhere`/`grep`/`read_file`）；调用纪律：永远带 max_results/-Limit，先收窄 folder/ext/dm，全局搜索≥2 字符，不混用 `content:` 与 `grep.pattern`，不递归遍历确认、直接问 Everything，空结果先看 folder_warning/attempts。
   - `SKILLS/everything-search/references/modes-and-fallbacks.md`（51 行）：MCP 端点取自 `MCP/everything/config/module.json`，HTTP POST JSON-RPC 仅单请求单响应不支持 SSE；HTTP REST 默认 `http://127.0.0.1:8080`、`http://127.0.0.1:80`；CLI 用 es.exe 走 Win32 IPC（Sandbox 中常见 `Error 8: Everything IPC window not found`）；auto 顺序 `mcp → http → cli`，记录 attempts；环境变量 `EVERYTHING_HTTP_URL/USER/PASS`、`EVERYTHING_MCP_URL`、`EVERYTHING_ES_PATH` 等；失败对照表含 `GLOBAL_SEARCH_DISABLED` 需改 `mcp_global_search` 为 1 或 2 后重启。

---

## 4. 四个子目录 AGENTS.md 全文提炼（重要事实：它们是 AGY 配置模板/落地副本）

出处：`D:/Repo/Harness-repo/{antigrivity,claude,codex,zcode}/AGENTS.md`

- **`antigrivity/AGENTS.md`（48 行）**：前 23 行是 TRELLIS:START/END 包裹的 **mini-trellis 记忆层说明**（第 1–23 行）：`.trellis/spec/` 持久契约先读 index.md、`.trellis/research/` 主题收件箱（README.md 不是主题）、`.trellis/workspace/` 开发者日志；记录命令 `/mini-trellis:remember`（Claude/OpenCode）、`/mini-trellis-remember`（Pi）、`$mini-trellis-remember`（Codex）；回忆用 `mini-trellis mem recall "<topic or path>"`，展开用 `mini-trellis mem read "<ref>"`；只记录已确认决策/可复用研究/会话交接，跳过普通回合与未确认猜测；新装只写笔记不自动 git commit，用 `mini-trellis doctor` 检查接线、`mini-trellis refresh --dry-run` 预览；确认更新的短序：读现有主题 → 编辑该文件 → 读回核对新规则/限制/否定 → 运行 `python3 ./.trellis/scripts/add_session.py --title ... --summary ... --topic <实际主题路径>` → 读日志检查主题链接（"Journal-only success is not topic success"）；recall 摘录已带出处且够用时直接引用停止，不要重复查找；**mini-trellis 不创建也不驱动任务**；块外编辑保留。第 25–35 行是 Antigravity 工作区配置（agy 仓群）：本仓是 agy harness 仓群根与"纯文件配置"参考实现，工作区级生效 `.agents/skills/`、`.agents/mcp_config.json`（仅 context7 默认启用，github/sequential-thinking 默认关闭）、`.agent/workflows/`（`/remember-session`）；全局层地图见 `.agents/skills/agy-context-config/SKILL.md`；**上下文预算约定：引擎钳制补丁已于 2026-11-14 按用户要求回退至原版**（方法存档在该 skill 第 2 节），如需重新应用先读备份与恢复小节；新仓群铺配置用 `scripts/distribute-agy-config.ps1 -TargetRepo <path>`。第 37–48 行是与根 AGENTS.md 逐字相同的 Everything 托管检索块。
- **`claude/AGENTS.md`、`codex/AGENTS.md`、`zcode/AGENTS.md`（各 26 行）**：三份内容**完全相同**。第 1 行标题 `# AGENTS.md`，第 3–13 行为同一段"Antigravity 工作区配置（agy 仓群）"（结构与上面 antigrivity 版第 25–35 行一致），第 15–26 行为同一 Everything 托管块。**与 antigrivity 版唯一实质差异**：上下文预算约定写作"**本机引擎钳制已改 512K（只到 512K，不追 900K/1M）；任何补丁操作前先读该 skill 的备份与恢复小节**"（claude/codex/zcode 第 12 行），而 antigrivity 版写的是"已回退原版（2026-11-14）"（antigrivity 第 34 行）。两份陈述互相矛盾（详见第 9 节）。

## 5. `zcode/max-effort-gate.mjs` 与三个分发脚本全文

### 5.1 `D:/Repo/Harness-repo/zcode/max-effort-gate.mjs`（49 行）
ZCode 启动闸门（Node.js ESM）：注释（第 1–8 行）声明目的是"非 free 的 deepseek-v4.1-flash 必须有 max 推理档可选"，检查 `~/.zcode/v2/provider_config.json` 中三个目标模型的 `optionSpecs.reasoningLevel.values` 是否含 `"max"`，任一缺失即 stderr 报错 + `exit 2`（SessionStart 拦截、禁止启动会话），**刻意 fail-closed**。
- 配置路径（第 11–12 行）：`HOME = USERPROFILE || HOME`，`CFG = ZCODE_MODEL_GATE_CFG || ${HOME}/.zcode/v2/provider_config.json`（支持环境变量覆盖）。
- 目标（第 13–17 行）：`cline-pass/deepseek-v4.1-flash`、`deepseek-v4.1-flash`、`opencodego/deepseek-v4.1-flash`。
- 第 20 行消费 stdin 避免 EPIPE；第 22–28 行读文件失败也 `exit 2`。
- 第 30–38 行取 `cfg.config.modelConfigRules.providerModelRules`，逐模型找 `modelId`，校验 `values` 为数组且含 `max`，否则收集错误。
- 第 40–49 行有错则输出中文指引并 `exit 2`，全通过输出 `{}` 并 `exit 0`。

### 5.2 `D:/Repo/Harness-repo/scripts/distribute-agy-config.ps1`（144 行）
AGY 纯文件配置分发器（无 GUI 交互）。参数（第 29–35 行）：`-TargetRepo`（必填）、`-Mode Copy|Link`（默认 Copy，Link 建目录 junction）、`-DryRun`。源固定为仓库根下 `antigrivity/`（第 38–40 行）。流程：
1. 校验目标存在与源 `.agents/` 完整（第 42–48 行）。
2. 定义 `Copy-Tree` / `Link-Tree`（第 56–71 行）。
3. 分发 skills：目标 `.agents/skills` 已存在则**按目录逐项合并**否则整树复制/link；workflows 同理复制/link `.agent/workflows`（第 73–90 行）。
4. MCP：目标 `.agents/mcp_config.json` 已存在则**保留目标版本**（提示人工复核），否则从源 stamp 并提示"github/sequential-thinking 默认 disabled"（第 92–100 行）。
5. AGENTS.md（第 102–126 行）：不存在则新建（带 UTF8 BOM）；已存在但缺 marker `# Antigravity 工作区配置` 则**追加**该节；已有则不动（强调"never overwrites target rules"）。
6. Research 主题文档（第 128–138 行）：`.trellis/research/20261114-antigravity-filebased-config.md` 不存在则从源复制。
7. 结尾提示人工复核 mcp 开关、重跑会合并 skills/workflows（第 140–143 行）。注释示例直接给出 `-TargetRepo 'D:\Repo\Harness-repo\claude'`（第 26 行）。

### 5.3 `D:/Repo/Harness-repo/scripts/distribute-harness.ps1`（112 行）
统一 Harness（Rules/Guides/Skills）分发器。参数：`-TargetRepo`、`-GlobalUser`（部署到 `%APPDATA%\Code\User\prompts`）、`-Mode Copy|Link`、`-DryRun`（第 18–24 行）。
- GlobalUser 分支（第 35–61 行）：向 `%APPDATA%/Code/User/prompts` 部署四份核心文档 `docs/harness/{core-principles,cross-layer-contract,code-reuse-guard,subagent-dispatch-guard}.md`。
- TargetRepo 分支（第 63–104 行）：创建 `docs/harness` 与 `.github/skills`；把源 `docs/harness/*.md` 全部复制到目标 `docs/harness`；只部署三件套 skills `harness-brainstorm` / `harness-check` / `harness-retrospect`（第 92 行）。
- 无参数时打印用法（第 106–111 行）。

### 5.4 `D:/Repo/Harness-repo/scripts/harness.ps1`（30 行）
中控 CLI 薄入口：参数 `$Module='all'`、`$Action='status'`、`$Rest`（第 1–9 行）；`$ErrorActionPreference='Stop'`；加载 `scripts/core/Bootstrap.ps1`（第 12–13 行）；`ConvertFrom-HarnessCli -Tokens $Rest` 解析参数后 `Invoke-HarnessCommand -Module $Module -Action $Action -Parameters $parameters`（第 15–16 行）；结果字符串直出，否则 `ConvertTo-Json -Depth 100`，PS5.1 序列化抛错时降级 `Out-String`（第 18–29 行）。core 模块实测含 `Bootstrap.ps1 / Config.psm1 / Dispatch.psm1 / Harness.psm1 / Ini.psm1 / Log.psm1 / Mcp.psm1 / Process.psm1`（`find scripts/core -maxdepth 2`）。

## 6. `.trellis` 治理型结构（实测）

出处：`find /d/Repo/Harness-repo/.trellis -maxdepth 4 -type f` 与 `-maxdepth 3 -type d` 输出。

- 顶层文件：`.developer`（内容：`name=jiozhaoyue`，`initialized_at=2026-09-01T14:02:03.748486`）、`.gitignore`、`config.yaml`。
- `config.yaml`（34 行，全文已读）：mini-trellis 配置——`session_commit_message: "[mini-trellis] journal"`；`max_journal_lines: 2000`；`session_auto_commit: false`（新装默认只写文件不自动提交）；Monorepo/Packages 段为注释示例（`packages.cli.path`、`default_package: cli`）。
- `.gitignore`（32 行，全文已读）：忽略 `.developer`、`.current-task`、`.runtime/`、`.ralph-state.json`、`.agents/`、`.agent-log`、`.session-id`、`.plan-log`、`*.tmp`、`.backup-*`、*.new、`**/__pycache__/`、`**/*.pyc`——即治理运行时状态全部本地化不入库。
- `agents/`：`check.md`（71 行）、`implement.md`（72 行）两份 channel runtime 子代理定义（全文已读）：`provider: claude`，接收 `Active task: <path>`；读取顺序均为 jsonl 清单 → prd.md → design.md → implement.md → 相关 spec；**禁止 `git commit`/`git push`/`git merge`，提交权归主会话**；check 负责取 diff、对照任务产物与 spec、机械问题原地自愈、跑 lint/typecheck、按固定报告格式汇报 `file:line`；implement 负责按 spec 实现、自测、汇报改动与开放问题，标准强调"只做 PRD 要求的，不推测扩张范围，不确定上报而非猜测"。
- `research/`：`README.md`（13 行，全文已读）——主题笔记写 `.trellis/research/<topic>.md`，可为主题目录（携带证据文件，`mini-trellis migrate` 会把 Trellis 任务折叠进去），持久契约提升到 `.trellis/spec/`，过期主题用 `git mv` 移入 `research/archive/`（SessionStart 不列 archive），`README.md` 不是主题。实测存在 `research/archive/2026-09/`。
- `spec/`：三套索引类规则文件全文已读——`guides/index.md`（97 行）：思维触发器清单（跨层/复用），AI 交叉复核的误报模式（信任边界混淆、忽略设计注释、变量误读），**每条 CRITICAL/WARNING 须对照真实代码验证，预留约 35% 误报率**，修改任何值前先 `grep` 搜索；`frontend/index.md`（39 行）与 `backend/index.md`（38 行）：指南索引均为 "To fill" 状态，规定写实际约定/代码示例/禁止模式/常见错误，文档语言为英文。guides 下另有 `code-reuse-thinking-guide.md`（223 行）、`cross-layer-thinking-guide.md`（327 行）、`mini-memory.md`（45 行）——本次仅确认存在与行数，内容未逐行全读（见 gaps）。
- `scripts/`：`add_session.py`、`get_context.py`、`get_developer.py`、`init_developer.py`、`hooks/linear_sync.py`、`common/` 下约 19 个 Python 模块（active_task/config/developer/git/git_context/io/log/packages_context/paths/safe_commit/session_context/tasks/trellis_config/types/workflow_phase 等）——本次只盘点结构，未逐行读源码（不在任务点名范围）。
- `workspace/`：`index.md`（126 行，全文已读）——跨开发者 AI 工作记录总索引；文件结构约定（workspace/index.md + {developer}/index.md + tasks/*.json + archive/ + journal-N.md）；新开发者跑 `init_developer.py`，回归开发者跑 `get_developer.py`；日志规则：每文件最多 2000 行、满了建 journal-{N+1}.md；会话记录格式含 Summary/Branch/Main Changes/Git Commits/Next Steps；会话模板；**所有文档必须用英文**。实测存在 `workspace/jiozhaoyue/{index.md,journal-1.md}`。

## 7. `opencode.json` 全文（9 行）

出处：`D:/Repo/Harness-repo/opencode.json`：仅一个 `mcp.everything` 配置项——`type: remote`、`url: http://127.0.0.1:8285/`、`enabled: true`（第 1–9 行）。即治理中控为 OpenCode 启用了与根 AGENTS.md / everything-search skill 指向同一 `127.0.0.1:8285` 本机 MCP 端点，无其他配置、无凭据。

## 8. 治理体系综合画像（基于以上全文）

1. **治理中枢三层**：工作区规则（根 AGENTS.md + copilot-instructions.md 铁律层）→ 核心原则/ contract/guard 四份 docs/harness 文档 → Skills（9 个 SKILL.md）与分发脚本，形成"规则—思维指南—技能—分发"闭环。
2. **反复出现的三条硬约束**：① 子代理绝对禁止 `git commit`/`git push`/`git merge`（根 AGENTS.md:13、subagent-dispatch-guard.md:18–23、user-agent-alignment-protocol.md:70–75、intent-alignment SKILL.md:42、两份 .trellis/agents/*.md 的 Forbidden Operations）；② 高风险操作 ALLOW/DENY 闸门（copilot-instructions.md:9–26、pardon-approval SKILL.md、根 AGENTS.md:9）；③ 检索有界、优先 Everything MCP、禁无界递归（根 AGENTS.md:20–31、antigrivity 等四份 AGENTS.md 的 Everything 块、everything-search SKILL.md 与三份 references）。
3. **人机对齐协议**：证据先行（代码能答的不问用户）、2~4 个正交决策点批量提问并带 `(Recommended)`、方案选型/重构/破坏性迁移前停等批准（user-agent-alignment-protocol.md:8–32、intent-alignment SKILL.md）。
4. **质量与经验闭环**：harness-check 机械问题自愈、设计偏差上报；harness-retrospect 只沉淀稳定规则、过滤瞬时细节（`docs/harness/core-principles.md` 五原则：`Agent = Model + Harness`、Plan before code、Specs injected、Persist everything、Incremental development、Capture learnings）。
5. **分发机制**：两条独立流水线——`distribute-harness.ps1` 分发通用规则/三件套 skills 到目标仓或用户全局 prompts；`distribute-agy-config.ps1` 以 antigrivity/ 为参考源分发 AGY 纯文件配置到新仓群（skills/workflows/mcp/AGENTS.md 节/研究主题文档），均支持 Copy/Link/DryRun，且对已有配置采取"保留/追加/合并"而非覆盖策略。

## 9. 事实校正与冲突（如实记录，非猜测）

1. **子目录性质**：任务称 `antigrivity/`、`claude/`、`codex/`、`zcode/` 为治理中控的子目录；实测这四份 AGENTS.md 内容都是"Antigravity（反重力）harness 仓群"的工作区配置（纯文件配置参考实现及其分发落地副本），由 `distribute-agy-config.ps1` 从 antigrivity/ 铺到 claude/codex/zcode。它们是**被分发的 AGY 仓群配置模板**，并非治理中控自身的运行规则。
2. **上下文预算陈述冲突**：antigrivity/AGENTS.md:34 写"引擎钳制补丁已于 2026-11-14 按用户要求回退至原版"，而 claude/codex/zcode 三份 AGENTS.md:12 写"本机引擎钳制已改 512K（只到 512K，不追 900K/1M）"。同一份被分发内容出现两种互斥陈述，属于分发后未同步或版本漂移，无法在只读范围内判定哪份为当前事实，需主人裁定。
3. **PARDON 的强制度**：copilot-instructions.md 与 pardon-approval SKILL 要求"每次回复结束时都弹窗"（第 15 行、SKILL 第 27 行），这是 Copilot/VS Code 宿主专属能力（`vscode_askQuestions`），在其他宿主（含本盘点会话）无法执行；本报告仅如实提炼，未执行任何弹窗。
4. **敏感信息**：扫描目标文件没有发现真实 key/token；唯一涉及"凭据"字样的是 `-档案室/` 读取闸门（copilot-instructions.md:16）和 everything-search `read_file` 黑名单/HTTP Basic Auth 环境变量说明（modes-and-fallbacks.md:39），均为机制描述而非凭据值，无需脱敏。

## 10. Gaps（未覆盖/未执行项，如实列出）

1. `.github/agents/` 下 10 个 `speckit.*.agent.md`、`.github/prompts/` 下 10 个 `speckit.*.prompt.md`、`.github/instructions/` 4 个 `.instructions.md` 与 `.github/instructions-library/custom/` 4 个 md、`reference-skills/` 下 README/SECURITY 等文件——实测存在（见第 0 节探测输出），但任务点名范围为"copilot-instructions.md 全文 + skills 全部 SKILL.md"，这些未逐行全读。
2. `spec/guides/code-reuse-thinking-guide.md`（223 行）、`cross-layer-thinking-guide.md`（327 行）、`mini-memory.md`（45 行）及 backend/frontend 各 5 份细则文件——仅确认存在与行数，未逐行全读。
3. `scripts/core/*.psm1`、`scripts/config|audit|bootstrap|...` 等其他脚本模块、`MCP/`、`SKILLS/everything-search/config/search.json` 全文（仅命中一处空 password 字段）——不在任务点名范围，未全文读取。
4. 本盘点为静态只读全读，未运行 `harness.ps1`、`max-effort-gate.mjs` 或任何分发脚本（运行它们需要修改文件或触发宿主闸门，违反只读约束）；对它们行为的描述均来自源码实文，而非实际执行验证。
5. 未核验 `~/.zcode/v2/provider_config.json` 的真实内容（不在仓库内且任务未点名），因此无法判定 max-effort-gate 在当前机器是否实际放行。

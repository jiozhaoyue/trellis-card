# 16 — 全机「自写脚本」候选清点报告

- 清点时间：2026-11-21
- 执行者：猫猫（只读探查，未删除/修改任何被盘点文件）
- 主人铁令：能改的自写脚本全部删除；**本次只列清单待主人批准，禁止删除任何文件**
- 判定口径（任务给定）：
  - **不算自写（官方）**：mini-trellis、`@mindfoldhq/trellis`、zcode 官方插件与官方安装体、superpowers 扩展、各 GUI 官方安装体自带。
  - **算自写**：用户或 AI 历史上手写的 hook、脚本、规则脚本。

## 0. 方法与硬约束执行说明

- 全程只读：`ls` / `head` / `grep` / `diff` / `md5sum` / `find -maxdepth`，无写操作（本报告文件除外）。
- 单条前台命令均 ≤10 秒（分片执行，无长命令、无 `sleep`/`timeout`/递归全盘扫）。
- 所有结论均附实测路径 + 命令输出或读到的文件头注释；探测不中如实列出。
- API key/token 一律脱敏：本次 `pixall-vault-key`、`auth.json`、`cap_sid` 等敏感文件**未读取内容**，不写入报告。
- agy asar 解包例外目录探测结果（命令实测）：
  - `/tmp/tmp-agy` → `MISS`
  - `/tmp/agy` → `MISS`
  - `/c/Users/caocaobi/AppData/Local/Temp/tmp-agy` → `MISS`
  - `$TEMP/tmp-agy` → `MISS`
  - 结论：**无需解包、未写任何 tmp-agy 目录**。

## 1. 已确认自写脚本候选（建议主人优先评估删除）

### 1.1 C:/Users/caocaobi/.agents/fe-design-rules.mjs —— 自写（确认）
- 功能：全局 ZCode SessionStart hook，注入「前端设计与展示产出铁律」长文本。
- 出处（头注释原文）：
  ```
  /**
   * ZCode 全局 SessionStart hook：注入「前端设计与展示产出铁律」。
   * 由 ~/.zcode/cli/config.json 的 SessionStart 事件调用（全局生效，所有项目）。
   */
  ```
- 判定：**自写**。非任何官方包自带，是用户/AI 手写的规则注入脚本（正文含「2026-11-15 用户明令」）。
- 引用点：`~/.zcode/cli/config.json` hooks.events.SessionStart 第 2 条（node 执行，timeoutMs=10000）。
- 删除风险：删除后 `config.json` 会残留一条指向不存在文件的 hook 条目；该 hook fail-open（异常静默 exit 0），**功能上删除只会失去前端设计铁律的自动注入**，不影响会话启动。需同步清理 config.json 该条目（本次不执行）。

### 1.2 C:/Users/caocaobi/.agents/skills_disabled/restore_global_skills.py —— 自写（确认）
- 功能：把 `skills_disabled/` 下 49 个被禁用技能按 `disabled_manifest.json` 搬回 `~/.agents/skills/`。
- 出处（文件内容实测）：纯 Python 脚本，硬编码 `AGENTS_SKILLS`/`DISABLED_DIR` 路径 + `shutil.move`，无官方版权头。
- 判定：**自写**。一次性维护脚本。
- 删除风险：**低**。仅手动执行时生效；删掉后无自动影响，仅失去「一键恢复禁用技能」便利。保留 `disabled_manifest.json` 即可手工恢复。

### 1.3 C:/Users/caocaobi/.claude/scripts/skillcompass-status.js —— 自写（确认）
- 功能：Claude Code 状态栏包装脚本，调用 `skills/skill-compass/scripts/hud-extra.js` 取 label 输出纯文本。
- 出处（头注释原文）：
  ```
  // SkillCompass 状态栏包装：把 hud-extra.js 的 {"label": "..."} 转成纯文本，空则输出空。
  ```
- 判定：**自写**。skill-compass 本体是官方技能（见 §3），但此包装是你自己接状态栏用的胶水脚本。
- 引用点：`~/.claude/settings.json` 第 160–161 行（statusLine.command）。
- 删除风险：**中**。`settings.json` statusLine 指向它，删除后状态栏显示为空/报错；需同步移除 statusLine 配置（本次不执行）。

### 1.4 C:/Users/caocaobi/.zcode/hooks/ 下全局钩子（全部自写，确认）
注册于 `~/.zcode/cli/config.json` hooks.events（实测引用行号）：

| 文件（绝对路径） | 功能（头注释出处） | 判定 | 删除风险 |
|---|---|---|---|
| `C:/Users/caocaobi/.zcode/hooks/delegate-project-hook.mjs` | 「全局项目钩子委托器：把事件转发给当前项目的 .zcode/hooks/<script>」，因项目级 hooks 被工作区信任门阻止而设 | 自写（确认） | **高**：SessionStart/UserPromptSubmit/PreToolUse 多处引用（config 第29/71/100/115行），是 Trellis 项目 hook 的总入口；删除会让 Trellis 的 workflow-state/subagent-context 等注入全部失效（fail-open 放行，但功能丢失） |
| `C:/Users/caocaobi/.zcode/hooks/goal-continuation.mjs` | 「全局 Stop hook：会话目标未完成时阻止收尾，驱动继续工作」，依据 ZCode Stop 事件 stdout `continue:true` schema | 自写（确认） | 中：Stop 事件引用（config 第131行），删除后 Goal 未完成时不再自动续命；另有 `goal-continuation.mjs.bak-20261031` 备份 |
| `C:/Users/caocaobi/.zcode/hooks/model-time-gate.mjs` | 「ZCode 时段闸：按本地时钟在锁定时段把 deepseek-v4.1-flash 从可选模型移除并设 enabled:false」 | 自写（确认） | 中：UserPromptSubmit 引用（config 第85行），删除后失去按时段锁模型功能；状态文件 `model-gate-state.json` 会残留 |
| `C:/Users/caocaobi/.zcode/hooks/delegate-project-hook.mjs.bak-20261031`、`goal-continuation.mjs.bak-20261031` | 上述两脚本 2026-10-31 备份 | 自写（备份件） | 低：备份文件，无引用 |
- 判定依据（任务点名的归属问题）：四者路径均在 `C:/Users/caocaobi/.zcode/hooks/`（用户目录），**不在 zcode 官方安装目录**（官方插件缓存边界实测为 `~/.zcode/cli/plugins/cache/zcode-plugins-official/`，`~/.zcode/preinstalled-tools/production/`）。按任务标准「zcode 官方安装目录内=官方，用户目录或项目目录=自写或存疑」→ **全部自写**。头注释里的「注册于全局配置」也自证是用户侧行为，非官方随包分发。

### 1.5 D:/Repo/Github-repo/zcode-patch/ 下 ZCode 打补丁脚本 —— 自写（确认）
- 路径（实测列目录）：`D:/Repo/Github-repo/Private/zcode-patch/`
- 文件：
  - `goal_resume/zcode_3.10.2_goal_resume.py`（12920 B）—— 头注释「ZCode Goal 断链自动续跑补丁（3.10.2）」，直接 patch `zcode.cjs`
  - `log_guard/zcode_3.9.1_log_guard.py`（15696 B）
  - `open_effort/zcode_3.8.1_open_effort.py`、`zcode_3.9.1_open_effort.py`、`zcode_3.10.1_open_effort.py`、`zcode_3.10.2_open_effort.py`（约 11–12 KB 各）
- 判定：**自写**。是用户自己写的 ZCode 官方 asar/cjs 逆向补丁脚本（README 明确写「打补丁/--revert 还原/升级会覆盖」），非官方。
- 删除风险：**高（仅限仓库内文件）**：删掉这些脚本不会影响已打过补丁的运行中 ZCode（补丁已写入安装目录），但失去再次打补丁/还原的能力。注意：本仓是 git 仓库，删除前有版本历史可回溯。

### 1.6 D:/Repo/Harness-repo/scripts/ 下自写运维脚本 —— 自写（确认）
- 路径与出处（头注释实测）：
  - `distribute-agy-config.ps1`（6048 B）：「Distributes the Antigravity (agy) file-based workspace config from the antigrivity reference repo to a target repository」
  - `distribute-harness.ps1`（4368 B）：「Distributes unified AI Engineering Harness (Rules, Guides, Skills) to target repositories or user global profile」
  - `harness.ps1`（797 B）：纯 PowerShell 分发入口脚本
- 判定：**自写**（仓库 `D:/Repo/Harness-repo` 是用户自己的 harness 配置仓库，非任何官方安装体；脚本无官方版权头）。
- 删除风险：**中**：删除后失去批量分发 harness 配置的能力；对已分发到各仓的文件无运行期影响。

### 1.7 skill-router 内嵌配置（非独立文件，提示项）
- `C:/Users/caocaobi/.claude/hooks/ccg/skill-router.js` 第 15 行内嵌 `routing = JSON.parse(...)` 含 `installDir`、模型名（gemini/grok 等）与前端/后端偏好——这是 CCG 框架安装体写入的本地配置，不是手写字面量，**不单列为自写文件**（CCG 整体见 §3）。

## 2. 用户/项目目录里的 Trellis 官方 hook 副本 —— 官方（不算自写）

- 路径：`D:/Repo/Github-repo/Pubilc/trellis-card/.zcode/hooks/` 及下述多仓同名目录：
  - `inject-shell-session-context.py`（10183 B）
  - `inject-subagent-context.py`（39437 B）
  - `inject-workflow-state.py`（19442 B）
  - `session-start.py`（35346 B）
- 官方来源（实测找到模板母本）：
  - `C:/Users/caocaobi/AppData/Roaming/npm/node_modules/@mindfoldhq/trellis/dist/templates/shared-hooks/` 下有同名四件套（inject-workflow-state.py 18042 B 等）。
- 版本差异实证（命令 `md5sum` 对比 inject-workflow-state.py）：
  - 本仓：`08fc4ffcc4f8e481bfbe20f5059c425b`
  - 官方模板：`079769a0f654ecfa4179e2e3c7a64583`
  - `diff` 显示差异是新增 CLAUDE_PROJECT_DIR 检测顺序修复、task_error breadcrumb、platform 注释更新等——即「官方模板 + 本地 bug 修复」，**主体属 Trellis 官方框架分发，不按自写计**（任务明确 mini-trellis/@mindfoldhq/trellis 不算自写）。若主人希望严格，可另行决定是否把本地改动回推上游。
- 同名 hook 还出现于（实测列目录）：
  - `D:/Repo/Github-repo/Private/BingRewards/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/Dark-viewer/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/Display-preset/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/EAappEmulater/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/Fantiadl/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/Hanime1-improve/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/Linuxdo-fav/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/bar-qd/.zcode/hooks/`
  - `D:/Repo/Github-repo/Pubilc/southplus-script/.zcode/hooks/`
- 删除风险：若误删会破坏各仓 Trellis 工作流状态注入（本仓由 §1.4 的 delegate-project-hook 转调）。归为官方，不建议纳入自写删除清单。

## 3. 官方安装体/技能自带脚本 —— 官方（不算自写）

- `C:/Users/caocaobi/.agents/skills/impeccable/scripts/`：`impeccable`、`impeccable.cmd`、`live-browser.js`（579729 B）、`modern-screenshot.umd.js` 等，带 `VERSION`、`engine-checksums.txt`、`command-metadata.json` —— 官方技能安装包。
- `C:/Users/caocaobi/.agents/skills/skill-compass/`：带 `.claude-plugin/`、`LICENSE`、`CHANGELOG.md`、`SECURITY.md`、`CONTRIBUTING.md` —— 官方技能安装包（其 scripts/hud-extra.js 为官方自带）。`~/.agents/.skill-lock.json` 记录各技能 sourceUrl（如 `anthropics/skills`、`wshobson/agents` 等 GitHub 源）。
- `C:/Users/caocaobi/.claude/hooks/ccg/*.js`（session-start.js、skill-router.js、subagent-context.js、task-utils.js、workflow-state.js）：CCG 框架安装体自带（头注释「CCG Session Start Hook」等；配套 `~/.claude/.ccg/config.toml`、`engine/`、`prompts/` 与 `~/.claude/commands/ccg/`、`~/.claude/agents/ccg/`），`package.json` 为 `{private:true,type:commonjs}` —— 官方框架，**不算自写**。
- `C:/Users/caocaobi/.claude/bin/codeagent-wrapper.exe`（5707264 B）：CCG/官方 wrapper 二进制，非脚本。
- Codex hooks（`~/.codex/hooks.json`）：只引用 `~/.agents/skills/impeccable/scripts/impeccable` hook（PostToolUse/Stop），属官方技能命令；`~/.codex/hooks/` 与 `~/.codex/scripts/` 目录**实测不存在**（`ls` 报 No such file or directory）。

## 4. skills_disabled 目录性质说明（任务点名）

- `C:/Users/caocaobi/.agents/skills_disabled/` 下 49 个目录（lark-*、azure-*、apache、nginx、math、sympy 等）是**官方/第三方技能包被禁用后的存放处**（`disabled_manifest.json` timestamp 2026-09-23，记录 source=`C:/Users/caocaobi/.agents/skills`），其内 `lark-sheets/scripts/*.py`、`lark-slides/scripts/*.py` 等脚本属技能包自带，**不算自写**（深度≤3 扫描结果见 §1.2 同批命令输出）。
- 唯一自写项：`restore_global_skills.py`（见 §1.2）。

## 5. 探测清单与未命中记录（严禁猜测，如实列出）

已实测且未发现额外自写 hook 的路径：
- `~/.claude/hooks/` 顶层只有 `ccg/` 子目录（无散落脚本）；`~/.claude/bin/` 只有 codeagent-wrapper.exe。
- `~/.codex/hooks/`、`~/.codex/scripts/` → 不存在（MISS）。
- `D:/Repo/Harness-repo/.zcode/hooks/` → 不存在（MISS）。
- `D:/Repo/Github-repo/Pubilc/trellis-card/scripts/` → 不存在（MISS；仓内 scripts 仅在各业务子项目）。
- 临时解包目录 `/tmp/tmp-agy`、`/tmp/agy`、`$TEMP/tmp-agy` → 全部 MISS（无需解包）。

覆盖范围内的业务仓 scripts（抽样头注释判为项目开发脚本，非 AI hook，不纳入「自写 hook」清单，但若主人要清理自写脚本可自行评估）：
- `D:/Repo/Github-repo/Pubilc/Dark-viewer/scripts/`（build-crx.js 等，头注释「本地零依赖产出 CRX3」）
- `D:/Repo/Github-repo/Pubilc/MNPDB-website/scripts/`（check_external_links.mjs 等，头注释「外链死链巡检 M1-4」）
- `D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB/scripts/edge/`、`Display-preset/scripts/wsl-x11-smoke.sh`、`Fantiadl/scripts/{install.ps1,install.sh,postinstall.js}`、`env-sync/scripts/`（仅 __pycache__）
- 上述均属各业务项目自身工程脚本（人工开发产物），非「AI 历史手写的 hook/规则脚本」，按任务口径不计入删除候选。

## 6. 汇总清单（待主人批准，本次未删除任何文件）

| # | 绝对路径 | 功能一句话 | 判定 | 删除风险 |
|---|---|---|---|---|
| 1 | C:/Users/caocaobi/.agents/fe-design-rules.mjs | 注入前端设计铁律的 SessionStart hook | 自写 | 低（失去铁律注入，残留 config 条目） |
| 2 | C:/Users/caocaobi/.agents/skills_disabled/restore_global_skills.py | 恢复 49 个禁用技能的一次性脚本 | 自写 | 低 |
| 3 | C:/Users/caocaobi/.claude/scripts/skillcompass-status.js | 状态栏包装脚本 | 自写 | 中（statusLine 引用） |
| 4 | C:/Users/caocaobi/.zcode/hooks/delegate-project-hook.mjs | 全局 hook 委托器（转调项目 hook） | 自写 | 高（Trellis 注入总入口） |
| 5 | C:/Users/caocaobi/.zcode/hooks/goal-continuation.mjs | Stop 事件目标续命 | 自写 | 中 |
| 6 | C:/Users/caocaobi/.zcode/hooks/model-time-gate.mjs | 按时段锁模型 | 自写 | 中 |
| 7 | C:/Users/caocaobi/.zcode/hooks/*.bak-20261031（2 个） | 4/5 的备份 | 自写 | 低 |
| 8 | D:/Repo/Github-repo/Private/zcode-patch/goal_resume/zcode_3.10.2_goal_resume.py | ZCode 目标续跑补丁 | 自写 | 高（失去再打补丁/还原能力） |
| 9 | D:/Repo/Github-repo/Private/zcode-patch/log_guard/zcode_3.9.1_log_guard.py | ZCode 日志守卫补丁 | 自写 | 高（同上） |
| 10 | D:/Repo/Github-repo/Private/zcode-patch/open_effort/zcode_3.8.1/3.9.1/3.10.1/3.10.2_open_effort.py（4 个） | ZCode effort 档补丁 | 自写 | 高（同上） |
| 11 | D:/Repo/Harness-repo/scripts/distribute-agy-config.ps1 | 分发 agy 配置 | 自写 | 中 |
| 12 | D:/Repo/Harness-repo/scripts/distribute-harness.ps1 | 分发 harness 配置 | 自写 | 中 |
| 13 | D:/Repo/Harness-repo/scripts/harness.ps1 | harness 模块入口 | 自写 | 中 |

**猫猫提醒（待主人裁定）**：#4/#5/#6 虽判为自写，但承担 ZCode 全局 hook 转发、目标续命、模型时段控制；若要删除，必须同步修改 `~/.zcode/cli/config.json` 的 hooks 段，否则虽 fail-open 不影响会话启动，但相关自动化能力会全部失效喵。

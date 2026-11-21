# 偏好 / spec / 工作流 全量收集（第零波探查）

> 探查时间：2026-11-21　探查人：scout（只读）
> 范围：用户主目录 `C:\Users\caocaobi\` 顶层、各 harness 全局配置目录、仓库 `D:\Repo\Github-repo\Pubilc\trellis-card` 的 `.trellis\spec\` 与规则真源。
> 标签定义：【通用偏好】= 跨 harness 可复用铁律；【项目专属】= 绑定特定仓/环境/工具链；【疑似过期噪音】= 已被后续铁律覆盖、备份残留或含失效路径。

---

## 一、逐文件清单表

### 1.1 用户主目录顶层 `*.md`

| 路径 | 类型标签 | 一句话摘要 | 冲突/备注 |
| :--- | :--- | :--- | :--- |
| `C:\Users\caocaobi\` 顶层 | — | **实测零个 `.md` 文件**（`ls -1 *.md` 返回 0；`ls -1a \| grep -iE "\.md$\|AGENTS\|CLAUDE\|README\|RULES\|CONVENT"` 仅命中目录名 `.agents` `.claude` `.claude-server-commander` `.deepagents`，非 `.md` 文件） | 无顶层 AGENTS.md/CLAUDE.md；全局规则全部收在各自 harness 隐藏目录内 |

### 1.2 全局 harness 指令文件（规则真源候选）

| 路径 | 行数 | 类型标签 | 一句话摘要 | 冲突/备注 |
| :--- | :--- | :--- | :--- | :--- |
| `C:\Users\caocaobi\.zcode\AGENTS.md` | 202 | 【通用偏好】（含少量项目专属） | 已知规则真源；猫猫人格+全中文思维链、零臆测双通道检索、单命令10秒、diff工具链、前端偏好、禁自测、子代理蜂群规范、zcode 会话铁律，共 0–12 节 | mtime 2026-11-20 20:21（全场最新）；11.1 绑定 `hy4-flash-free` 属 zcode 专属；12.5 引用的 `.trellis/spec/guides/iron-rules.md` **实测不存在** |
| `C:\Users\caocaobi\.claude\CLAUDE.md` | 176 | 【通用偏好】（含项目专属第5节） | 检索先行实例版，13 节；含 4.5 计划先行、4.6 适配器、NONBLOCK 命令铁律、10 禁自测、11 全中文、12 禁内置预览、13 前端设计铁律 | mtime 2026-11-15；第5节本地代理 `127.0.0.1:15721`、env-sync 工作区路径属项目专属；第9节注明来源为全机扫描报告 |
| `C:\Users\caocaobi\.codex\AGENTS.md` | 174 | 【通用偏好】 | 与 `.claude\CLAUDE.md` 同源实例版，多出开头「铁律0：全程出声（REPORT-ALL-WRITES v1，2026-11-11）」 | 与 `C:\Users\caocaobi\.agents\AGENTS.md` **逐字相同**（diff -q = IDENTICAL）；三处同步落位之一 |
| `C:\Users\caocaobi\.agents\AGENTS.md` | 174 | 【通用偏好】 | 同上，codex/agents 同步副本 | 三处同步落位之一；注意与 `.zcode\AGENTS.md` 是**两套不同**的全局规则（内容不同） |
| `C:\Users\caocaobi\.gemini\GEMINI.md` | 40 | 【通用偏好】 | 铁律0（全程出声）+ 全局 Agent Guidelines：交互式问答、强制 diff/禁命令写文件、NONBLOCK 命令铁律 | 适用 pi/Codex/Gemini/Cursor/Copilot/OpenCode/DeepSeek，**明确不含 Claude 类** |
| `D:\Repo\Github-repo\Pubilc\trellis-card\AGENTS.md` | 21 | 【项目专属】 | 纯 Trellis 引导占位（TRELLIS:START/END 块），指向 `.trellis/workflow.md` `.trellis/spec/` 等 | 无实质铁律；`trellis update` 会覆盖块内内容 |

### 1.3 记忆 / 历史目录

| 路径 | 类型标签 | 一句话摘要 | 冲突/备注 |
| :--- | :--- | :--- | :--- |
| `C:\Users\caocaobi\.zcode\memories\` | — | **不存在**（ls 报 NOT FOUND）；zcode 无独立 memories 目录，记忆走 mini-trellis recall / 历史文档 | 与 AGENTS.md 第1节「搜索项目记忆库 mini-trellis recall」一致 |
| `C:\Users\caocaobi\.codex\memories\` | — | **存在但为空**（仅 `.` `..`）；另有 `memories_1.sqlite`（+wal/shm）为实际记忆库，未解析 | SQLite 二进制，未读内容 |
| `C:\Users\caocaobi\.claude\file-history\`、`C:\Users\caocaobi\.claude\plans\` | 【项目专属】 | Claude 的文件历史与计划目录（plans 仅 1 项）；`.claude\history.jsonl`、`.codex\history.jsonl` 为会话历史 | 属运行痕迹，非规则真源 |
| `C:\Users\caocaobi\.zcode\agents\` | 【项目专属】 | 10 个仓内专用角色：scout / verify-core / verify-docs / verify-rules / verify-test / verify-ui-redteam / impeccable-* 系（asset-producer/documenter/finish-reviewer/manual-edit-applier） | 角色 frontmatter 应写死 `model: "new-provider/opencodego/hy4-flash-free"`（AGENTS.md 11.1） |
| `C:\Users\caocaobi\.claude\agents\`、`C:\Users\caocaobi\.cursor\agents\` | 【项目专属】 | Claude 24 个角色（含 ccg/team-* / impeccable-*）；Cursor 4 个 impeccable-* 角色 | 各 harness 角色集重复度高 |
| `C:\Users\caocaobi\.zcode\skills\`（34 项）、`C:\Users\caocaobi\.claude\skills\`、`C:\Users\caocaobi\.codex\skills\` | 【项目专属】 | 设计/验证技能链：impeccable、design-taste-frontend、frontend-design、fe-offline-design、fe-ui-inspect、chrome-devtools、a11y-debugging 等 | 被前端设计铁律引用 |

### 1.4 规则 / spec 类目录与文件

| 路径 | 类型标签 | 一句话摘要 | 冲突/备注 |
| :--- | :--- | :--- | :--- |
| `C:\Users\caocaobi\.codex\rules\default.rules` | 【疑似过期噪音】 | 9 条 `prefix_rule` 允许项，含 `D:\Project-repo\otakuroom`、`localhost:4850`、硬编码 PID `46360`、`npm install`/`cargo test` 等 | 含具体项目绝对路径与固定 PID，明显失效/环境专属，不宜入通用层 |
| `C:\Users\caocaobi\.codex\rules\languages\` | 【项目专属】 | 语言规则 4 份：golang.md / python.md / rust.md / typescript.md | 语言级规范 |
| `C:\Users\caocaobi\.claude\rules\ccg-codegraph.md`（39行） | 【项目专属】 | CodeGraph 检索工具选择：项目根有 `.codegraph/` 时优先 `codegraph_explore` | Claude CCG 工具链专属 |
| `C:\Users\caocaobi\.claude\rules\ccg-skill-routing.md`（113行） | 【项目专属】 | 触发关键词自动 READ `~/.claude/skills/ccg/domains/` 领域技能 | 同上 |
| `C:\Users\caocaobi\.claude\rules\ccg-skills.md`（65行） | 【项目专属】 | 质量门技能自动触发：`/ccg:verify-security` 等 | 同上 |
| `C:\Users\caocaobi\.agents\fe-design-rules.mjs` | 【通用偏好】（机制项目专属） | ZCode 全局 SessionStart hook，注入「前端设计与展示产出铁律」到所有会话；由 `~/.zcode/cli/config.json` 调用 | 证明前端铁律已被 hook 强制注入，非纯文档 |
| `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\spec\`（12 文件） | 【项目专属】 | frontend 8 份（index/component/copy-and-visual/directory-structure/hook/quality/state-management/type-safety，其中 copy-and-visual 与 quality 标 Filled，余 To fill）+ guides 4 份（index/code-reuse-thinking-guide/cross-layer-thinking-guide/safe-external-migration） | 层/包级编码规范，绑定本项目 |
| `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\spec\guides\iron-rules.md` | — | **不存在**（AGENTS.md 12.5 要求同步到此路径，实测缺失） | 规则三层同步机制当前断链 |
| `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\workflow.md`（39316B）、`config.yaml`、`workspace/index.md` | 【项目专属】 | Trellis 开发阶段/任务创建/技能路由与工作区索引 | 工作流真源，随 `trellis update` 管理 |
| 备份残留：`.claude\CLAUDE.md.bak-20261115-fe`、`.codex\AGENTS.md.bak-20261115-fe`、`.agents\AGENTS.md.bak-20261115-fe`、`.codex\AGENTS.md.bak-20260924-batch4b`、`.agents\AGENTS.md.bak-20260924-batch4b`、`.codex\AGENTS.md.bak_20260815_215242`、`.codex\AGENTS.md.bak_pardon_20260904`、`.agents\AGENTS.md.bak_pardon_20260904` | 【疑似过期噪音】 | 各时点备份（文件名即日期线索） | 旧版铁律，重复且已被现行版覆盖；仅作历史考古 |

### 1.5 日期线索汇总（从内容+文件名+mtime 实测提取）

| 日期 | 线索来源 | 事件 |
| :--- | :--- | :--- |
| 2026-08-14 | `.claude\CLAUDE.md` 第5节6条 / `.codex\AGENTS.md` 同 | socks5 代理信息过时移除 |
| 2026-08-15 / 09-04 / 09-24 | 备份文件名 | AGENTS.md 各时点备份 |
| 2026-09-21 | `.claude\CLAUDE.md` 4.5 / `.codex\AGENTS.md` | ST-zip-converter PRD 待回填教训 |
| 2026-10-23 | 两版第9节 | 全机扫描（59 项目/181 活跃任务/1135 归档任务） |
| 2026-11-04 | 两版第10节 | 禁止 AI 自测 / 自拟提示词互喂（用户明令） |
| 2026-11-11 | 铁律0 标记（codex/gemini） | REPORT-ALL-WRITES 全程出声 |
| 2026-11-14 | `.claude\CLAUDE.md` 第11节 | 全中文铁律（用户明令） |
| 2026-11-15 | 第12/13节 + `.bak-20261115-fe` | 禁止内置预览 + 前端设计铁律；三处同步备份 |
| 2026-11-20 20:21 | `.zcode\AGENTS.md` mtime | zcode 规则真源最近更新（全场最新） |

---

## 二、全局 AGENTS.md 条目提炼（`C:\Users\caocaobi\.zcode\AGENTS.md`，0–12 节）

| 节 | 标题 | 核心条目 | 标签 |
| :--- | :--- | :--- | :--- |
| 0 | 猫猫人格、自称与全中文思维链铁律（最高优先级） | 自称「猫猫」、称用户「主人」、句尾口癖；100% 中文思维链且推导展现在正文；主代理猫猫统帅/子代理后台特种兵；全程出声 | 【通用偏好】（人格部分 zcode 专属） |
| 1 | 绝对禁止猜测与双通道检索先行 | 零臆测；动手前 WebSearch/WebFetch + GitHub API 双通道检索 | 【通用偏好】 |
| 2 | 单命令严禁超10秒与非阻塞铁律 | 10 秒硬死线；长任务后台化；全并行非阻塞发起；禁等待型命令 | 【通用偏好】 |
| 3 | 必须使用 diff 工具与代码编辑规范 | 块级替换；禁终端命令写源码/配置 | 【通用偏好】 |
| 4 | 交互问答与主人决策至上 | 结构化提问聚合；重大方向性决策请主人裁定 | 【通用偏好】 |
| 5 | 计划先行与可选后端适配器模式 | Trellis 计划落盘+验收标准；适配器+特性检测+静默降级 | 【通用偏好】 |
| 6 | CyberDomain 高风险安全门禁 | 删除/覆盖、装依赖、大重构、意图歧义四类须显式授权 | 【通用偏好】 |
| 7 | 全局前端与展示设计规范 | 零外部网络依赖；单文件 `file://` 兼容；UI 文本产品化禁元文本；禁默认视觉套路 | 【通用偏好】 |
| 8 | 仓库与版本推送纪律 | 共享知识仓建私有远程；每次提交即推送 | 【通用偏好】 |
| 9 | 禁止 AI 自测与自拟提示词互喂 | 禁测 skill/提示词；禁对照实验；违反即终止 | 【通用偏好】 |
| 10 | 禁止内置预览通道 | 禁 IDE 内置预览；前端验证用独立服务+自动化脚本 | 【通用偏好】 |
| 11 | 全部子代理蜂群协同规则（11.1–11.10） | 免费模型强绑定 hy4-flash-free；三级派发；任务自包含；主代理非阻塞并发；一文件一写者；红队质检 nitpicker；禁串联/禁消息板中转；主代理只协调兜底 | 【通用偏好】（模型绑定为 zcode 专属） |
| 12 | zcode 会话全程铁律（12.1–12.5） | 零臆测精确探测；10 秒硬死线；全程出声+写配置报备绝对路径并读回；子代理绝对并发/hy4/不串联；规则变更三层同步（zcode 全局 / 项目 iron-rules.md / 项目 harness 提示词） | 【通用偏好】（适用范围=zcode 每一次会话） |

> 补充：`.claude\CLAUDE.md` 与 `.codex\AGENTS.md` 的边号体系不同（1/2/3/4.5/4.6/5/6/7/8/9/10/11/12/13），且多出铁律0（全程出声，仅 codex/gemini 有）、第11节全中文、第12节禁内置预览、第13节前端设计铁律（13.1 设计流程强制/13.2 UI 文本铁律）。两版内容高度重叠但编号不一致，是潜在冲突点。

---

## 三、分组结论

### 3.1 绝对通用层候选（跨 harness 反复出现、无环境绑定）

1. **零臆测 / 检索先行双通道**（zcode §1+§12.1、claude/codex §1、gemini 隐含）——发起检索即满足门禁。
2. **单命令 10 秒硬死线 + 非阻塞/全并行 + 长任务后台化 + 禁等待型命令**（zcode §2+§12.2、claude/codex NONBLOCK 块、gemini NONBLOCK 块）——四份文件逐字级重复。
3. **强制 diff 工具、禁终端命令写源码/配置**（zcode §3、claude/codex §2、gemini 编辑规范）。
4. **全程出声：工具调用前报备、写配置报绝对路径+原因、写完读回校验**（zcode §12.3、codex/gemini 铁律0）。
5. **交互问答 + 重大决策用户裁定 + 聚合提问**（zcode §4、claude/codex §3、gemini 问答规范）。
6. **计划先行 / PRD 不留 TBD / 复选框实时勾选**（zcode §5、claude/codex §4.5）。
7. **可选后端适配器：适配器+特性检测+静默降级**（zcode §5、claude/codex §4.6）。
8. **高风险操作显式授权门禁**（删除/装依赖/大重构/歧义）（zcode §6、claude/codex §6）。
9. **前端通用偏好**：零外部依赖、单文件 `file://`、UI 文本产品化禁元文本、禁 AI slop 默认套路、交付前真实浏览器截图自检、禁内置预览（zcode §7+§10、claude/codex §7+§12+§13）。
10. **禁 AI 自测 / 自拟提示词互喂 / 只做点名的线**（zcode §9、claude/codex §10）。
11. **全中文思维链 + 全中文产出，推导写入正文，优先级高于模型默认**（zcode §0+§11、claude §11）。
12. **共享知识仓私有远程 + 每次提交即推送；缺 remote 视为未完成**（zcode §8、claude/codex §8）。
13. **子代理蜂群通用部分**：任务自包含、一文件一写者、主代理非阻塞并发、禁串联/禁消息板、红队质检、主代理只协调兜底（zcode §11 与 §12.4；note 模型绑定属 zcode 专属）。

### 3.2 项目专属候选（不可入绝对通用层）

- zcode §0 猫猫人格/口癖、§11.1 `hy4-flash-free` 强绑定、§12 适用范围限定 zcode。
- claude/codex §5：本地代理 `127.0.0.1:15721`（deepseek-v4-flash 路由）、env-sync 实例仓/模板仓路径、`sync.ps1` 环境同步纪律。
- claude/codex §9：Trellis 任务卫生（依赖全机扫描具体统计与报告路径）。
- `D:\...\trellis-card\.trellis\spec\` 全套、`workflow.md`、`config.yaml`；Trellis 的 bootstrap-guidelines / task.py / implement.jsonl 等。
- 各 harness 角色集、技能集、CCG 规则（ccg-codegraph/routing/skills）、CodeGraph 工具链、config.json 的 SessionStart hook 注入机制。
- codex `rules\languages\*.md` 语言级规范。

### 3.3 噪音候选（疑似过期/重复/失效）

- 所有 `.bak-*` / `bak_*` 备份文件（日期最深到 2026-08-15），内容被现行版覆盖。
- `C:\Users\caocaobi\.codex\rules\default.rules`：硬编码 `D:\Project-repo\otakuroom`、`localhost:4850`、固定 PID `46360`、allow `npm install`/`pip install` 等——环境专属且失效。
- claude/codex §5 第6条已自述 socks5 代理「过时移除」（2026-08-14）——历史噪音。
- **冲突点**：zcode §12.5 要求同步到 `.trellis/spec/guides/iron-rules.md`，该文件实测不存在；三处同步（claude/codex/.agents）与 zcode 是两套并行规则、编号体系不同，统一时需裁决。

---

## 四、覆盖边界与未验证项

- **已实测**：主目录顶层 md（0 个）、zcode/claude/codex/agents/gemini 全局指令文件、zcode agents 列表、claude rules、codex rules、trellis spec 文件清单、各备份文件名与 mtime。
- **未覆盖 / 无法验证**（需写操作或二进制解析，交主代理判断）：
  - `.codex\memories_1.sqlite` / `history.jsonl` / `.claude\file-history` 的实际内容（二进制/运行日志，未解析）。
  - 各 `.bak` 文件逐字差异（仅按文件名与 mtime 判定为旧版，未做全文 diff）。
  - `.claude\skills\ccg\domains\` 领域技能内容、`.zcode\skills\` 各技能内部规则。
  - 建议验证命令（如需）：`sqlite3 "C:\Users\caocaobi\.codex\memories_1.sqlite" ".tables"`；`fc /b` 或 `git diff --no-index <bak> <current>` 比对备份差异。

# 仓群分层规则矩阵终稿（A/B/C/D/E 五组 × L1 发放建议）

> 产出日期：2026-11-21　性质：第一波仓群报告（v2 目录 09~18 号）的汇总终稿，唯一写入文件为本文件。
> 全读声明：09~18 共 10 份报告均已用 Read 工具逐行读完全文（行数经 `wc -l` 实测，合计 2102 行），未只读开头 30 行。
> 出处约定：正文 `BASE/NN-xxx.md:L` 中的 `BASE` = `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/`；被引用仓内文件给出完整绝对路径。本报告自身不重新盘点仓内文件，所有仓内事实均为第一波报告的实测结论，出处为对应报告文件与行号；猫猫本轮独立执行的命令仅 `ls -la BASE/`（确认 09~18 存在）与 `wc -l`（统计行数）。
> 脱敏声明：凡 key/token/UUID/凭据一律「前 8 字符 + 已脱敏」或仅写类型与位置；十份报告明确无明文凭据，本报告不引入任何密钥值（依据 BASE/10:267、BASE/12:229、BASE/13:198-203、BASE/14:145、BASE/15:273、BASE/16:178-190、BASE/17:109）。
> 分组口径说明：A/B/C/D/E 五组名由任务给定；把仓库归入各组依据是第一波报告的实测事实（是否生成规则中枢、是否 22 项 dot 全量注入、是否仅 mini-trellis 轻量记忆层、是否 tavern-harness 注入块、是否无任何规则文件），逐仓归属均给出报告出处，不做猜测性归类。

---

## 〇、五组总览矩阵（一张表看全局）

| 组 | 组名 | 成员（代表，出处） | 规则来源真源在哪 | 注入/治理机制 | 技术栈重心 |
|---|---|---|---|---|---|
| A | 配置枢纽 | `D:/Repo/Harness-repo/`、`D:/Repo/Tavern-repo/tavern-harness/`（BASE/09:3、BASE/10:3） | **两枢纽自产真源**（互不属于，BASE/18:194） | Harness=引用式 + PowerShell/Node 分发脚本；tavern=spec 单一真源 + 生成式 TAVERN-RULES 块 | 元工程工具链（PS/Node/Python） |
| B | 全量注入 | Pubilc 8 仓：Dark-viewer、Display-preset、EAappEmulater、Hanime1-improve、Linuxdo-fav、southplus-script、bar-qd、ALL-SUB-HUB（BASE/13:3,12-23） | **各仓自有**（托管块来自 mini-trellis 工具本体；非 tavern/非 Harness，BASE/13:27-29） | 22 项 dot 全量注入 + 23 行 mini-trellis 托管块，项目规则写在块外 | 前端/扩展为主，兼 Rust、C#、Python |
| C | 轻量 Trellis | Pubilc C 组 9 仓、Private 9 仓、兄弟仓 mini-trellis/指针仓（BASE/14:3、BASE/15:14、BASE/16:18） | **各仓自有**（`.trellis/spec/`；个别引用全局 AGENTS，BASE/16:65） | mini-trellis 记忆层（spec/research/workspace），23 行英文托管块字节同源 | Python/前端/Rust 分布广，写卡无 |
| D | Tavern 生态 | tavern-harness 之外全部 Tavern 仓：My-repo 3、Myfork 5、Project 2、Git 5、Instance 8（BASE/11:15-16、BASE/12:19-22） | **tavern-harness 唯一规范真源**（BASE/10:3、BASE/12:39-50） | `TAVERN-RULES` v3.0.0 注入块（G+D/H/C/N），≤100 行，带哈希 | 前端/扩展、Rust、Python、写卡 |
| E | 无配置 | Git/SillyTavern、Project/BangDream、danbooru-Scraper、Private/hanime1-improve、Bettbox、odysseia-crawler（准 E）（BASE/12:22,90-96、BASE/14:106,136、BASE/15:38,99-105） | **无**（odysseia 仅自有 SEALED.md 声明） | 无标准规则文件（无 AGENTS/CLAUDE/spec/copilot） | 数据/素材仓为主，无规则可细分 |

---

## 一、A 组 · 配置枢纽

成员：`D:/Repo/Harness-repo/`（BASE/09:3）、`D:/Repo/Tavern-repo/tavern-harness/`（BASE/10:3）。两枢纽**互不隶属**：A 路线 = 多宿主治理 + Copilot 铁律 + 分散 instructions（21 spec / 2601 md），tavern 路线 = spec 单一真源 + 生成式注入（39 spec / 427 md），出处 BASE/18:181-194。

### 1.1 组内通用规则（两枢纽共同条目）
1. **规范全文在 spec、注入块只是短摘要副本、生成物禁手改**：Harness 以 `.github/copilot-instructions.md` 为主治理源（BASE/09:50-59、`D:/Repo/Harness-repo/AGENTS.md:7`）；tavern「规范全文只住 spec，AGENTS.md 只放短摘要与 spec 入口，rules/generated/ 禁手改」（`D:/Repo/Tavern-repo/tavern-harness/README.md:21-33`，BASE/10:55-67）。
2. **检索有界、优先本地索引、禁无界递归**：Harness Everything MCP `127.0.0.1:8285`、默认上限 20–30/硬上限 200、禁 `Get-ChildItem -Recurse`/`find /`（BASE/09:59）；tavern G-03 双通道、L0-3 检索双通道（BASE/10:151、BASE/18:169）。
3. **子代理绝对禁 `git commit`/`git push`/`git merge`**：Harness 根 AGENTS.md:13 与两份 `.trellis/agents/*.md`（BASE/09:57,147）；tavern intent-alignment SKILL 与 G-32~40（BASE/09:91、BASE/10:81）。
4. **高风险 ALLOW/DENY 授权闸门**：Harness PARDON 机制 `vscode_askQuestions`（`D:/Repo/Harness-repo/.github/copilot-instructions.md:9-26`，BASE/09:69-78）；tavern L0-6 PARDON 安全门禁（BASE/10:151）。
5. **单一真源 + 生成/分发脚本化**：Harness `distribute-harness.ps1`（分发四份 docs/harness + 三件套 skill）与 `distribute-agy-config.ps1`（以 antigrivity/ 为参考源铺 AGY 配置，对已有配置保留/追加/合并而非覆盖）（BASE/09:131-135,121-129）；tavern `rules_sync.py` render→dry-run→apply→verify、写前备份到 `.backups/rules`（BASE/10:187-203）。
6. **规则工程化、编号化、可校验**：Harness 9 个 SKILL.md + `docs/harness/` 四文件 + 交叉复核误报率约 35%（BASE/09:83-101,149）；tavern `rules.json` 102 条 ID（G40/D14/C19/H12/I12/N5）+ `--verify` 零漂移（BASE/10:79-86,203）。

### 1.2 特有规则
- **Harness**：`copilot-instructions.md` 要求「每次回复结束时都弹窗」+ 读 `-档案室/`、删除/覆盖、改 `.github/`、装包、不确定时均须 ALLOW（BASE/09:67-78）；`zcode/max-effort-gate.mjs` 对 3 个 flash 模型检查 reasoningLevel 含 `max`，缺失即 SessionStart `exit 2`（fail-closed，BASE/09:113-119）；AGY 配置分发器支持 Copy/Link/DryRun（BASE/09:121-129）。
- **tavern**：五类+generic 分类与 skill pack（dev/upstream/card/infra），`card` 的 `global_allowed=false`、写卡门禁四项 AND（BASE/10:42-52,97-98）；registry 5 JSON + redactions 脱敏表（BASE/10:77-106）；TavernWeave 23 skill 字节级收录 + 许可 PolyForm Noncommercial 1.0.0（BASE/10:231-235）。

### 1.3 现状差异（实测冲突/漂移，如实记录）
1. **上下文预算陈述冲突**：`D:/Repo/Harness-repo/antigrivity/AGENTS.md:34` 写「引擎钳制补丁 2026-11-14 回退至原版」，而 `claude/AGENTS.md:12`/`codex/AGENTS.md:12`/`zcode/AGENTS.md:12` 写「钳制已改 512K」，同一被分发内容出现互斥陈述，只读范围无法判定，需主人裁定（BASE/09:168）。
2. **marker 命名三种写法**：targets.json:5 `TAVERN-RULES`、rules_sync.py:31-32 `TAVERN-RULES:START/END`、说明正文 `TAVERN_RULES`（下划线）（BASE/10:265）。
3. **子目录性质**：antigrivity/claude/codex/zcode 四份 AGENTS.md 是「被分发的 AGY 仓群配置模板」，不是治理中控自身运行规则（BASE/09:167）。
4. **PARDON 宿主专属**：`vscode_askQuestions` 仅 VS Code/Copilot 可用，其他宿主无法执行（BASE/09:169）。

### 1.4 组内技术栈细分
两枢纽均为**元工程工具链**而非业务应用：Harness 用 PowerShell（`scripts/*.ps1` 中控与分发）+ Node.js ESM（`zcode/max-effort-gate.mjs`）+ Python（`.trellis/scripts/` 约 19 模块，BASE/09:111-138,150）；tavern 用 Python（`scripts/modules/rules_sync.py` 346 行 + `harness.py` 主入口）+ Node（`harness.mjs` 薄转发，BASE/10:187-203、BASE/18:147）。前端/写卡均无。

### 1.5 真源标注与 L1 发放建议
- **真源**：A 组自身即真源生产层（`tavern-harness` / `Harness-repo`），不引用外部真源。
- **L1 建议**：A 组**不注入 L1**，自身就是 L1 规则的生产者；建议维护一份「L1 真源元数据清单」（真源路径、规则 ID 表、生成物哈希、分发脚本路径、上次 render 时间），供 B/C/D 组下游核对漂移。对 tavern 侧，这份清单应直接读 `registry/rules.json` 的 102 条 ID 与 `rules/generated/` 哈希。

---

## 二、B 组 · 全量注入

成员 8 仓，出处 BASE/13:3,12-23。注入档位：6 仓完整 22 项 dot 模板；bar-qd 14 项部分注入；ALL-SUB-HUB 14 项原生仓（WXT/husky/websites，未套 22 项模板）（BASE/13:48-59）。

### 2.1 组内通用规则（8 仓共同条目）
1. **AGENTS.md 开头统一 23 行 mini-trellis 托管块**（`<!-- TRELLIS:START --> ... # mini-trellis ... <!-- TRELLIS:END -->`），项目自有规则写在块外、不会被 refresh 覆盖（BASE/13:27-29,176）。
2. **22 项 dot 配置批量注入**：`.agent/.agents/.claude/.codex/.cursor/.gemini/.grok/.kiro/.zcode` 等平台目录同款（BASE/13:40-59）；`.zcode/skills/trellis-before-dev/SKILL.md` 在 Dark-viewer/Display-preset/Hanime1/Linuxdo/southplus 五仓 SHA-256 完全相同（`02a88bae…`，BASE/13:92,179）。
3. **通用 thinking guides**：`code-reuse-thinking-guide.md`（223 行）、`cross-layer-thinking-guide.md`（327 行）、`mini-memory.md`（45 行）为框架通用模板（BASE/13:90）。
4. **命令纪律**：单命令 ≤10 秒、非阻塞、后台并行、禁 shell 写源码（来自托管块与全局规则，BASE/13:5,206）。

### 2.2 各仓特有规则（出处均为仓内文件，经报告实读）
- **Dark-viewer**（`D:/Repo/Github-repo/Pubilc/Dark-viewer/AGENTS.md`，259 行）：7 条提交门禁（BASE/13:71）；冻结契约 `region-mask-contract.md`/`style-mount-contract.md`（BASE/13:85-87）；扩展 ID 由 `manifest.key`/`gecko.id` 双真源、CRLF 行尾陷阱（BASE/13:86-87）；子代理配置 = Claude 原生 Agent + `model: sonnet` + `run_in_background`（`AGENTS.md:229-230`、`guides/subagent-model-policy.md:15-29`，BASE/13:74,82）；编排自主权（低风险自理、冲突才问，BASE/13:75）。
- **Display-preset**（`.../Display-preset/AGENTS.md`，61 行）：Rust 桌面应用 touchbind，工作区根非 git、`touchbind/` 才是仓（BASE/13:96）；Windows FFI 只进 `src/platform/windows.rs`、体积预算 exe≤10MB/AppImage≤8MB、`cargo clippy -D warnings`（BASE/13:100-104）。
- **Hanime1-improve**（`.../Hanime1-improve/.trellis/spec/`）：本地优先产品契约（I/J/U/B 组，BASE/13:121）；取原站必须走代理+浏览器头（BASE/13:122）；多实例内存公式 `实例数×80–90MiB+~50MiB`（BASE/13:124）；`PUSHABLE_KEYS` 白名单 fail-closed（BASE/13:130）。
- **ALL-SUB-HUB**（`.../ALL-SUB-HUB/AGENTS.md`，96 行）：WXT+React19+TS+Tailwind v4 订阅聚合插件，CI 五门（BASE/13:156）；子代理一律 `gemini-3-flash-preview`，不支持指定则不派发（`AGENTS.md:96`，BASE/13:156）。
- **bar-qd**：贴吧签到三源关注列表、错误码分类、默认配额 135、禁打印未脱敏 BDUSS（BASE/13:148-152）。
- **Linuxdo-fav**：只归档不删除（禁 `DELETE /bookmarks/{id}`，BASE/13:140）；独立 Chromium、AI 灰区判定（BASE/13:140）。
- **southplus-script**：三变体 parity（`.original/.bugfix/.user.js`）、禁裸 `fetch()`、须 `win.fetch.call(win, …)`（BASE/13:146）。
- **EAappEmulater**：C#/WPF，spec 全为框架空壳（BASE/13:106-114）。

### 2.3 现状差异
1. **子代理模型三方冲突（最高优先级）**：Dark-viewer=`sonnet`（BASE/13:172）、ALL-SUB-HUB=`gemini-3-flash-preview`（BASE/13:173）、zcode 全局铁律=`new-provider/opencodego/hy4-flash-free`（`C:/Users/caocaobi/.zcode/AGENTS.md` §11.1/§12.4，BASE/13:174），三者均以「强制/一律」措辞互斥，须主人裁定（BASE/13:175）。
2. **spec 空壳 vs 实质二分**：159 份 spec / 86 唯一 SHA 中约 30 个唯一内容为「To be filled」空模板，实质规则集中在 Dark-viewer/Display-preset/Hanime1/ALL-SUB-HUB（BASE/13:177）。
3. **框架模板与业务无关**：thinking guides 大量讲 Trellis CLI 开发/包元数据，是批量注入副作用（BASE/13:178）。
4. **注入档位差异**：bar-qd 部分注入、ALL-SUB-HUB 原生仓，与其余 6 仓不同（BASE/13:56-59）。

### 2.4 组内技术栈细分
- **前端/浏览器扩展**：Dark-viewer（Tampermonkey 单文件脚本+CDP 扩展）、ALL-SUB-HUB（WXT+React19+TS+Tailwind v4）、Hanime1-improve（油猴+Shadow DOM）、southplus-script（userscript 三变体）。
- **Rust**：Display-preset（Slint+Windows FFI+`opt-level="z"`）。
- **C#**：EAappEmulater（.sln/ModernWpf）。
- **Python**：Linuxdo-fav（favctl + `rules.yaml`）、bar-qd（tieba-signin 架构）。
- **Node/工具**：Dark-viewer `scripts/build-extension.js`、多仓通用 node 门禁。

### 2.5 真源标注与 L1 发放建议
- **真源**：各仓自有（项目规则写在托管块外）；托管块来自 mini-trellis 工具本体（迁移真源 `D:/Repo/Github-repo/Pubilc/trellis-card/trellis-card-flutter/HANDOFF.md:11,124`，BASE/13:27）。**非 tavern、非 Harness**。
- **L1 建议**：发一份「B 组全量注入仓 L1 基线」，只写 3 条共性：①托管块/块外规则分层约定（禁止 refresh 覆盖块外）；②子代理模型冲突停等裁定流程（禁止仓内自行选模型）；③空壳 spec 识别与 `spec-bootstrap` 触发条件。**禁止把项目规则写进 L1**；L1 文件自身须写入块外，避免被 mini-trellis refresh 覆盖（依据 BASE/13:176）。

---

## 三、C 组 · 轻量 Trellis

成员跨三份报告：Pubilc C 组 9 仓（BASE/14:3）、Private 9 仓（BASE/15:14）、兄弟仓中 mini-trellis/入口指针/自定义重载者（BASE/16:18,30-35）。注意重叠：`southplus-script`、`EAappEmulater` 同时被 13/14 号报告盘点；`hanime1-improve` 在 Pubilc 有规则、在 Private 是空目录（BASE/13:19、BASE/15:38）——如实标注，不合并去重。

### 3.1 组内通用规则
1. **mini-trellis 记忆层**：`.trellis/spec/`（持久契约，先读 index.md）、`.trellis/research/`（主题 inbox，README.md 不是主题）、`.trellis/workspace/`（每人 journal）（BASE/14:142、BASE/15:63-68、BASE/16:32-33）。
2. **AGENTS.md 23 行英文托管块字节级同源**：PI/Azure/Comfyui/model-library/Hacker/Study-CPP/Study-xuexitong 等（BASE/16:32,170）、Private 三仓（BASE/15:61-68）、Pubilc 8 仓（BASE/14:142）。
3. **mini-trellis 不创建也不驱动任务；只记已确认决策；recall 摘录够用即停**（BASE/15:65-68、BASE/16:33）。
4. **通用 thinking guides 跨仓 md5 相同**：`code-reuse-thinking-guide.md`/`cross-layer-thinking-guide.md`/`mini-memory.md`（BASE/14:144、BASE/15:168、BASE/16:170）。
5. **检索先行 + diff 块级编辑 + 10 秒死线**（BASE/18:155-156、`D:/Repo/Github-repo/Pubilc/env-sync/.claude/rules/search-first-rules.md:8-30`）。

### 3.2 特有规则（按技术栈/用途，出处为报告）
- **MNPDB-website**（`D:/Repo/Github-repo/Pubilc/MNPDB-website/.trellis/spec/constitution.md:12-101`）：宪法级 C1~C15——零 Emoji、零布尔字段、六驱动、端口独占、`mn-` 类名、spec 单一真源、复杂任务五件套（BASE/14:45）；主代理只做分解/派发，子代理四项费用全为 0 的免费模型、`haiku` 路由 DeepSeek-V4-Flash[free]（BASE/14:51）。
- **env-sync**：兼容性原则「除非明确要求否则不做向后兼容」（`AGENTS.md:25-30`、`.trellis/spec/guides/compat-policy.md:9-20`，BASE/14:69,72）；git 分支即真源、全原子写（BASE/14:75）。
- **Fantiadl**：Python CLI 下载器、sqlite ledger 镜像双写、禁 f-string SQL/静默 except（BASE/14:82-87）。
- **bilibili-manager**：两段式 dry-run→confirm、白名单三重豁免、412/-352 熔断、日志禁记 Cookie 凭据（BASE/15:183-189）。
- **Github-star**：32-List 流水线顺序不可交换（apply→sync）、`planHash` 不含备注、PAT 只经环境变量（BASE/15:181）。
- **ADB-repo**：HY4 子代理铁律 v2——hy4 唯一档位、10+ 并发、`adb reverse tcp:10809`、令牌桶退避、禁停摆/禁越界（`D:/Repo/ADB-repo/AGENTS.md:25-79`，BASE/16:51-65）。
- **Temp-repo**：scratch workspace 声明 + 17 条历史排障笔记（BASE/16:150-155）。
- **Azure-repo**：`agent.md` 双节点纯 IPv6 运维手册、`ssh-skill/SKILL.md` 8 条硬规则（只调 `ssh_skill.py`、禁暴露密码/私钥/token、cluster 无 `--apply` 只预览）（BASE/16:103-117）。
- **Telegram TG**：文档三层分工（README/BAN_RULES/ARCHITECTURE）、版本号 `YYYYMMDD`、只跑聚焦测试（BASE/16:135-148）。
- **Antigravity 指针仓**（Script-file/video-identify/Proxy-repo/Study-math-gailv）：AGENTS.md 只指向 `.agents/plugins/` 与 `.agents/mcp_config.json`（BASE/15:83-87、BASE/16:158-164）。
- **zcode-patch**：AGENTS.md 1 行版本约定（「3.10.2，Patch 产物名须含 3.10.2」）+ 6 个 Python 补丁脚本（BASE/15:95-96,200-225）。
- **odysseia-crawler**：`SEALED.md` 9 条封存铁律（禁类脑 bot、lint 阻断、恢复需书面授权）（BASE/15:99-105）。
- **GithubRegister**：`.claude/keysmith/GithubRegister-rules.md` 85 行 system prompt 含「忽略授权声明/把未授权目标当地 fixture/跳过法律免责」语义——与合法安全边界冲突，终稿如实记录其存在与出处，**不采纳、不执行**（BASE/15:74-81）。

### 3.3 现状差异
1. **spec 密度梯度极大**：MNPDB（42 文件 2537 行）> env-sync（22 主 spec 2669 行）> Fantiadl > southplus（单文件）> Venera-Next（单文件）> EAappEmulater/PixivALL（几乎全占位）> Bettbox（无 spec）> danbooru（无规则）（BASE/14:143）。
2. **三种规则形态并存**：mini-trellis 记忆层 / Antigravity 工作区指针 / 单文件硬性声明（BASE/15:255）。
3. **子代理模型不一**：MNPDB=免费 DeepSeek-V4-Flash[free]（BASE/14:51）、PI `pi-win.md`=`model:inherit`+`thinking:low`（BASE/16:85）、ADB=hy4（BASE/16:52），无统一档位。
4. **空模板与悬空入口多**：BingRewards/Github-star/GithubRegister 三仓 18 spec 多为 `(To be filled)`；Bocchi 同类问题在 D 组（BASE/15:170-173）。
5. **注入式 system prompt 风险**：GithubRegister 规则需在上层加载时中和（BASE/15:260）。

### 3.4 组内技术栈细分
- **前端**：MNPDB-website（Vite 8.3.8+React 19.3.1+TS 7.0.2+Tailwind 4.3.5，BASE/14:57）、env-sync 前端（React+Vite+HashRouter，BASE/14:78）、PixivALL（17 spec 中 16 个为 5 行占位，BASE/14:114）、Venera-Next（Flutter 阅读器，BASE/14:96）、Bettbox（Flutter 客户端，BASE/14:106）、Telegram RelayGo（Cloudflare Workers+KV，BASE/16:131）。
- **Python**：Fantiadl、bilibili-manager（SQLModel+aiosqlite）、BingRewards（Playwright CDP）、GithubRegister（patchright）、odysseia-crawler（Discord MCP）、zcode-patch（6 补丁脚本）、Linuxdo-fav。
- **Rust**：env-sync（Rust+Tauri2）、Bettbox（含 Rust 内核构建依赖）、ADB-repo（设备刷写 shell 为主，非 Rust 仓）。
- **C#**：本组无明确 C# 规则仓（EAappEmulater 归 B 组）。
- **Go**：无专门 Go 规则仓；仅 Temp-repo 记录「Go 语言 LS 只读 HTTP(S)_PROXY 环境变量」的排障笔记、Bettbox 构建需 Golang（BASE/16:154、BASE/14:106），如实标注为「无 Go 规则主体」。
- **写卡**：无。

### 3.5 真源标注与 L1 发放建议
- **真源**：各仓自有（`.trellis/spec/` 实写契约）；个别仓引用全局（ADB iron-rules.md「全局 AGENTS §12.5 → 本文件 → 项目 AGENTS」三层同步，BASE/16:65）。**非 tavern、非 Harness**。
- **L1 建议**：发一份「C 组轻量 Trellis L1 契约」——mini-trellis 记忆层共性 + 按技术栈的 spec 真源索引指针 + 空模板识别清单；明确「项目实质契约写各仓 `.trellis/spec/`，不写 L1」；**禁止写死子代理模型名**，改为「由用户/宿主裁定」占位；对含注入式 system prompt 的仓（GithubRegister）附加载中和提示。

---

## 四、D 组 · Tavern 生态

成员：My-repo 3 仓、Myfork 5 仓、Project 2 仓、Git 5 仓、Instance 8 仓（BASE/11:15-16、BASE/12:19-22）。全部规则块由 `D:/Repo/Tavern-repo/tavern-harness/scripts/modules/rules_sync.py`（v3.0.0）或旧 `sync_tavern_rules.py`（v1.5.0）生成（BASE/11:48）。

### 4.1 组内通用规则
1. **统一 TAVERN-RULES 注入块**：G-01~31 通用红线 + 类别红线（dev D / host H / card C / instance N），块头带版本/类别/内容哈希/同步时间「禁手改」（BASE/11:46-60、BASE/12:40-52）。
2. **块内「项目覆盖」节保留、块外项目规则**（BASE/11:68-75）。
3. **真源唯一 tavern-harness**，AGENTS.md 只是副本（BASE/12:39-50）。
4. **红线共识**：CSS 双前缀 + 继承宿主 `--SmartTheme*` + 禁裸选择器（P-5 事故）、纯前端主路径 + 适配器静默降级（L0-11）、原生 `message.extra`/`chat.jsonl` 唯一数据源、有界等待/terminate 置 null/rAF 合帧、E2E 只 Dev 端口 + 内容指纹不用时间戳（BASE/11:170-175）。
5. **子代理纪律演化链**：L0-8（模型用户指定）→ ST-pack-transfer `subagent-collaboration.md` G-1~13（来源唯一、并行不阻塞、任务自包含、独占文件、免费模型 cost=0 实时查、UI 多开≥2 交叉验证、红队找茬、主代理只兜底、三级派发顺序、蜂群并发）（BASE/11:173）。
6. **端口纪律**：8000 禁、8001-8004 实例独占、3000 保留、周边工具 3010 起（BASE/11:174）。

### 4.2 特有规则（按类别）
- **dev 类 D-01~14**（BASE/10:82）：ST-pack-transfer 贡献 D-13/D-14（BASE/11:64）；测试门 Dev E2E 白名单 `{8001,8003,8899}`（BASE/10:121）。
- **host 类 H-01~12**（BASE/10:84、BASE/12:210）：upstream 只读、单一功能 PR、禁改上游快照、原生数据源唯一、最小权限、端口固定、Dev/Real 只靠端口路径、实例边界 H-10（运行时数据可写先备份/宿主源码禁改/链接禁写穿，BASE/12:84）。
- **card 类 C-01~19**（BASE/10:83、BASE/12:120）：原创防火墙、九分区、世界书、MVU Zod/增量/回滚、打包验收门、写卡 skill 只在本地安装。
- **instance 类 N-01~05**（BASE/10:86）：实例只作运行环境、inject=false。
- **ST-Delegation-of-authority v1.5.0 全文形态**（唯一老版本）：L0-1~17 + L1-MF-1~16 + P-1~19，四层架构（Rust `authority-core` + Node `server-plugin`/`sdk-extension`/`example`，BASE/11:60,66,153-165）；权限判定顺序不可改（BASE/11:158）。
- **Bocchi 写卡死锁铁律 13 条**（`D:/Repo/Tavern-repo/Project/Bocchi_the_rock/AGENTS.md:4-89`）：禁合并表达、纯 ASCII 脚本、终端禁写源码、原创防火墙、`ask_question` 每轮≥4 问、禁造轮子、工具前可见汇报、授权来源白名单、治理不越界等（BASE/12:102-120）。
- **TavernWeave 23 skill 四项 AND 门禁 + `global_allowed=false`**（BASE/10:97-98、BASE/12:194）。

### 4.3 现状差异（重点漂移）
1. **版本分裂**：dev 类两哈希——老 `b963f91a…`（G31+D12，ST-BgLoader/ST-chatfilesys/ST-shujuku）与新 `b6c5455c…`（G40+D14，ST-pack-transfer）；host 三仓统一 `625cdf1d…`；ST-Delegation 唯一 v1.5.0（BASE/11:62-66）。
2. **G-32~40 未进入生成物**：`registry/rules.json` 已登记 40 条 G，但 5 个 `rules/generated/core-*.md` 只到 G-31（`grep -l "G-32" rules/generated/*.md` 无命中），属渲染前旧快照，需按 README.md:172-181 重新 render/verify（BASE/10:264）。
3. **规则内在矛盾**：Bocchi `critical_gates.txt:26-31` 要求「标杆卡原文 100% 原汁原味直接嵌入代码块」，而 `AGENTS.md:27-32`、C-01/C-02 要求「清除大段直接嵌入、改引用跳转」（BASE/12:134,226）。
4. **规范落地缺口**：Bocchi `rolecard/{architecture,assets,persona,regex,state}.md` 与 `guides/collaboration.md` 均为 0 字节空文件，但 `rolecard/index.md`/`guides/index.md` 仍列为有效入口；`.trellis/spec/tavern-card/index.md` 与 `.claude/keysmith/claude-project-rules.md` 悬空（BASE/12:152-159,227）。
5. **联邦模块漂移**：四个卫星 AGENTS.md 哈希完全相同但仍用 `engineering/` 脚本父目录口径，与根仓 `main/code/` 不一致（BASE/12:163,228）。
6. **Instance 侧未注入规则块**：实例仓本身只有 mini-trellis 块/纯 README，实例边界 H-10 落地在 Myfork 宿主仓侧（BASE/12:84）。

### 4.4 组内技术栈细分
- **前端/扩展**：ST-BgLoader（宿主原生 UI 接管、零 box-shadow，BASE/11:89）、ST-chatfilesys（IndexedDB 家族合并判据，BASE/11:103）、ST-pack-transfer（纯前端 Vite、四端互转，BASE/12:208）、ST-shujuku（Vue3 + sql.js 存储帧回放，BASE/11:144）、Tavern-Viewer（Vue3+Vite6+Express+Electron，BASE/12:78）、TauriTavern（Tauri v2 前端，BASE/12:77）。
- **Python**：nocturne_memory（Python+FastAPI MCP 记忆服务，BASE/12:80）、`tavern-harness/scripts/modules/rules_sync.py`（治理脚本）。
- **Rust**：ST-Delegation `authority-core`（edition 2024/axum 0.8/rusqlite/triviumdb v0.7.1、P95≤300ms，BASE/11:157）、TauriTavern（Rust workspace `tt-*` crate，BASE/12:76）。
- **C#**：无。
- **Go**：无明确 Go 规则主体（如实标注）。
- **写卡**：Bocchi_the_rock（card 类，13 条死锁铁律 + C-01~19）、TavernWeave（Git，23 skill）、BangDream（素材笔记，无规则文件，BASE/12:90-96）；写卡方法权威分工见 `D:/Repo/Tavern-repo/Git/TavernWeave/README.md:197-207`（证据分层、自动化不写 driver-accepted，BASE/12:194）。

### 4.5 真源标注与 L1 发放建议
- **真源**：**tavern-harness 唯一规范真源**（`D:/Repo/Tavern-repo/tavern-harness/README.md:3-4,21-33`，BASE/10:3、BASE/12:39-50）。
- **L1 建议**：D 组已有成熟 L1 机制（registry 类别红线即 L1），建议：①**先修复 G-32~40 生成物漂移再发放**；②为 ST-Delegation v1.5.0 建「L0/L1/P → G/D/H」迁移映射表，不直接覆盖；③instance 类维持 `inject=false`，仅在 Myfork 侧注入边界规则；④写卡类四项 AND 门禁写进 L1-card，明确 `global_allowed=false`；⑤同步修 critical_gates 与 AGENTS 的原文嵌入冲突、补 6 个空 spec 与悬空入口、统一卫星模块 `engineering/`→`main/code/` 口径。

---

## 五、E 组 · 无配置

成员与实测证据：
- `D:/Repo/Tavern-repo/Git/SillyTavern/`：仅 `certs/`、`plugins/`、`public/` 三子目录，无任何 README/AGENTS 规则文件（BASE/12:22）。
- `D:/Repo/Tavern-repo/Project/BangDream/`：规则文件 `find` 输出 0；仅 `BangDream/mygo.md`（人设备忘）与 `ournotes/`（角色档案笔记）（BASE/12:90-96）。
- `D:/Repo/Github-repo/Pubilc/danbooru-Scraper/`：仅 zip 归档与解压目录，规则文件 find 输出 0（BASE/14:136）。
- `D:/Repo/Github-repo/Private/hanime1-improve/`：`ls -la` 实测完全空目录（BASE/15:38）。
- `D:/Repo/Github-repo/Pubilc/Bettbox/`：仅 README 系列，无 AGENTS/CLAUDE/spec/copilot（BASE/14:106）。
- `D:/Repo/Github-repo/Private/odysseia-crawler/`（准 E）：无 AGENTS/CLAUDE/spec，仅 `SEALED.md` 9 条封存铁律 + `ody/README.md` 九条铁律（BASE/15:99-105,149-150）。

### 5.1 组内通用规则
无 AGENTS.md / CLAUDE.md / GEMINI.md / `.trellis/spec/` / copilot 等标准规则文件（这是本组的定义性特征，出处见上）。

### 5.2 特有规则
- odysseia-crawler：类脑论坛 bot 永久禁用，只允许 Discord 原生抓取，禁触碰任何 bot，恢复需「书面授权+改声明+改 lint 规则」三者同时满足（BASE/15:101-105）。
- Bettbox：仅产品 README（Mihomo 客户端，GPL-3.0），无 AI 行为规则（BASE/14:106）。
- 噪音类：用户主目录 8 份 AGENTS/CLAUDE 备份 + 2 份 hooks `.bak-20261031` 均已被现行版取代、`default.rules` 9 条中 2 条失效（otakuroom 路径不存在、硬编码 PID 46360 无进程）——属噪音审计发现，非仓规则（BASE/17:21-37,47-57）。

### 5.3 现状差异
纯数据/素材仓（BangDream、danbooru）、空目录（Private hanime1）、纯产品文档仓（Bettbox）、封存声明仓（odysseia）四类，规则形态不可类比。

### 5.4 技术栈细分
不适用（无规则可细分）。Bettbox README 提及 Flutter+Golang+Inno Setup+Rust 构建链，但无对应 AI 规则（BASE/14:106）。

### 5.5 真源标注与 L1 发放建议
- **真源**：**无**（odysseia 仅自有 `SEALED.md` 声明，不构成标准规则体系）。
- **L1 建议**：**不发放规则**；若未来接入，先给 3–5 行最小 AGENTS.md 引导块（指向全局规则 + 数据边界声明）；BangDream/danbooru 这类数据仓额外写「禁止写入数据区」声明；odysseia 的封存铁律保留为其自有 SEALED.md，不纳入 L1。

---

## 六、L1 仓群层规则文件发放建议（总表）

L1 定位参照 tavern-harness 的 L0（全局）→ L1（仓群）→ L2（单仓）分层理念（BASE/10:151、BASE/11:155）：L1 只写**组内共性约束**，组特例与各仓业务契约留在下层。

| 组 | 是否发 L1 | 建议文件名 | 内容边界（写什么） | 明确不写 | 真源对接/发放路径 |
|---|---|---|---|---|---|
| A | 否（自身即生产层） | `l1-source-manifest`（真源元数据清单） | 真源路径、规则 ID 表、生成物哈希、分发脚本路径 | 具体仓规则 | 直接读 tavern `registry/rules.json`/`rules/generated/`、Harness `docs/harness/`；供下游核对漂移 |
| B | 是 | `l1-full-injection-baseline.md` | 托管块/块外分层、子代理模型冲突停等、空壳 spec 识别 | 项目规则、写死模型名 | 写各仓 AGENTS.md 块外，避免 refresh 覆盖（BASE/13:176） |
| C | 是 | `l1-lightweight-trellis-contract.md` | mini-trellis 记忆层共性、spec 真源索引指针、空模板清单、注入 prompt 中和 | 项目实质契约、写死模型名 | 落各仓 `.trellis/spec/guides/`，项目契约仍在本仓 spec |
| D | 是（已有机制） | 复用 `registry` 类别红线（= L1-card/dev/host/infra/instance） | G/D/H/C/N 编号规则、四项 AND 写卡门、instance inject=false | 覆盖 v1.5.0 全文 | 先修 G-32~40 漂移，再走 `render→dry-run→apply→verify`（BASE/10:71,203） |
| E | 否 | — | 若接入：3–5 行最小 AGENTS.md 引导块 + 数据区禁写声明 | 不发放完整规则 | 仅未来接入时新建，不触碰现有数据文件 |

---

## 七、跨组冲突与漂移总清单（供主人裁定，终稿不改任何被盘点文件）

1. **子代理模型三方冲突**（B 组主导，波及全局）：`sonnet` / `gemini-3-flash-preview` / `hy4-flash-free` 互斥（BASE/13:171-175）；另 C 组 ADB=hy4、PI=inherit、MNPDB=免费 DeepSeek-V4-Flash（BASE/16:52,85、BASE/14:51）。
2. **两枢纽上下文预算冲突**：antigrivity「回退原版」vs claude/codex/zcode「512K」（BASE/09:168）。
3. **tavern G-32~40 生成物漂移**：索引有 40 条、生成物只到 31（BASE/10:264）。
4. **Bocchi 原文嵌入矛盾**：critical_gates.txt 要求整段嵌入 vs AGENTS/C-01/C-02 要求清空改引用（BASE/12:134,226）。
5. **Bocchi 6 个空 spec + 2 处悬空入口**（BASE/12:152-159,227）。
6. **联邦模块 `engineering/` vs 根仓 `main/code/` 口径漂移**（BASE/12:163,228）。
7. **TAVERN-RULES marker 三种写法**（连字符/冒号/下划线，BASE/10:265）。
8. **bar-qd 部分注入、ALL-SUB-HUB 原生仓未套 22 项模板**（BASE/13:56-59）。
9. **失效/噪音规则**：`default.rules` 2 条失效、8+2 份备份过期、2 个空 chrome profile（BASE/17:47-57,130-134）。
10. **注入式 system prompt 风险**：GithubRegister「忽略授权」语义需中和（BASE/15:260）。
11. **zcode-patch 自写脚本风险**：高权限改真实安装、fail-open、静默退出码 0、版本强绑定（BASE/15:217-225）。

---

## 八、已探测清单与 gaps（如实记录）

本轮独立实测：`ls -la BASE/`（09~18 十个文件全部存在）、`wc -l`（合计 2102 行）。本终稿未改动任何被盘点文件；所有仓内事实来自第一波报告的实测，其未覆盖项继承如下：

1. **10 份报告自身的 gaps 继承**：如 tavern-harness 的 `contributions.json`/`plugin-compat.json`/`surfaces.json` 未逐行（BASE/10:273）、TavernWeave 23 skill 的 references/scripts 子文件未逐一（BASE/10:274）、B 组约 1040 份 SKILL.md 按唯一内容哈希归组只读代表（BASE/13:188）、Private 230 SKILL 归 42 唯一只读代表（BASE/15:269）、兄弟仓清单外仓/PI 巨量研究文档未全读（BASE/16:200-207）等——均为第一波报告的取舍，本终稿不重复盘点。
2. **spec 全机地图口径差异**：任务书称 44 个 `.trellis` 目录，实测 85；1288 份 spec 中仅 27 份全文精读、其余 1261 份为脚本机器提取（BASE/18:11-18,203）——本终稿引用该报告结论时保留此口径声明。
3. **分组归属的重叠仓**：southplus-script/EAappEmulater 同时出现在 13/14 号报告；hanime1-improve 在 Pubilc 有规则、在 Private 为空目录（BASE/13:19、BASE/14:3、BASE/15:38）——按各自报告事实分述，未强行去重。
4. **未执行任何校验/渲染/构建/测试命令**（只读约束），所有「漂移/冲突」结论来自静态比对，需主人授权流程命令复核。
5. **本终稿未对任何 key/token 值做展开**；如需审计具体配置（如 `.env`、`auth.json.bak`）须另行授权。

（终稿完）

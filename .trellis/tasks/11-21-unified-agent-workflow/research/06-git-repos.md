# 全机 Git 仓库 harness/agent 配置盘点（第零波探查）

> 探查时间：2026-11-21　探查范围：`D:\Repo\`（含 `Github-repo` 及全部兄弟目录），深度 ≤ 3~4，只数文件不读全文，关键配置读开头 ≤30 行。
> 实测为准；`API key/token` 一律脱敏（本报告未发现明文 key，仅见本机回环地址 `http://127.0.0.1:8285/`，非敏感）。
> 状态：`complete`（受深度限制，个别目录 `.git` 未在其内发现，已逐条标注「深度≤3 未见 .git」）。

---

## 一、仓库总清单

### 1.1 `D:\Repo\` 一级目录（14 个）

| 目录（绝对路径前缀 `D:\Repo\`） | 性质 |
|---|---|
| `ADB-repo` | git 仓库（根即仓）+ 内嵌 `.tmp_hyperceiler_src/.git` |
| `Agent-repo` | 容器目录；核心 `PI/`（非 git，harness 配置枢纽） |
| `Azure-repo` | 容器目录；含 `luker-sync/.git`、`ssh-skill/.git` |
| `CachyOS-repo` | 空目录（仅 `.`/`..`，无任何文件） |
| `Comfyui-repo` | git 仓库（根即仓） |
| `Github-repo` | 容器目录；下含 `Private/`、`Pubilc/` 两分组 |
| `Hacker-repo` | 容器目录；`xfz1986_usb_graphic_250224_rc_sign/udisp-drm/.git` |
| `Harness-repo` | git 仓库（根即仓，harness 中控），含多 worktree/子仓 |
| `Proxy-repo` | 容器/仓库混合，未见顶层 `.git` |
| `Study-repo` | 文档/学习资料容器，未见 `.git` |
| `Tavern-repo` | 大型容器，含 20+ git 子仓 |
| `Telegram-repo` | 容器；`RelayGo/.git` |
| `Temp-repo` | 临时容器，未见顶层 `.git`；含若干子 git |
| `comfyui-repo-worktrees` | 容器；`model-library/.git`（Comfyui worktree） |

### 1.2 `D:\Repo\Github-repo\Pubilc\`（19 个 git 仓 + 3 个非仓 scratch）

git 仓（19 个，均在 `<dir>/.git`）：
`ALL-SUB-HUB`、`bar-qd`、`Bettbox`、`Dark-viewer`、`Display-preset`、`EAappEmulater`、`env-sync`、`Fantiadl`、`Hanime1-improve`、`Linuxdo-fav`、`MNPDB-website`、`PixivALL`、`southplus-script`、`trellis-card`、`Venera-Next`（以上 15 个由 `find -maxdepth 3 -name .git` 实测），另 `danbooru-Scraper` 目录存在但深度≤3 未见 `.git`。
非仓库目录：`.chrome-debug-profile`、`.chrome-debug-profile-probe`、`.scratch`（调试用，skip）。

### 1.3 `D:\Repo\Github-repo\Private\`（9 目录）

见 `.git`（5 个）：`bilibili-manager`、`BingRewards`、`GithubRegister`、`odysseia-crawler`、`zcode-patch`。
未见 `.git`（深度≤3，4 个）：`Github-star`、`Script-file`、`hanime1-improve`、`video-identify`（均含 AGENTS.md/配置，疑为浅目录或子模块形态，待测）。

### 1.4 兄弟容器内的 git 仓（实测 `.git` 位置）

- `D:\Repo\ADB-repo\.git`；`D:\Repo\ADB-repo\.tmp_hyperceiler_src\.git`
- `D:\Repo\Azure-repo\luker-sync\.git`；`D:\Repo\Azure-repo\ssh-skill\.git`
- `D:\Repo\Comfyui-repo\.git`；`D:\Repo\comfyui-repo-worktrees\model-library\.git`
- `D:\Repo\Harness-repo\.git`；`D:\Repo\Harness-repo\.claude\worktrees\pedantic-diffie-37dabc\.git`；`Harness-repo\tmp\{agy-skills-awesome, agy-skills-rmyndharis, antigravity-context-viewer, nocodb-src}\.git`
- `D:\Repo\Hacker-repo\xfz1986_usb_graphic_250224_rc_sign\udisp-drm\.git`
- `D:\Repo\Telegram-repo\RelayGo\.git`
- `D:\Repo\Temp-repo\autoagy\.git` 及其 `anybridge-src\.git`；`Temp-repo\claude-setup\{Claude-to-IM, wshobson-agents}\.git`；`Temp-repo\envsync-walk-p4\repo\.git`；`envsync-walk-r4\repo\.git`；`Temp-repo\tmp\write-notes-like-deepseek\.git`；`Temp-repo\unigetui-diag\source\.git`
- `D:\Repo\Tavern-repo\`（20+，见 §1.5）

### 1.5 `D:\Repo\Tavern-repo\` git 仓清单（深度≤4）

`Git\`：`agent-foundry-vault`、`SillyTavern-Launcher`（内嵌 `SillyTavern/.git`）、`tavern-tanuki`、`TavernWeave`、`tavern_sync`
`Instance\`：`Cloud-Luker/keepalive`、`Dev/{Luker, nocturne_memory, PureTavern, SillyTavern, TauriTavern, Tavern-Viewer, TavernHeadless}`
`My-repo\`：`ST-BgLoader`、`ST-chatfilesys-rebuild`、`ST-pack-transfer`、`_backups/ST-pack-transfer-rewrite-2026-11-17`
`Myfork\`：`Luker`、`PureTavern`、`SillyTavern-Timelines`、`ST-Delegation-of-authority`、`ST-shujuku-rebuild`
`Project\`：`BangDream`、`Bocchi_the_rock`（内嵌 `btr/MNP/oc/tavern` 四个 `.git`）、`.migrate-backup/{btr, MNP, oc, tavern}`
根级：`tavern-harness/.git`

---

## 二、逐仓配置表

图例：dot 配置列列出实测存在的项（缩写：AG=AGENTS.md、CL=CLAUDE.md、TR=.trellis、ZC=.zcode、AGENTS 目录=.agents、CU=.cursor、CX=.codex、CK=.claude、KI=.kimi-code、GE=.gemini、KR=.kiro、KL=.kilocode、OP=.opencode、GH=.github；其余全量项见「全量 harness 套装」说明）。
Trellis 类型：FULL=全量 Trellis（有 tasks/）；MINI=mini-trellis（仅记忆层）；None=无。

### 2.1 `Github-repo\Pubilc\`

| 仓库 | 技术栈/领域（据标记文件推断） | dot 配置 | Trellis 类型 | .trellis 文件数 | 关键摘要 |
|---|---|---|---|---|---|
| `trellis-card`（本仓） | 文档/工具（Trellis 工作流本体，README） | 全量套装（AG,CL,TR,ZC,.agents,CU,CX,CK,KI,GE,KR,KL,OP,.agent,.codebuddy,.devin,.factory,.grok,.omp,.pi,.qoder,.trae,GH） | FULL | 293（tasks/ 222，24 个任务组） | AGENTS.md=标准 Trellis 指令块，`.trellis/{workflow.md,spec/,workspace/,tasks/,config.yaml,agents/,scripts/}` |
| `ALL-SUB-HUB` | 前端（package.json, vitest.config.ts） | AG,CL,TR,.agents,CX,CK,GH | MINI | 126 | AGENTS.md 为 mini-trellis |
| `bar-qd` | 前端/Node（package.json） | 全量套装（AG,TR,ZC,.agents,CU,CX,CK,KI,GE,.agent,.grok,.pi,GH） | MINI | 83 | |
| `Bettbox` | 其他（README） | 仅 GH | None | — | 无 harness 配置 |
| `Dark-viewer` | 前端/桌面（README） | 全量套装（22 项，同 trellis-card） | MINI | 392 | |
| `Display-preset` | 工具类/Rust（Cargo.toml） | 全量套装（22 项） | MINI | 111 | |
| `EAappEmulater` | 工具类/C#（.sln） | 全量套装（22 项） | MINI | 81 | |
| `env-sync` | 工具/脚本 | AG,TR,.agents,CU,CX,CK,GH | MINI | 418 | |
| `Fantiadl` | 工具类/Python（fantiadl.py, requirements.txt, setup.py, package.json） | AG,TR,ZC,CU,CK,GH | MINI | 206 | |
| `Hanime1-improve` | 前端（package.json, vite.config.ts, vitest.config.ts） | 全量套装（22 项） | MINI | 514 | 前端仓中 .trellis 最大 |
| `Linuxdo-fav` | 工具类/Python（pyproject.toml） | 全量套装（22 项） | MINI | 65 | |
| `MNPDB-website` | 前端/网站（README） | AG,TR,ZC,.agents,CX,CK,GH | MINI | 473 | |
| `PixivALL` | 其他（无标记文件） | CK,GH | None | — | 仅 .claude + .github |
| `southplus-script` | 工具/脚本 | 全量套装（22 项） | MINI | 93 | |
| `Venera-Next` | 前端/移动（update_alt_store.py, README） | AG,TR,CK,GH | MINI | 76 | |
| `danbooru-Scraper` | 工具/爬虫 | 未见配置 | 未见 | — | 深度≤3 未见 .git 与配置 |

### 2.2 `Github-repo\Private\`

| 仓库 | 技术栈/领域 | dot 配置 | Trellis 类型 | .trellis 文件数 | 关键摘要 |
|---|---|---|---|---|---|
| `BingRewards` | 工具/脚本 | 全量套装（22 项） | MINI | 56 | |
| `Github-star` | 文档/清单 | AG,TR,.agents,CU,CX,CK | MINI | 104 | 未见 .git（深度≤3） |
| `GithubRegister` | 工具/脚本 | AG,CL,TR,.agents,CU,CX,CK | MINI | 78 | 有 CLAUDE.md |
| `Script-file` | 工具/脚本 | AG,.agents | None | — | 未见 .git |
| `bilibili-manager` | 前端/管理工具 | AG,TR,.agents,CU,CX,CK,GH | MINI | 136 | |
| `hanime1-improve` | 前端（与 Pubilc 同名） | 未见 harness 配置 | None | — | 未见 .git |
| `odysseia-crawler` | 工具/爬虫 | 仅 GH | None | — | |
| `video-identify` | 工具 | AG,.agents | None | — | 未见 .git |
| `zcode-patch` | 工具（zcode 补丁） | AG | None | — | 未见 .trellis |

### 2.3 兄弟目录主要仓

| 仓库 | 技术栈/领域 | dot 配置 | Trellis 类型 | .trellis 文件数 | 关键摘要 |
|---|---|---|---|---|---|
| `D:\Repo\ADB-repo` | 工具/ADB（大量 .sh/.py，configs） | AG,TR,ZC,.agents,CK | MINI | 183 | AGENTS.md=mini-trellis；另有 `report/final-2026-11-21/AGENTS.md` |
| `D:\Repo\Agent-repo\PI` | 工具/harness 配置枢纽（pi-win.md 36KB） | 全量套装（22 项，含 .agent/.devin/.factory/.grok/.omp/.qoder/.trae/.pi） | MINI | 94 | 非 git；AGENTS.md=mini-trellis；dot 目录最全的中枢样本 |
| `D:\Repo\Azure-repo` | 工具/运维（多个 .py/.ps1、docker-compose） | 全量套装（22 项） | MINI | 83 | 含 `luker-sync`、`ssh-skill` 子 git |
| `D:\Repo\Comfyui-repo` | 工具/AI 绘图（wsl-rocm, zluda） | AG,TR,ZC,.agents,CX,CK,.pi | MINI | 99 | |
| `D:\Repo\comfyui-repo-worktrees\model-library` | 工具/模型库（Comfyui worktree） | AG,TR,.agents,CX,CK,.pi | MINI | 64 | |
| `D:\Repo\Hacker-repo\Zcode` | 文档/工具 | 未见配置 | None | — | 非 git |
| `D:\Repo\Hacker-repo\xfz1986_usb_graphic_250224_rc_sign` | 工具/驱动（含 udisp-drm 内核 .git） | AG | MINI | 127(+history 76) | AGENTS.md=mini-trellis |
| `D:\Repo\Harness-repo` | 工具/harness 中控（AI 治理中枢） | AG,CL,TR,ZC,.agents,CU,CX,CK,OP,.pi,GH | 另有 max | 79(+antigrivity 44, claude 43, history 3) | AGENTS.md=CyberDomain 工作区规则，主治理源 `.github/copilot-instructions.md`，技能在 `.github/skills/*/SKILL.md`；CLAUDE.md=SPECKIT 块；`opencode.json` 配 everything MCP `http://127.0.0.1:8285/`（本机回环，非敏感）；子目录 antigrivity/claude/codex/zcode 各有 AGENTS.md；禁止 subagent 执行 git commit/push/merge |
| `D:\Repo\Proxy-repo` | 工具/代理（Bettbox, CRV, Hiddify, V2rayN） | AG,.agents | None | — | 未见顶层 .git |
| `D:\Repo\Telegram-repo\RelayGo` | 工具/Go | 仅 GH | None | — | |
| `D:\Repo\Telegram-repo\TG-ADSkiller_bot` | 工具/Python Bot（main.py, requirements.txt） | 全量套装（22 项） | MINI | 64 | 未见 .git（深度≤4） |
| `D:\Repo\Temp-repo` | 混合/临时（多脚本、诊断） | AG,.agents,CU,CX,CK,GE,.grok | None | — | AGENTS.md 无 mini-trellis/full Trellis 标记（自定义）；含 wshobson-agents 等子仓 |
| `D:\Repo\Study-repo` | 文档/学习（CPP, Physics, math-gailv, xuexitong, 线代资料） | 子目录有 AG（CPP/math-gailv/xuexitong） | MINI（子目录） | CPP 44, xuexitong 27 | 顶层无配置；非 git |
| `D:\Repo\CachyOS-repo` | 空目录 | 无 | None | — | 完全空 |

### 2.4 Tavern 家族（SillyTavern 系）配置要点

- 全家族领域：前端/角色扮演（SillyTavern 衍生），多为 Node/前端。
- 有 mini-trellis 且规模最大：`Myfork/ST-shujuku-rebuild`（1139）、`Project/Bocchi_the_rock`（1063）、`My-repo/ST-pack-transfer`（921）、`My-repo/ST-chatfilesys-rebuild`（392）、`My-repo/ST-BgLoader`（327）、`Myfork/SillyTavern-Timelines`（226）。
- `Myfork/ST-Delegation-of-authority`：AGENTS.md 为 FULL 标记（含 CLAUDE.md），.trellis 125 文件——Tavern 家族中唯一疑似全量 Trellis（待复核）。
- `tavern-harness`：根级有 README.md，未见 Any AGENTS/CLAUDE/.trellis（harness 系但无随仓配置）。
- `Instance/Cloud-Luker`：MINI（.trellis 50），有 AGENTS.md。
- 其余子仓（Luker/PureTavern/TavernWeave 等）多为纯代码仓，无 Trellis。

---

## 三、仓群归类建议（供主代理决策，仅为数据归纳，不含取舍）

### A 组｜harness / agent 配置枢纽（Trellis 生态核心）
- `Harness-repo`（中控，治理源）、`Agent-repo\PI`（dot 目录最全）、`trellis-card`（唯一 FULL Trellis，任务系统本体）、`Azure-repo`、`Telegram-repo\TG-ADSkiller_bot`
- 特征：全量/近全量 dot 配置，AGENTS.md 多为 mini-trellis 或治理指令。

### B 组｜「全量 harness 套装」前端/工具仓（被统一注入过 dot 配置）
- Pubilc：`Dark-viewer`、`Display-preset`、`EAappEmulater`、`Hanime1-improve`、`Linuxdo-fav`、`southplus-script`、`bar-qd`、`trellis-card`
- 兄弟目录：`BingRewards`、`ADB-repo`、`Comfyui-repo` 系列、`xfz1986_usb...`
- 特征：22 项 dot 目录高度一致，疑似同一脚本批量注入——统一 agent 工作流的直接对象群。

### C 组｜轻量 Trellis（AG+.trellis+.claude 少量项）
- `ALL-SUB-HUB`、`env-sync`、`Fantiadl`、`MNPDB-website`、`Venera-Next`、`Github-star`、`GithubRegister`、`bilibili-manager`
- 特征：有 Trellis 但 dot 配置稀疏。

### D 组｜Tavern / SillyTavern 前端仓群（20+ 子仓，独立生态）
- 部分带超大规模 mini-trellis（见 §2.4），适合作为「大 .trellis 迁移/压缩」样本。

### E 组｜无 harness 配置（裸仓/文档/工具）
- `Bettbox`、`PixivALL`、`odysseia-crawler`、`Script-file`、`video-identify`、`zcode-patch`、`Proxy-repo`、`RelayGo`、`CachyOS-repo`（空）、`Temp-repo`（自定义 AGENTS）、`Study-repo`（文档）

### 关键数据点
- 全机 `.trellis` 目录 44 处；唯一 FULL Trellis（含 tasks/）= `trellis-card`（本仓，222 文件）；`ST-Delegation-of-authority` 疑似第二个（待复核）。
- 全量 22 项 dot 配置的仓库约 15+ 个，分布跨 Pubilc/Private/兄弟目录，是统一工作流的最大覆盖群。
- mini-trellis 为当前事实标准（绝大多数 AGENTS.md 的 Trellis 块为 mini 版）。

---

## 四、存疑 / 未覆盖（交主代理复核）
1. `Github-star`、`Script-file`、`video-identify`、`hanime1-improve(Private)`、`TG-ADSkiller_bot`：深度≤3/4 未见 `.git`，但有配置——是否为子模块/worktree/空壳需复核（建议 `git -C <path> rev-parse --show-toplevel`）。
2. `danbooru-Scraper`：未见 .git 与配置，是否空目录待测。
3. `ST-Delegation-of-authority` AGENTS.md 的 FULL 标记与 .trellis 125 文件需读 `.trellis/` 结构确认是否真有 tasks/。
4. `Harness-repo` 的 `.trellis` 为治理型（含历史子目录 3 文件），与 task 型不同，归类时需区分。
5. 各仓 dot 目录内容未逐个读（本次只测存在性与部分 AGENTS.md 开头），mini-trellis 具体版本差异未比。

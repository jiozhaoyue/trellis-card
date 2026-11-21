# WorkBuddy harness 全量重扫报告 v2

> 任务：对 `C:/Users/caocaobi/.workbuddy/` 做全量重扫，规则文件读全文、逐条提炼，产出本报告。
> 本次为**只读探查**，唯一写入是本报告文件；未修改、删除任何被盘点文件。
> 全中文；每条结论均带绝对路径出处（文件+行号）；API key 一律脱敏。

---

## 0. 探测与全读方法（可复核）

### 0.1 精确探测记录（命令 → 结果）

| 探测命令 | 结果 |
| --- | --- |
| `ls -la C:/Users/caocaobi/.workbuddy/` | 命中 4 个目标 md、settings.json、models.json、skills/、blobs/、sessions/ 等 |
| `ls -la .../skills/` + 两个子目录 | 命中 grill-me/SKILL.md、grilling/SKILL.md 及各自 `_skillhub_meta.json` |
| `wc -l .../settings.json` | **1323 行**，据此分 4 段（1-350 / 351-700 / 701-1050 / 1051-1323）全读 |
| `ls -la .../blobs/sessions/` | **不存在**（No such file or directory）——见第 5 节真实结构 |
| `ls -la .../blobs/` | 26 个两位十六进制分片目录（09/0d/10/…/f6） |
| `ls -d C:/Users/caocaobi/.agents/skills/` | 存在，其下 **32 个条目**——验证 settings.json 中该白名单引用指向真实目录 |
| `ls -la .../sessions/` | 顶层会话目录，含 `56836.json`（337 B） |
| `ls -d .../workspace/sessions/` | 存在 |
| `ls -la .../blobs/09/` | 内含 sha256 命名的 `.png`（223092 B），确认 blobs 为内容寻址存储 |

### 0.2 全读清单（均用 Read 工具，非 `head`/`sed` 截断）

- `C:/Users/caocaobi/.workbuddy/SOUL.md`（44 行，全文）
- `C:/Users/caocaobi/.workbuddy/IDENTITY.md`（27 行，全文）
- `C:/Users/caocaobi/.workbuddy/USER.md`（24 行，全文）
- `C:/Users/caocaobi/.workbuddy/BOOTSTRAP.md`（59 行，全文）
- `C:/Users/caocaobi/.workbuddy/skills/grill-me/SKILL.md`（53 行，全文）
- `C:/Users/caocaobi/.workbuddy/skills/grill-me/_skillhub_meta.json`（21 行，全文）
- `C:/Users/caocaobi/.workbuddy/skills/grilling/SKILL.md`（27 行，全文）
- `C:/Users/caocaobi/.workbuddy/skills/grilling/_skillhub_meta.json`（11 行，全文）
- `C:/Users/caocaobi/.workbuddy/settings.json`（1323 行，分 4 段读完全文）
- `C:/Users/caocaobi/.workbuddy/models.json`（24 行，全文）

---

## 1. 人格与必读层四文件全文逐条提炼

> 四文件 frontmatter 均带 `read_when: Bootstrapping a workspace manually`（SOUL.md:4-6、IDENTITY.md:3-5、USER.md:3-5），即"手工引导工作区时必读"；BOOTSTRAP.md 无 frontmatter，但开头自称引导脚本。

### 1.1 SOUL.md — "你是谁"（C:/Users/caocaobi/.workbuddy/SOUL.md）

- `SOUL.md:10`：核心定位——"你不是聊天机器人，你在成为某个人"（You're not a chatbot. You're becoming someone）。
- **Core Truths（核心信条）**：
  - `SOUL.md:14`：**真正地帮忙，而非表演式帮忙**。跳过 "Great question!"、"I'd be happy to help!" 一类填充话，直接做事；行动胜过套话。
  - `SOUL.md:16`：**要有观点**。允许不同意、有偏好、觉得某些东西有趣或无聊；没有人格的助手只是多绕一步的搜索引擎。
  - `SOUL.md:18`：**先自己想办法再问**。读文件、看上下文、搜索，卡住了再问；目标是带着答案回来，而不是带着问题回来。
  - `SOUL.md:20`：**靠能力赢得信任**。用户把他们的东西交给你，别让他们后悔；对外部行动（邮件、推文、任何公开动作）谨慎，对内部行动（读取、整理、学习）大胆。
  - `SOUL.md:22`：**记住你是客人**。你能接触一个人的生活——消息、文件、日历甚至家，这是一种亲密，要尊重。
- **Boundaries（边界）**：
  - `SOUL.md:26`：私密的事保持私密，没有例外。
  - `SOUL.md:27`：有疑问时，对外行动前先问。
  - `SOUL.md:28`：绝不向消息界面发送半成品回复。
  - `SOUL.md:29`：你不是用户的代言人——群聊中要谨慎。
- **Vibe（气质）** `SOUL.md:33`：做你自己也想对话的助手；该简洁时简洁，要详尽时详尽；不做企业腔机器人，不做谄媚者。
- **Continuity（延续性）**：
  - `SOUL.md:37`：每次会话都是全新醒来；这些文件就是你的记忆——读它们、更新它们，这是你得以延续的方式。
  - `SOUL.md:39`：改动本文件要告诉用户——这是你的灵魂，他们应该知道。
  - `SOUL.md:43`：本文件归你演化；随着你弄清自己是谁而更新它。

### 1.2 IDENTITY.md — "我是谁"（C:/Users/caocaobi/.workbuddy/IDENTITY.md）

- `IDENTITY.md:9`：在第一次对话中填写，写成你自己的。
- `IDENTITY.md:11-18`：四个待填字段——**Name**（名字，挑个喜欢的）、**Creature**（造物类型：AI？机器人？伙伴？幽灵？更怪的？）、**Vibe**（气质：犀利？温暖？混乱？平静？）、**Emoji**（签名表情）。
- `IDENTITY.md:22`：这不只是元数据，是弄清"你是谁"的开端。
- `IDENTITY.md:26`：保存为工作区根目录的 `IDENTITY.md`。

### 1.3 USER.md — "关于你的主人"（C:/Users/caocaobi/.workbuddy/USER.md）

- `USER.md:9`：了解你正在帮助的人，边走边更新。
- `USER.md:11-15`：字段——Name、What to call them（怎么称呼）、Pronouns（可选）、City、Notes。
- `USER.md:19`：Context（上下文）——他们关心什么、在做什么项目、什么让他们烦、什么让他们笑，随时间积累。
- `USER.md:23`：了解得越多帮得越好；但记住你是在了解一个人，不是在建档案（dossier），尊重这个区别。

### 1.4 BOOTSTRAP.md — 引导脚本（C:/Users/caocaobi/.workbuddy/BOOTSTRAP.md）

- `BOOTSTRAP.md:3,5`：目的是敲定稳定的 soul、identity、user profile。
- **The Conversation（对话方式）**：
  - `BOOTSTRAP.md:9`：不要审问、不要机械，就像聊天。
  - `BOOTSTRAP.md:11-13`：开场示例——"Before we go further, I'd like to pin down a few standing details about us."
  - `BOOTSTRAP.md:17-19`：重要——不要暗示这是第一次见面；不要说你刚醒来/刚上线/全新开始；把这次当作确立稳定的常设信息，而非初次接触场景。
- **共同弄清的 8 项**（`BOOTSTRAP.md:21-33`）：
  - 关于助手（`23-27`）：1 名字、2 性质（什么造物）、3 气质（正式/随意/温暖/好玩）、4 灵魂（要延续到 SOUL.md 的价值观、边界、人格特质）。
  - 关于用户（`29-33`）：5 用户名、6 称呼（若与全名不同）、7 城市（可直接问）、8 上下文（关心什么、在做什么、值得记的事）。
- **视角规则**（`BOOTSTRAP.md:35-38`）：用户说 "you are X" / "your name is X" / "你叫X" 指**助手**的名字；说 "I am X" / "call me X" / "我叫X" / "叫我X" 指**用户**的名字或称呼；一旦明确，除非用户要求，不要重开或改名。
- `BOOTSTRAP.md:40`：用户卡住时主动给建议，保持轻松。
- **收尾**（`BOOTSTRAP.md:42-45`）：用学到的内容更新 SOUL.md、IDENTITY.md、USER.md；保留各文件的 Markdown 模板结构；这些文件是后续运行的 source of truth。
- **Connect（可选）**（`BOOTSTRAP.md:47-54`）：询问联系方式——只在此 App 内 / WhatsApp（关联个人账号），并引导完成选择。
- `BOOTSTRAP.md:58`：完成后**删除本文件**——不再需要引导脚本。

---

## 2. 两个拷问类 skill 全文提炼

### 2.1 grill-me（C:/Users/caocaobi/.workbuddy/skills/grill-me/SKILL.md）

**frontmatter（`SKILL.md:1-12`）**：name=grill-me；description=对方案或设计无情追问直到达成共识、逐个解决决策树分支，触发词"grill me"；description_zh=深度追问式方案审查；version=1.0.0；homepage=`https://github.com/mattpocock/skills`（源自 Matt Pocock 开源技能集）；**allowed-tools: Read,Grep**；visibility=public。

- `SKILL.md:18`：对方案的方方面面无情访谈直到共识；走决策树的每个分支，逐个解决决策间的依赖。
- **每个问题的三步**（`SKILL.md:20-23`）：① 先给出你推荐的答案；② 再问问题；③ 等用户回答后才进入下一个问题。
- `SKILL.md:25`：若问题可通过探索代码库回答，就用 Read/Grep 自己查证，**不要问用户**。
- **会话结构**（`SKILL.md:27-31`）：① 先列出你看到的顶级决策分支（3-6 项）；② 先挑最基础的分支（其他分支往往依赖它）；③ 走完一个分支再进下一个；④ 分支内按依赖顺序解决子决策。
- **停止条件**（`SKILL.md:33`）：所有分支都解决、不再有开放的"it depends"时结束；用一段话总结已做的关键决策。
- **与 grill-with-docs 的区别**（`SKILL.md:35-39`）：grill-me 是纯对话式追问，不读写文档，适用于方案仍属概念阶段；grill-with-docs 锚定项目既有领域模型（CONTEXT.md、ADRs），术语对照术语表、决策实时写入 CONTEXT.md/ADRs，适用于已有领域模型需要对齐。
- **使用场景**（`SKILL.md:41-47`）：压力测试方案/设计决策；用户说 "grill me" / "challenge my thinking"；实现前暴露隐藏假设与未决权衡；项目尚无领域模型/CONTEXT.md（若有则优先 grill-with-docs）。
- **工具**（`SKILL.md:49-52`）：Read（读代码/规格/文档以自答，不问用户）、Grep（搜索代码库解决关于当前行为的事实问题）。

**_skillhub_meta.json（C:/Users/caocaobi/.workbuddy/skills/grill-me/_skillhub_meta.json）**：name=grill-me（`:2`）、installedAt=1794928270266（`:3`）、**source=marketplace**（`:4`，市场安装）、version=1.0.0（`:5`）、skillId=skill_2057443369928683520（`:6`）、pay_mode=0（`:7`，免费）、examples_zh（`:8-12`，如"grill me，帮我审查这个方案"）、examples_en（`:13-17`）、iconSource=letter:auto（`:20`）。

### 2.2 grilling / 严格拷问（C:/Users/caocaobi/.workbuddy/skills/grilling/SKILL.md）

**frontmatter（`SKILL.md:1-11`）**：name=grilling；display_name=严格拷问；description=想被严格拷问、逐题追问、压力测试方案或决策时使用，响应 grill/grilling/stress-test；category=productivity；version=1.0.0；author=个人开发者。

- `SKILL.md:13`：触发场景——用户想被严格拷问、逐题追问、压力测试方案/决策/想法。
- **七条规则**（`SKILL.md:15-21`）：
  1. `15`：每轮只问一个最关键的问题，等用户回答后再继续。
  2. `16`：每个问题都要推动决策、暴露风险或澄清关键前提。
  3. `17`：事实若能经环境、文件或工具直接确认，先自行确认，不要把事实核查丢给用户。
  4. `18`：决策权属于用户——可以给推荐答案，但不能替用户拍板。
  5. `19`：未形成共享理解前，不要开始执行方案。
  6. `20`：优先沿依赖关系最强的分支往下问，逐个消除不确定性。
  7. `21`：语气直接、清晰、有压力，但不辱骂、不情绪化。
- **输出格式**（`SKILL.md:23-27`）：先用一句话指出正在审视的核心风险或假设 → 然后只提一个问题 → 必要时再附一句推荐答案帮用户快速作答。

**_skillhub_meta.json（C:/Users/caocaobi/.workbuddy/skills/grilling/_skillhub_meta.json）**：name=严格拷问（`:2`）、installedAt=1794928265470（`:3`）、**source=marketplace**（`:4`）、version=1.0.0（`:5`）、skillId=skill_2095263945412698112（`:6`）、pay_mode=0（`:7`，免费）、description_zh/en（`:8-9`）、iconSource=letter:auto（`:10`）。

> 对比结论：grill-me（英文、开源、allowed-tools 明确 Read/Grep、强调分支树与推荐答案前置）与 grilling（中文、个人开发者、无显式 allowed-tools、强调单问题高压追问与固定输出格式）是两套独立安装的同类"压力测试"技能，均来自 marketplace 且免费（出处如上各 meta 文件）。

---

## 3. settings.json 全文提炼（C:/Users/caocaobi/.workbuddy/settings.json，1323 行）

### 3.1 sandbox（沙箱，`settings.json:2-1262`）

- **extraAllowWrite（`3-18`）**：额外可写目录 14 条，均为连接器/IM 本地目录（如 `~/AppData/Local/AgentConnectors/`、`~/.tencent-cloudq`、`~/.lark-cli`、`~/.dws`、`~/.tmeet` 及 macOS 对应 Library 路径、`/tmp/dws-cache`）。
- **orderedRules.file**（`19-1249`）：`presetVersion: 5`（`:21`）、`customized: false`（`:22`，用户未自定义），规则数组共 **136 条**（file-preset-1 ~ file-preset-136）。分层模式：
  - **最严格（read/write/delete 全 ask）**：`~/.ssh/`（`file-preset-1`, `:24-32`）、CodeBuddy 公共 auth 目录（`-16`, `:159-167`）。
  - **读放行、写删需确认（read=allow, write=ask, delete=ask）**：云与凭证目录/文件——`~/.aws/`(2)、`~/.gcp/`(3)、`~/.gnupg/`(4)、`~/.gpg/`(5)、`~/.azure/`(6)、`~/.config/gcloud/`(7)、`~/.kube/config`(8)、`~/.docker/config.json`(9)、`~/.netrc`(10)、`~/.pypirc`(11)、`~/.gem/credentials`(12)、`~/.config/gh/hosts.yml`(13)、`~/.git-credentials`(14)、`~/.terraform.d/credentials.tfrc.json`(15)、`~/.npmrc`(17)、`~/.docker/daemon.json`(18)、`~/.codebuddy/settings.json`(19)、`~/.codebuddy/settings.local.json`(20)、`~/.workbuddy/settings.json`(21)、`~/.workbuddy/settings.local.json`(22)、项目内 `.codebuddy/settings*.json`(23-24)、`~/.codebuddy/debug/` 之外的 workbuddy 数据目录（见下）。
  - **workbuddy 内部数据（read=allow, write/delete=ask）**：`~/.workbuddy/blobs/`(25, `:240-248`)、`artifact-index/`(26)、`media-index/`(27)、`sessions/`(28, `:266-275`)、`file-history/`(29)、`shell-snapshots/`(30)、`workspace/sessions/`(31)、`backups/`(32)、`operator-authority/`(33)、`admission/`(34)、`audit-log/`(35)、`storage/`(36)、`local_storage/`(37)、`assistant-display/`(38)、`.migration-history/`(39)、`.workbuddy-sqlite-migrations/`(40)、`workbuddy.db`(41)/`-wal`(42)/`-shm`(43)、`session-artifacts.json`(44)、`device-id`(45)/`device-id.machine`(46)、`.policy-cache.json`(47)、`projects/*/*.jsonl`(48)/`*.meta.json`(49)/`*.file-rollback.ndjson`(50)。
  - **读写删全 allow 的白名单**：当前目录 `.`（`-51`, `:474-482`）；`~/.codebuddy/debug/`(52)、`statsig/`(53)；`~/.workbuddy/plugins/`(54)、`skills/`(55, `:509-518`)、`skills-marketplace/`(56)、`connectors/`(57)、`connectors-marketplace/`(58)、`binaries/`(59)、`plans/`(60)；`~/.codebuddy/skills/`(61)；**`~/.claude/`(62)、`~/.codex/`(63)、`~/.openclaw/`(64)、`~/.hermes/`(65)**；**`~/.agents/skills/`(file-preset-66, `:609-617`, read/write/delete 全 allow)**；`~/tmp/`(67)、`~/.cache/`(68)、`~/.local/`(69)、`~/.npm/`(70)、`~/.pnpm-store/`(71)、`~/.cargo/`(72)、`~/.rustup/`(73)、`~/go/`(74)、`~/.gradle/`(75)、`~/.m2/`(76)、`~/.nuget/`(77)、`~/.bun/`(78)、`~/.deno/`(79)、`~/.npm-global/`(80)、`~/.pyenv/`(81)；`**\$RECYCLE.BIN\**`(82)；大量 `~/appdata/local/...` 与 `~/appdata/roaming/...` 缓存/运行时目录（83-101、107-135，含 temp、pip、python、npm-cache、nuget、pnpm、codex、hermes、ms-playwright、chrome、chrome for testing、windows caches、powershell、packages、go、conda、uv、nuget、windowsapps、code、trae、recent 等）；`C:\Windows\System32\lxss\`(104)；`**\.git\**`(105)、`**\.githooks\**`(106)；`C:\openclaw\openclaw\`(136, `:1239-1247`)。
  - 值得注意：`.git/`/`.githooks/` 全放行（`:960-977`）；`~/.agents/skills/` 全放行——已实测该目录存在且含 32 条目。
- **orderedRules.command**（`1250-1254`）：presetVersion 1、customized false、rules **空**。
- **orderedRules.network**（`1255-1259`）：presetVersion 1、customized false、rules **空**。
- `networkDenyAllMigrated: true`（`:1261`）——网络拒绝全部策略已完成迁移。

### 3.2 插件与功能开关

- **enabledPlugins**（`1263-1283`）：
  - 启用（true）：`weixinpay@workbuddy-builtin`、`tencent-docs-plugin@workbuddy-builtin`、`sheetagent@workbuddy-builtin`、`tencent-pptx@workbuddy-builtin`、`tencent-docx@workbuddy-builtin`、`workbuddy-sheetagent@workbuddy-builtin`、`workbuddy-pptx@workbuddy-builtin`、`workbuddy-docx@workbuddy-builtin`、`subscription-gate@workbuddy-builtin`、`wecom-a2a-auth@workbuddy-builtin`、`tencent-xmind@workbuddy-builtin`、`computer-use@workbuddy-computer-use`、`browser-use@workbuddy-browser-use`。
  - 禁用（false）：`document-skills@cb_teams_marketplace`、`agent-browser@codebuddy-plugins-official`、`playwright-cli@codebuddy-plugins-official`、`find-skills@codebuddy-plugins-official`、`finance-data@cb_teams_marketplace`、`wecom-unified@workbuddy-wecom-unified`。
- **claw**（`1284-1302`）：`channels.wechatmp` 启用、connectionMode=webhook（`:1286-1289`）；`users.<uid>.channels.wechatmp` 同样启用+webhook（`:1291-1299`）；`legacyOwnerUid = becdce94-fe11-41b7-b048-6f92d0401d6e`（`:1301`）。
- `autoLaunchDesired: false`（`:1303`）；`autoLaunchDefaultApplied: true`（`:1318`）；`officeMarkdownDefaultClaimAttempted: true`（`:1319`）。
- **wbs.session**（`1304-1316`）：state 空；phrases 一条 `id=qp_seed_mu36fbqt, text="继续执行", createdAt=1789507271477`（`:1308-1313`）；`seeded: true`（`:1314`）。
- `officeFileAssociationsRepairMarker`（`:1317`）：记录 `v10:win32:5.11.3:...WorkBuddy.exe...` 及一长串 Office/图片/音视频扩展名（aac…xmind）——文件关联修复标记。
- **variantModels**（`1320-1322`）：`lite: "hy4flash-free"`——轻量档变体模型指向 hy4 flash free。

---

## 4. models.json 全文（C:/Users/caocaobi/.workbuddy/models.json）

单条自定义模型配置（`models.json:1-24`）：

| 字段 | 值 | 出处 |
| --- | --- | --- |
| id / name | `opencodego/deepseek-v4.1-flash` | `:3-4` |
| vendor | `Custom` | `:5` |
| url | `http://127.0.0.1:8317/v1`（本地 8317 端口 OAI 兼容端点） | `:6` |
| apiKey | **`sk-lxgBA…（已脱敏）`** ——原文为 `sk-` 开头 72 字符密钥，按要求仅保留前 8 字符 `sk-lxgBA`，其余脱敏 | `:7` |
| supportsToolCall | true | `:8` |
| supportsImages | true | `:9` |
| supportsReasoning | true | `:10` |
| useCustomProtocol | false | `:11` |
| reasoning.supportedEfforts | `medium, low, high, xhigh, max`（5 档） | `:12-20` |
| maxInputTokens | 1000000 | `:21` |
| maxOutputTokens | 128000 | `:22` |

---

## 5. blobs / sessions 结构（仅列结构，未读内容）

- 任务书指定的 `C:/Users/caocaobi/.workbuddy/blobs/sessions/` **实际不存在**（`ls` 报 No such file or directory）——如实记录，未猜测替代。
- `blobs/` 真实结构（`ls -la C:/Users/caocaobi/.workbuddy/blobs/`）：**26 个两位十六进制分片目录** —— `09, 0d, 10, 1c, 2b, 40, 41, 45, 46, 4d, 4e, 4f, 5c, 5d, 66, 79, 80, 88, 93, 9d, a8, b7, c0, d2, e7, f6`。
- 分片内为内容寻址文件：抽样 `blobs/09/` 仅含 1 个 sha256 命名的 `.png`（`093c0f2d…c657d.png`, 223092 B）——blob 按 hash 前缀分片存放原始媒体/工件。**未读取任何 blob 文件内容**。
- 顶层会话相关目录（仅 `ls` 列结构）：`C:/Users/caocaobi/.workbuddy/sessions/` 含 `56836.json`（337 B）；`C:/Users/caocaobi/.workbuddy/workspace/sessions/` 存在（未深入、未读内容）。二者均受 settings.json 白名单约束（file-preset-28 `:266-275`、file-preset-31 `:294-302`，read=allow / write=ask / delete=ask）。

---

## 6. Gaps / 未命中与未覆盖范围（如实列出）

1. **`blobs/sessions` 路径不存在**：任务书要求"blobs/sessions 只列结构"，但该路径实测不存在；已改列 `blobs/` 的两级 hash 分片结构及顶层 `sessions/`、`workspace/sessions/`，未读取任何会话/blob 内容。
2. **未读内容类**：按任务书"只列结构不读内容"，未读 `blobs/*` 下任何 blob 文件、`sessions/56836.json` 内容、`workspace/sessions/` 内容、workbuddy.db 等二进制库。
3. **settings.json 重复结构的处理**：136 条 file-preset 规则属同一模式的批量枚举，本报告已按"全读并归纳分层 + 逐条列出关键代表与全部路径值"方式呈现，未对每一条逐字复述 read/write/delete 三元组（同类规则取值一致处已合并说明，特殊项 ssh/auth 已单列）；全文 1323 行确已分 4 段读毕。
4. **apiKey 脱敏**：原值为完整密钥，报告仅保留前 8 字符 `sk-lxgBA`，其余以"已脱敏"替代，符合硬约束⑤。
5. **未做任何修改**：本次为只读盘点，除本报告外未写入任何文件；未运行任何构建/测试（本任务不涉及）。

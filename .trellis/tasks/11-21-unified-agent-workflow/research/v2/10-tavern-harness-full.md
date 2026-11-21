# tavern-harness 全量全文重扫报告（v2）

> 盘点对象：`D:/Repo/Tavern-repo/tavern-harness/`（酒馆仓群唯一规范真源）。
> 盘点时间：2026-11-21。盘点方式：只读探查 + Read 工具全文精读。
> 遵守硬约束：① 凡规则/spec/SKILL.md/README/说明类文件均以 Read 全文读取（长文件分段读完），每条结论带实文出处；② 单条前台命令均 ≤10 秒；③ 全程只读，唯一写入为本报告；④ 报告全中文、结论带绝对路径出处；⑤ 无 API key/token 值进入本报告，唯一涉及的密钥线索按类型与位置描述、不写值；⑥ 所有路径均经实测，未命中项在 gaps 如实列出。

---

## 0. 盘点范围与实测清单

本次为「全量全读」重扫，实测读取的文件如下（全部经 `find`/`wc -l` 探测存在性与行数，再逐个 Read 全文）：

| 分区 | 文件数 | 说明 |
| --- | --- | --- |
| 顶层 README | 1 | `README.md`（199 行）全文 |
| registry | 5（任务点名）+ 3（补充） | rules.json（721）、categories.json（102）、skill-packs.json（81）、targets.json（377）、redactions.json（43）；另读 contributions.json、plugin-compat.json、surfaces.json 仅列目录未逐行（见 gaps） |
| specs/tavern-dev | 9 | index/host-compat/frontend-ui/degradation/offline-frontend/extension/assistant-script/testing/scripts 全文 |
| specs/tavern-card | 10 | index/critical-gates/zones/creation/worldbook/state-mvu/assets-persona/packaging/scripts/tavernweave 全文 |
| specs/tavern-host | 2 | index/myfork 全文 |
| specs/tavern-infra | 9 | index/rules-sync/skills/scripts/marketplace/desensitization/workflow/l0-global/pitfalls 全文 |
| specs/tavern-instance | 1 | index 全文 |
| generic | 10 | AGENTS.generic.md、README.md、specs/（index/interaction/planning/execution/safety/reuse/frontend/quality）全文 |
| rules | 6 | rules/README.md + generated/ 5 个 core-*.md 全文 |
| scripts | 1（任务点名） | modules/rules_sync.py（346 行）全文（头部注释+主流程） |
| skills | 36（点名的三组） | tavern-* 9 个、upstream 4 个、tavernweave 23 个 SKILL.md 全文；另读 tavernweave/_provenance.json |

实测命令样例（均为只读、秒级返回）：
- `find "D:/Repo/Tavern-repo/tavern-harness/specs" -type f -name "*.md" -exec wc -l {} \; | sort -rn` → 31 个 spec 文件，最长 298 行。
- `find ".../skills/tavernweave" -name "SKILL.md" | wc -l` → `23`（与任务「23 个写卡 skill」一致）。
- `grep -o '"layer": "[a-z]*"' registry/rules.json | sort | uniq -c` → generic 40 / card 19 / dev 14 / host 12 / infra 12 / instance 5。
- `grep -c '"id": "' registry/rules.json` → `102`。
- `grep -l "G-32" rules/generated/*.md` → 无命中（G-32~G-40 未进入生成物，见第 9 节）。

---

## 1. 整体架构与真源层级

出处：`D:/Repo/Tavern-repo/tavern-harness/README.md:1-199`。

本仓定位为 `My-repo / Myfork / Project / Git / Instance` 等酒馆仓群的**唯一规范真源**，做三件事：维护分类 spec、把短规则块注入各仓、按类别发放 skill（README.md:3-4）。

### 1.1 五类 + generic（README.md:8-19；categories.json:13-88）

| 类别 | 范围 | spec 模板 | skill pack | inject |
| --- | --- | --- | --- | --- |
| dev | 扩展/插件/助手脚本/工具 | tavern-dev-spec | dev + upstream | true |
| host | 宿主 fork/重型宿主侧工程 | tavern-host-spec | dev + infra + upstream | true |
| card | 角色卡/世界书/MVU/资料库 | tavern-card-spec | card + upstream | true |
| infra | 规则/市场/skill/脚本/知识库 | tavern-infra-spec | infra + dev | true |
| instance | 运行实例/真实数据区 | tavern-instance-spec | 无 | false |
| generic | 跨领域通用层，可整包导出 | generic/specs | 不发放 | — |

`generic` 不是仓库类别，是跨类别层；可单独复制给非酒馆项目，本仓不负责外部仓的注入与维护（README.md:19；categories.json:4-12）。

### 1.2 真源层级（README.md:21-33）

```
specs/ + generic/specs/    规范全文（唯一真源）
registry/rules.json         规则 ID、级别、摘要、spec 落点
registry/categories.json    类别、规则层、skill pack、100 行上限
rules/generated/            渲染出的短摘要（生成物）
<repo>/AGENTS.md            注入块（副本，≤100 行）
skills/                     skill 正本（含 TavernWeave 收录）
targets.json                目标仓清单与类别
```

硬约束：规范全文只住 spec；AGENTS.md 只放短摘要与 spec 入口；`rules/generated/` 禁止手改（README.md:33）。

### 1.3 维护流程（README.md:172-181）

改 spec 正文 → 改 rules.json → `rules --render` → `rules --dry-run` 逐仓 review → `rules --apply`（写前备份）→ `rules --verify`（零漂移）→ 更新 CHANGELOG 与 targets.json 版本 → 目标仓按显式路径提交推 origin。

---

## 2. registry 注册表全文提炼

### 2.1 rules.json（D:/Repo/Tavern-repo/tavern-harness/registry/rules.json）

规则索引，`version 3.0.0`，layers = generic/dev/host/card/infra/instance（rules.json:2-5）。实测共 **102 条规则**，全部 MIN/级别摘要与 spec 落点已在本次全文读取。分层统计（实测命令见第 0 节）：

- **generic 40 条 G-01~G-40**（rules.json:6-285）：G-01~G-21 MUST 覆盖问答/汇报/计划/进度/并行/子代理/授权/回收站/diff/Git/脱敏/复用/零 CDN/禁硬编码/中控/UI 文案/布局/区域/异步/失败可见/测试；G-22~G-24 SHOULD（读 spec 先设计、中文、工作流五面）；G-25~G-31 MUST（单一真源、完成有证据、多事项分行、不贴全文、opencode/workbuddy 强制子代理、子代理免费模型实时查 cost 为 0、禁简写）；G-32~G-40 MUST（禁 checkout/restore/reset --hard 回滚、dev server 独立进程禁内置后台 shell、读数同源禁假 0、禁重复造轮子、主代理只兜底、三级派发顺序不跳级、仓内角色统一入库、一文件一写者只读角色只给读、一轮并发蜂群禁串行轮询）。多数 G-32~G-40 标注来源 ST-pack-transfer。落点均为 generic/specs/*.md。
- **dev 14 条 D-01~D-14**（rules.json:286-383）：宿主差异只进 host-bridge、CSS 双前缀、纯前端可降级、跨宿主禁补丁桥、API 以官方文档为准、UI 落点只认官方文档、安装即用本地 vendor、插件独立运行、测试门 Dev E2E、开源基线、Luker 扩展平铺、前端性能预算、先盘点宿主原生能力、单一安装 URL 用 remote link。落点 specs/tavern-dev/tavern-dev/*.md。
- **card 19 条 C-01~C-19**（rules.json:384-517）：原创防火墙、标杆卡隔离附录、简中官方译名、字幕时间轴、九分区、作者帖子闭环、素材四段溯源、创作权威单一真源、卡架构三类型、世界书工程、正则三级呈现零白屏、MVU Zod/增量/回滚、资产四阶、人设与玩家代理、打包验收门、写卡脚本 ASCII、skill 本地安装、治理不越界、网络边界。落点 specs/tavern-card/tavern-card/*.md。
- **host 12 条 H-01~H-12**（rules.json:518-600）：upstream 只读只推 origin/ff-only、单一功能 PR、禁编辑上游快照、原生数据源唯一、最小权限、端口路径固定、Dev/Real 只靠端口路径、端口段位、构建测试、实例边界、浏览器自动化分工、内容指纹。落点 specs/tavern-host/tavern-host/myfork.md。
- **infra 12 条 I-01~I-12**（rules.json:601-684）：唯一真源、规范入 spec 注入 ≤100 行、市场 SSH、spec 模板嵌类别目录、pack 发放、TavernWeave 正本许可、dry-run/备份/apply/verify、脚本中控、敏感审计、历史重写、工作流五面、版本 CHANGELOG。落点 specs/tavern-infra/tavern-infra/*.md。
- **instance 5 条 N-01~N-05**（rules.json:685-719）：实例只作运行环境、数据可写先备份/源码禁改/链接禁穿、更新只走 git 或原生安装器、真实数据不进测试/仓/报告、端口路径固定。落点 specs/tavern-instance/tavern-instance/index.md。

### 2.2 categories.json（registry/categories.json:1-102）

`version 3.0.0`。generic_layer（:4-12）：id generic、spec_root generic/specs、injection generic/AGENTS.generic.md、exportable true、managed_categories []。五类各含 title/description/spec_template/spec_root/rule_layers/skill_packs/inject/managed/repo_hints。注入约定（:89-101）：`max_lines 100`、`header_lines_reserved 12`、`rule_line_format "- **{id}** {summary}"`、section_titles 六类中文标题。

### 2.3 skill-packs.json（registry/skill-packs.json:1-81）

四个 pack：
- **dev**（:5-22）：source harness，allowed_categories dev/host/infra，global_allowed true，含 9 个 tavern-* skill。
- **upstream**（:23-35）：source StageDog/tavern_helper_template，PolyForm Noncommercial 1.0.0，allowed dev/host/card，global true，含 4 个上游 skill。
- **card**（:36-67）：source LiarMTTT/TavernWeave，allowed 仅 card，`global_allowed=false`，含 23 个 TavernWeave skill（:43-65 逐项列出，与实测 23 个文件一致）。
- **infra**（:68-79）：allowed infra/host，global true，含 3 个 skill（plugin-ecosystem、code-quality-workflow、rolecard-workshop-ops）。

### 2.4 targets.json（targets.json:1-377）

`version 3.0.0`，path_root `${TAVERN_ROOT}` 由 scripts/modules/paths.py 解析、默认 harness 父目录；block_marker `TAVERN-RULES`（:2-8）。`repos` 共 24 条：dev 5（ST-BgLoader/ST-chatfilesys-rebuild/ST-pack-transfer/ST-Switcher/ST-shujuku-rebuild）、host 4（Luker/PureTavern/SillyTavern-Timelines/ST-Delegation-of-authority）、card 6（Bocchi_the_rock 及 MNP/btr/oc/tavern 五子模块、BangDream 已禁用）、infra 3（tavern-harness 自身、TavernWeave、agent-foundry-vault，均 inject=false）、instance 6（Dev 下 6 个 + Cloud-Luker/keepalive，managed=false inject=false）。注意 `excluded`（:323-376）13 项，含 JS-Slash-Runner/*（目录不存在）、多个 Git/上游仓（Launcher/tavern_sync/tavern-tanuki 只审计不注入）。安全相关 note 仅按位置描述：ST-Switcher 嵌套实例仓 remote 已剥离 PAT（:57）、nocturne_memory 跟踪脚本含本机路径/邮箱待 owner 决定（:308）——均不含具体值。

### 2.5 redactions.json（registry/redactions.json:1-43）

`version 1.0.0`。path_replacements（:4-15）：按 from 长度从长到短匹配，把 `D:\Repo\Tavern-repo`/`D:/Repo/Tavern-repo` → `<TAVERN_ROOT>`、Instance 各路径 → `<INSTANCE_ROOT>`、`D:\Repo`/`D:/Repo` → `<REPO_ROOT>`、`C:\Users\caocaobi` → `~`。skip_dirs（:16-25）含 .git/.backups/.archive/node_modules/dist/docs/research/docs/logs/docs/exports。skip_extensions（:26-42）含图片/压缩包/PDF/db/sqlite/字体等。本表是脱敏替换规则，本身无凭据值。

---

## 3. spec 全文提炼（重头，规则全文收全）

### 3.1 tavern-dev（9 个，路径前缀 specs/tavern-dev/tavern-dev/）

- **index.md**（56 行）：dev 入口，D-01~D-12 索引，8 步阅读顺序，开发前/交付前检查，明确「写卡 23 skill 不得装 dev 仓，dev 仓只用 dev+upstream pack」「宿主 fork 规则不适用普通扩展」（index.md:52-56）。
- **host-compat.md**（69 行）：四宿主 SillyTavern/Luker/PureTavern/TauriTavern；判据：用宿主能力前先确认可用、宿主差异集中单一 host-bridge、禁翻宿主源码找内部函数（:15-40）；禁业务层宿主名判断、禁宿主补丁类能力做跨宿主核心功能（:50-55）。
- **frontend-ui.md**（104 行）：MR-15~MR-25 全文——滚动容器唯一（overflow-x hidden、禁 overflow:scroll、100dvh 带 100vh 兜底）、动态分格禁拖拽、分隔条白名单、美观优先于塞下（退让顺序：换行/堆叠→容器滚动→隐藏次要→纯图标带 aria-label）、无重复入口、全平台一致、全屏语义、单一模板源、失败不静默、禁硬编码、性能预算（交互≤100ms、拉取≤10s）（:6-104）。
- **degradation.md**（73 行）：不变量「后端不可用时纯前端路径全功能」；适配器经依赖注入接缝、核心层不感知后端、特性检测而非版本假设、卸载后可回退数据不孤儿；禁把浏览器存储当事实源、禁核心层 import 后端（:7-59）；证据锚点：ST-BgLoader 存储倒置返工、Authority 样板（:63-68）。
- **offline-frontend.md**（72 行）：零 CDN（nocdn）、单文件自包含（htmlone）、`file://` 可运行（htmlc2r）三条判据与 grep 检查命令、人工验证必做一步（:15-44）。
- **extension.md**（157 行）：L1-MR-1~MR-14 全文——插件独立运行可降级、事实源在服务端原生目录、CSS 双前缀铁律+CI 自查、UI 落点只认官方文档、API 以官方文档为准、三形态同构、有界等待 settle、Worker terminate 后置空、rAF 合帧、多入口同源同改、装完即用本地 vendor、Luker 扩展平铺禁嵌套 third-party、npm test 全绿、开源安全基线（:8-157）。含 commit `034b7ab`、2026-09-13 存储倒置等真实事故锚点。
- **assistant-script.md**（220 行）：L1-JSR-1~JSR-20 全文——禁 DOMContentLoaded 用 `$(()=>{})`/pagehide、index.html 只静态 body、iframe 禁 vh、teleport/iframe 样式分叉（禁/优先 tailwindcss 的判据）、接口优先级高层 API、技术栈 TS+vue+zod+jquery+gsap 禁 nodejs 库、klona 去 proxy、vue-router 双约束、MVU 前置等待、zod4 硬性写法、MVU 卡目录约定、区分独立脚本 vs MVU 增补、流式楼层界面本质是脚本、示例文件夹禁删、dist 用 ours、launch.json 防泄漏、chrome-devtools 自读自操、符号链接范式已腐烂警示、资料索引只写公开来源（:6-220）。
- **testing.md**（74 行）：D-09 测试门与 E2E 隔离（测试全绿、产物一致、启动白名单断言 `{8001,8003,8899}`、环境变量无默认值、禁读实例聊天、禁跨实例拷 data）、D-12 性能预算表（:5-74）。
- **scripts.md**（48 行）：中控/登记/禁硬编码，一仓一脚本目录、模块登记、统一 --help/--list/--dry-run/--verify/--apply、酒馆特有禁令（不硬编码宿主地址/端口/实例路径/8000/3000）（:5-48）。

### 3.2 tavern-card（10 个，路径前缀 specs/tavern-card/tavern-card/）

- **index.md**（67 行）：C-01~C-18 索引，9 步阅读顺序，开卡前/交付前检查，明确只用 card+upstream pack（:6-67）。
- **critical-gates.md**（130 行）：13 条铁律→规则映射表（:5-21）；C-01 原创防火墙、C-02 标杆卡隔离附录（解释 AGENTS「禁嵌原文」与 critical_gates「原文一字不改嵌代码块」按场景拆分）、C-03 简中官方译名（反例「伊地知星歌」误作「清水星歌」）、C-04 字幕时间轴、C-18 治理不越界、C-19 网络边界（默认只访问四大官方酒馆仓/内置插件/Discord 官方公开内容）（:25-130）。
- **zones.md**（103 行）：C-05 九分区表（raw 不跟踪只读、analysis 跟踪镜像、workspace、drafts 只增、build 生成、db 二进制不跟踪真源 project.db、code 唯一 .py 父目录 cli.py 派发、frozen 禁触、docs 描述性）；C-06 作者帖子单套闭环（by-publisher/uid/tid 镜像、overview 治理区、非叶子仅 README）；命名纪律；联邦打包唯一出口 main/build/federation/（:5-103）。
- **creation.md**（80 行）：C-07 素材四段溯源 fragment→claim→entry→evidence（稳定 ID、推断标注）、C-08 创作权威单一真源（YAML front matter、状态机 candidate→proposed→confirmed→driver-approved-design→implemented→driver-accepted，自动化最多到 implemented）、C-09 卡架构 text/mvu_zod/hybrid（完成卡必有开场白+世界书、新卡传统字段留空）（:5-80）。
- **worldbook.md**（88 行）：C-10 世界书按场景信息需求组织、native 优先、正文与配置成对、稳定 ID、unknown 字段保留、禁递归扫描；四条 MVU 必备条目（initvar/变量列表/mvu_update 规则/输出格式）；C-11 三级呈现 L1 纯文本/L2 轻标记/L3 富界面、零白屏兜底、正则不匹配保留原文（:5-88）。
- **state-mvu.md**（63 行）：C-12 响应式状态机+Zod schema+增量补丁+历史回滚；字段链路 schema→初始化→更新→投影→读者→渲染→回写→清理/迁移→示例；Zod4 约束（prefault 优先、禁 passthrough/strict、transform 不用 context、extend 仅 object/looseObject/strictObject、Schema.parse 幂等、写回前 klona 去 proxy）（:5-63）。
- **assets-persona.md**（66 行）：C-13 资产四阶 raw→raw_json→human_readable→ledger（每阶 manifest：来源/时间/哈希/脚本）；C-14 人设分层与情境白描、过载反应链、玩家代理默认 player-controlled、玩家档案与真人隐私分离、禁冒用真人身份（:5-66）。
- **packaging.md**（48 行）：C-15 源码与产物分离、打包与验收门分离，10 道门清单（源码检查/产物重建/安装文件/宿主重新发现/浏览器预览/真实 ST/人工验收/Git/打包/发布，后四道需用户授权），未授权不打包/发布/覆盖用户卡（:5-48）。
- **scripts.md**（38 行）：C-16 写卡脚本纯 ASCII 英文、数据外部传参、.py 只在 code/、cli.py 派发、registry.json 登记、禁 shell 重定向写源码、命令后台并行单条 ≤10s、回收站、lint 通过（:5-38）。
- **tavernweave.md**（86 行）：C-17 写卡 skill 只在 `.agents/skills`/`.claude/skills`、全局不装；23 个 skill 清单（:11-35）；四项 AND 门禁（targets 分类 card + 受管指令文件 + 写卡内容 + 本地写卡主 skill，全局不算授权）（:37-46）；前门块由 manage-host-front-door.ps1 管理、两者只生效一个；许可 PolyForm Noncommercial 1.0.0 / Copyright 2026 LiarMTTT（:63-77）。

### 3.3 tavern-host（2 个，路径前缀 specs/tavern-host/tavern-host/）

- **index.md**（48 行）：H-01~H-12 索引，阅读顺序，交付前检查 11 项，只用 dev/infra/upstream pack。
- **myfork.md**（192 行）：L1-MF-1~MF-16 全文——upstream 只读只推 origin、单一功能 PR、禁编辑 apps/web/legacy/upstream 快照（改动优先级：公开函数→legacy-hook→独立 CSS/模块→版本化 patch）、原生 message.extra/chat.jsonl 唯一数据源禁私有数据库、最小权限、端口固定显式失败（PureTavern 8899、Timelines 8003）、四层职责边界（server-plugin/authority-core/sdk-extension/runtime+managed，8 步顺序，installable 同步触发）、六条禁区（禁浏览器直连 core/绕过 PermissionService/手写数据文件路径/trivium.private 当 embedding/jobs.background 当任意代码执行/mapping integrity 当热路径）、Dev/Real 只靠端口路径（8001 Dev ST/8002 Real ST/8003 Dev Luker/8004 Real Luker，版本完全相同）、Timelines 图算法硬约束（Worker、父节点预索引、关键节点保护不变量）、可选集成 5 态机（absent/disabled/connecting/ready/error，冷却 60s）、内容指纹 FNV-1a、构建门、E2E 启动断言四条、Playwright vs chrome-devtools 分工（:6-192）。

### 3.4 tavern-infra（9 个，路径前缀 specs/tavern-infra/tavern-infra/）

- **index.md**（51 行）：I-01~I-12 索引，8 步阅读顺序，交付前检查 10 项。
- **rules-sync.md**（92 行）：分层表（spec 无限/索引短/注入 ≤100 行/skill 不限）；I-01 唯一真源、I-02 规范入 spec 注入短摘要（生成流程 categories+rules → render_rules.py → generated → sync_tavern_rules.py → AGENTS 块）、I-07 dry-run/备份/apply/verify（备份到 .backups/rules/<repo>/<file>.<ts>.bak，不在目标仓）、I-12 版本 CHANGELOG（:5-92）。
- **skills.md**（77 行）：Pack 定义表（dev/upstream/card/infra）、硬约束（card global=false、同名冲突失败）、I-05 按 pack 发放、I-06 TavernWeave 正本字节一致/许可/commit、harness 与 TavernWeave 重叠边界四对（tavern-ui-style vs shadcn-tailwind-ui 等）（:5-77）。
- **scripts.md**（76 行）：双入口 harness.py（主）+harness.mjs（薄转发）、模块登记 registry.json、命令面 doctor/rules/skills/spec/audit/recycle/progress/verify、模块约定输出标记 `[DRY-RUN]`/`[APPLIED]`/`[VERIFY]`（:5-76）。
- **marketplace.md**（71 行）：I-03 私有市场源必须 SSH `git@github.com:<owner>/<repo>`（gh:/github: 前缀走 raw.githubusercontent.com 对私有仓 404）、I-04 spec 模板 path 内嵌类别目录映射到 `.trellis/spec/<category>/`、index.json 五个 spec 条目、workflow 保持原生模板末尾纯追加（:5-71）。
- **desensitization.md**（79 行）：I-09 敏感审计覆盖已跟踪文件/Git 配置/remote/历史，报告脱敏只写 file:line+类型+前几位或长度；扫描项；**当前已知（2026-11-17）表**（:32-42）：P0 三项（嵌套 ST-Switcher remote 内嵌 PAT 已剥离需轮换、Bocchi 跟踪文件含真实 sk- key 已进历史当前树已替换需轮换+历史重写、Launcher Luker-docker/data 未跟踪凭据已补 .gitignore 需轮换）、P1 四项（nocturne_memory 脚本含本机路径/邮箱、tavern-harness 文档含本机路径/用户名、tavern-tanuki 运行时远程加载器、多仓 .gitignore 缺项）——仅记录类型与位置，不含密钥值；I-10 历史重写 8 步（bundle 备份、限定仓、filter-repo、--replace-text、git log -S 零命中、只强推 origin --force-with-lease、通知协作者、记录 CHANGELOG），豁免：origin 指上游的仓不强推（:44-79）。
- **workflow.md**（90 行）：五面联动表（skills/MCP/agent/配置/TDD）、进度文件 PROGRESS/NEXT、TDD 四层、MCP 纪律、Agent 配置纪律、子代理并行（opencode/workbuddy 必开）、子代理免费模型（实时查 cost=0）、禁简写（:5-90）。
- **l0-global.md**（298 行）：**L0 全局规则全文 L0-1~L0-17**。L0-1 实例边界（数据可写·源码禁改·链接禁穿，判据 git check-ignore，2026-09-27 由「一律只读」改写，更正「与全局同源」错误标注）、L0-2 计划先行、L0-3 检索双通道、L0-4 diff 块级编辑、L0-5 交互问答、L0-6 PARDON 安全门禁、L0-7 Git 推送纪律+多会话共享工作区提交边界（显式 pathspec、校验暂存区、项目覆盖节、重建工具写盘前 --verify、优先 worktree）、L0-8 子代理纪律（并发提速、非阻塞宿主才开、模型用户指定、不写死模型名、含 v1.1~v1.3 重写修正记录）、L0-9 宿主适配只进桥接层、L0-10 CSS 作用域双前缀（2026-09 真实事故）、L0-11 纯前端优先适配器降级、L0-12 跨宿主禁 Host Bridge（supportedPackageVersions ["1.18.0"]）、L0-13 测试即质量门零回归、L0-14 文档先行(SHOULD)、L0-15 中文(SHOULD)、L0-16 端口段位（8001-8004 实例独占、8000 禁、3000 系统保留、周边工具 3010 起、8899/4173/8233/6080 已登记）、L0-17 Trellis 工程纪律（交付物落 .trellis/spec、spec 自包含、市场源 SSH，含 2026-09-25 实测证据）（:1-298）。
- **pitfalls.md**（252 行）：**坑与教训全文 P-1~P-19**，每条带真实案例与后果：P-1 真源不在推送库整体消失、P-2 同步器有损截断、P-3 规则自相矛盾过时、P-4 符号链接/@引用静默失效（含第二次事故：三文件名同一物理文件写三次叠三个块，须 realpath 去重）、P-5 裸 CSS 污染（已发生）、P-6 Worker 未置空挂死、P-7 无界等待、P-8 高频回调卡顿、P-9 浏览器存储当事实源返工、P-10 Luker third-party 嵌套覆没、P-11 Dev/Real 差一端口误连（最大风险）、P-12 origin 误指上游、P-13 内部实现当公开 API、P-14 8000 六处互抢、P-15 3000 三方撞车、P-16 目录名语义倒挂（TauriTavern 1289 文件）、P-17 资料索引写本机路径静默悬空、P-18 并发会话共享工作区提交互污染（gitignore 让脏门禁失效）、P-19 写穿链接污染工作区仓（1090 条穿透写）；附变更记录 v1.1~v1.5（:1-252）。

### 3.5 tavern-instance（1 个）

- **index.md**（73 行）：N-01~N-05 全文——实例只作运行环境不注入、三类边界表（运行时数据被 .gitignore 覆盖可增删改先备份/宿主源码被 git 跟踪严禁改/穿透链接严禁写穿）、更新只走 git pull --ff-only 或原生安装器、真实数据不进测试/仓/报告、端口路径固定测试只连 Dev（:6-73）。

---

## 4. generic 通用层全文提炼（路径前缀 generic/）

- **AGENTS.generic.md**（53 行）：G 层短注入，按「交互与计划/执行与安全/复用与本地化/前端与质量」四组列 G-01~G-31 摘要（注意：摘要只到 G-31，未含 G-32~G-40），读取顺序三步（:1-53）。
- **README.md**（46 行）：通用包说明，包里 9 个文件清单、怎么用（整包复制、AGENTS.md 顶部加一行声明）、不包含什么（酒馆宿主/实例/端口/MVU/Trellis/具体模型名端口路径）、维护边界（先改 spec 再改摘要）、当前版本 v3.0.0-dev（:1-46）。
- **specs/index.md**（38 行）：规则地图（7 个 spec 文件→G 条映射）、使用顺序、分级 MUST/SHOULD、项目覆盖四要素（:1-38）。
- **specs/interaction.md**（133 行）：G-01 问答（每轮≥2 问、首项推荐、重大设计最低五项内容）、G-02 工具调用前可见汇报、G-27 多事项物理分行（禁连词/分隔符/括号）、G-28 不贴完整文件、G-23 中文、G-31 禁简写（:5-133）。
- **specs/planning.md**（99 行）：G-03 多项改动先落计划（含模板）、G-04 用文件记录进度（PROGRESS/NEXT、续跑协议）、G-22 改前读 spec 复杂功能先设计（复杂判定五条）（:5-99）。
- **specs/execution.md**（122 行）：G-05 独立任务并行命令非阻塞、G-06 子代理使用纪律、G-24 工作流五面覆盖、G-29 opencode/workbuddy 强制子代理（独立任务至少 2 路、宿主限制也开）、G-30 子代理只用免费模型（实时查 cost.input=0 且 output=0、记录 providerID/modelID、失败不降级付费）（:5-122）。
- **specs/safety.md**（140 行）：G-07 高风险先授权六类表、G-08 删除走回收站/归档（含 Windows VisualBasic SendToRecycleBin 参考实现、非 Windows 移 .archive+MANIFEST.json）、G-09 diff 块级编辑、G-10 Git 纪律（显式 pathspec、禁 add -A/-u/.）、G-11 零泄露（grep sk-/ghp_/BEGIN PRIVATE KEY）、G-25 单一真源四层表（:5-140）。
- **specs/reuse.md**（119 行）：G-12 先检索复用不自造 UI/DB、G-13 运行时零 CDN（含 grep 命令与例外）、G-14 脚本禁硬编码、G-15 一仓一脚本目录中控派发（:5-119）。
- **specs/frontend.md**（126 行）：G-16 文案短禁合并表达（含反例与改法）、G-17 布局紧凑必须截图检查（四类截图证据、自动化断言 scrollWidth<=clientWidth）、G-18 区域用阴影/色差禁线条分割/边框滥用/卡片套卡片/中控台风格（含与「分割线」冲突的最终裁定：以禁止线条为准）（:6-126）。
- **specs/quality.md**（119 行）：G-19 异步有界（await settle、Worker 置空、rAF 合帧）、G-20 失败不静默进度可见、G-21 测试全绿零回归（四层测试表）、G-26 完成必须有可复现证据（:5-119）。

---

## 5. rules/generated 结构与机制（路径前缀 rules/）

- **README.md**（45 行）：声明本目录是生成摘要不是真源；目录 5 个 core-*.md；生成命令 `python scripts/harness.py rules --render`；渲染器读 categories.json+rules.json；硬约束禁手改、≤100 行、每条规则有 spec 落点；旧文件在 docs/archive/rules-v2/（:1-45）。
- **generated/core-dev.md**（62 行）：通用红线 G-01~G-31 + 酒馆开发红线 D-01~D-12 + 规范入口 `.trellis/spec/tavern-dev/index.md` + 技能策略（允许 dev/upstream，禁止 card/infra）。
- **generated/core-host.md**（62 行）：G-01~G-31 + H-01~H-12 + 入口 tavern-host + 允许 dev/infra/upstream 禁 card。
- **generated/core-card.md**（69 行）：G-01~G-31 + C-01~C-19 + 入口 tavern-card + 允许 card/upstream 禁 dev/infra。
- **generated/core-infra.md**（62 行）：G-01~G-31 + I-01~I-12 + 入口 tavern-infra + 允许 infra/dev 禁 upstream/card。
- **generated/core-instance.md**（55 行）：G-01~G-31 + N-01~N-05 + 入口 tavern-instance + 允许无、禁止全部。
- 每个生成物头部均写「本块由 tavern-harness 生成，请勿手改正文／规范全文在 `.trellis/spec/`；项目特例写文末项目覆盖」（如 core-dev.md:3-4）。

---

## 6. rules_sync.py 机制（scripts/modules/rules_sync.py，346 行全文）

头部注释（:1-7）：「Render and sync category rule blocks to target AGENTS.md files. Truth lives in specs/. This module builds a short injection block from registry/rules.json + registry/categories.json and writes it into targets. Default is dry-run; --apply writes with backups; --verify is read-only.」

关键常量（:24-34）：ROOT=上两级；CATEGORIES/RULES/TARGETS/GENERATED/BACKUP_ROOT 路径；START=`<!-- TAVERN-RULES:START`、END=`<!-- TAVERN-RULES:END -->`、OVERRIDE_RE（匹配「## 项目覆盖」到 END）、HASH_RE（`内容哈希: sha256:[0-9a-f]{64}`）。

主流程函数：
- `norm`/`sha`（:41-46）：CRLF 归一后 SHA-256。
- `render_body`（:49-88）：按 categories 的 rule_layers 顺序从 rules.json 选各层规则，逐条输出 `- **{id}** {summary}`；末尾加规范入口与技能策略（允许/禁止 pack）。**这正是生成物只含 G-01~G-31 的机制来源：它渲染 rules.json 中该层的全部规则**。
- `render_block`（:91-108）：拼头部（版本/生成器/真源/类别/同步时间/内容哈希）+ body + footer（## 项目覆盖占位 + END）。哈希只覆盖规则正文。
- `find_block`/`extract_override`/`compose_with_override`/`plan_text`（:111-148）：定位块、保留项目覆盖节、按哈希决定是否 append/skip/replace。
- `backup_file`（:151-157）：备份到 `.backups/rules/<safe repo>/<file>.<UTC时间戳>.bak`。
- `file_dirty`（:160-168）：`git status --porcelain` 判断目标文件是否脏。
- `target_repos`（:171-181）：按 enabled/inject/only/category 过滤目标。
- `write_generated`（:184-197）：渲染并写 `rules/generated/core-<key>.md`，逐类统计行数，>max_lines(100) 标 TOO LONG 并返回失败。
- `verify_target`（:200-221）：对每目标每个 files 校验块存在、hash 一致、类别一致，零漂移判据。
- `main`（:224-342）：互斥参数 --list/--dry-run/--apply/--verify/--render，附 --show/--repo/--category/--path/--file/--targets/--diff-out/--allow-dirty；--render 走 write_generated；--show 打印单类预览；--path 支持 tavern-init 临时仓；--verify 逐仓 PASS/FAIL 并报 `zero drift`；否则逐仓渲染块、检查行数上限、apply 前脏工作区门禁（可 --allow-dirty 跳过）、逐文件 plan_text 生成 unified diff，apply 时先备份再写盘，dry-run 只打印 DIFF，--diff-out 可写汇总 diff，末尾输出 `[DRY-RUN]/[APPLIED] changed=N repos=M`。

---

## 7. skills 清单梳理（实测 36 个 SKILL.md 全文）

### 7.1 tavern-* 自有 dev skill（9 个，skills/<name>/SKILL.md）

| skill | 角色（据 frontmatter description） |
| --- | --- |
| tavern-authority-integration | 接入 Authority（STAuthority）后端增强：SQL/KV/Blob/文件/HTTP/Jobs/SSE/Trivium/Agent Runtime、权限弹窗、Security Center、安装态探测、适配器降级；含 v1.6.8 真机接口形状清单（probe 无 ok 字段、sql.query 返回信封、fs 位置参数、readDir 大写、写文件父目录先建）与六禁区、mock 必须照真机形状（SKILL.md:63-129） |
| tavern-browser-automation | Playwright 1.62.1 回归/CI + chrome-devtools MCP 一次性诊断；启动断言 Dev 白名单 {8001,8003,8899}、环境变量无默认值、禁自动改端口、产物禁写实例目录（:12-95） |
| tavern-dev-workflow | 编排器，只做路由不复制规则正文；九 skill 全景；流程 A 开任务/B 拆 PR/C 改规则八步；硬边界不改副本/不写实例/不复制正文/不用符号链接（:8-97） |
| tavern-helper-dev | 酒馆助手入口路由层；30 秒判型（index.ts+index.html=界面，仅 index.ts=脚本）；路由到上游 4 skill；L1-JSR-1~20 增量条目索引；L1-JSR-20 路径悬空问题（:28-130） |
| tavern-host-compat | 四宿主差异判定；Authority 服务端插件视角矩阵（ST 完整可用、Luker 核心可用/桥接层不可用、PT/TT 不可用）+ 扩展开发形态映射（互补两表）；Host Bridge 版本门禁机制；L0-12 判定流程（:34-99） |
| tavern-luker-plugin-dev | Luker 插件开发速查；前端扩展五步/服务端插件五步；硬禁区五条（禁 Host Bridge、优先 Context API、用 readPluginFloors、switch on reason、namespace 不混用）（:29-67） |
| tavern-plugin-ecosystem | 插件生态接缝图入口；17 条共享接缝 + 适配台账，数据放 registry/surfaces.json 与 plugin-compat.json（第四类落点，不随 spec 模板复制）；MCP 五工具；whoTouches 分区（thirdParty 不许 needs-work）（:15-93） |
| tavern-ttavern-dev | TauriTavern 纯前端扩展；`window.__TAURITAVERN__` API（locate/search/store/metadata/history/layout）；完整历史契约（chat 是完整数组、windowInfo().mode 恒 off、禁写「数组截断」兼容分支）；ST→TT 迁移对照；移动端布局（:6-238） |
| tavern-ui-style | 注入式酒馆插件 UI 编排铁律；来源 ST-zip-converter 四条真实事故 + C-001 回流；CSS 双前缀、主题变量、注入三铁律、控件文案、幂等自愈、生命周期（:6-63） |

### 7.2 upstream skill（4 个，skills/upstream/<name>/SKILL.md）

均带「来源与边界」注（source StageDog/tavern_helper_template，commit `f447e54f4effc7980891d89ab7e9b3c9aa02737e`，PolyForm Noncommercial 1.0.0，重叠以规则块为准，正文一字未改）：
- **mvu-variable-framework**（290 行）：waitGlobalInitialized('Mvu')、stat_data、Schema.parse、parseMessage、COMMAND_PARSED/VARIABLE_UPDATE_ENDED 事件与诸多 zod clamp 示例。
- **mvu-character-card**（219 行）：角色卡目录结构、zod4 schema 要求（rtask/rule 英文提示词块）、脚本注册、defineMvuDataStore、世界书四条目与变量更新规则格式。
- **tavern-helper-script**（112 行）：脚本 jquery 作用于宿主页、vue 挂载、teleportStyle vs createScriptIdIframe 样式分叉（禁/优先 tailwindcss）、设置与按钮。
- **tavern-helper-frontend**（50 行）：index.html 只静态 body、图标、iframe 禁 vh/禁横向滚动条。

### 7.3 TavernWeave 写卡 skill（23 个，skills/tavernweave/<name>/SKILL.md）

来源 `LiarMTTT/TavernWeave`，commit `052f86917db3b462e72ceeada16075f68f17c1bb`，PolyForm Noncommercial 1.0.0，Required Notice `Copyright 2026 LiarMTTT`（_provenance.json:1-9）。_provenance.json 逐 skill 逐文件记录 SHA-256；`skill_count: 23`。实测 23 个 SKILL.md 全部读完：activate-tavernweave-soul、build-work-library、code-quality-workflow、consult-tavernweave-library、orchestrate-project-blueprint、reflect-on-vibe-code-growth、rewrite-natural-prose、rolecard-workshop-ops、shadcn-tailwind-ui、sillytavern-api-reference、sillytavern-card-components、sillytavern-card-pipeline、sillytavern-component-update、sillytavern-database-rolecards、sillytavern-embedded-ui、sillytavern-extension-dev、sillytavern-media-live2d-runtime、sillytavern-render-regex-pipeline、sillytavern-rolecard-performance、sillytavern-rolecard-security、sillytavern-runtime-debug、tavern-card-builder、worldbook-design-and-writing。

共同模式：每个 SKILL.md 含 frontmatter（name/description）+ `tw-guidance-entry`（大白话沟通基线）+ `tw-plugin-runtime-entry`（插件运行时契约）+ 领域流程；大量 skill 强调「默认只读、写前走 consult-tavernweave-library 的 A0 路由回执、静态验证不等于真机验收、driver-accepted 只能用户写、不扩大权限/不暴露凭据」。核心 skill 要点：
- **consult-tavernweave-library**：路由中心，离线 picker 含 462 design/194 motion/86 concept/1609 ledger/89 sandbox；A1 私有 driver master 不在公开快照；243 个来源筛查 JSON 不分发（:74-102）。
- **code-quality-workflow**：AUDIT→SWEEP→GATE→CHANGE→VERIFY 状态机；只读请求停在只读态；rewrite 硬停需批准；P0~P3 分级；patch 预算（local-fix<80 行、staged-refactor<200 行）（:23-224）。
- **orchestrate-project-blueprint**：四态账本、Core Spine/First Playable/Growth Tracks/Parking Lot、blueprint 三档、`runtimePersistentBlueprintBudget=0`、进度画板百分比不等于驾驶员验收（:70-154）。
- **tavern-card-builder**：三类型 text/mvu_zod/hybrid、创作权威、字段链路、开场策略、分层交接，稳定规则「完成设计不等于可打包/发布」（:22-235）。
- **sillytavern-card-pipeline / -components / -component-update**：区分整卡打包、组件拆解与最小组件更新；静态检查与真机门分离；region loader、embedded required 依赖、source parity。
- **sillytavern-rolecard-security**：只读安全审计，危险 DOM sink/动态执行/远程加载器/通配 postMessage/凭据形状，不执行内容、不打印密钥值、默认 fail-on high。
- **sillytavern-runtime-debug**：真机取证与验收闭环，浏览器驱动能力契约、帧映射、分层诊断、验收矩阵，离线预览不能关闭真机门。
- **rolecard-workshop-ops**：静态目录/Gateway/对象存储/OAuth/审核/反向代理的运维诊断；只读默认；参数表含 SECRET_CONFIG 占位符（不读值）；CORS/OAuth/部署/回滚门。

---

## 8. 关键发现（跨文件综合，均带出处）

1. **规则真源与注入严格分层**：全文只在 specs/generic/specs，registry/rules.json 只存短摘要与落点，注入块 ≤100 行，生成物禁手改——README.md:21-33、rules-sync.md:5-46、rules/README.md:36-41、G-25（safety.md:110-129）、I-01/I-02（rules-sync.md:14-46）。
2. **更新规则的标准动作是 render→dry-run→apply→verify 四步，写前备份到真源仓 .backups**：rules-sync.py:184-221/246-291、rules-sync.md:48-72、I-07。
3. **子代理纪律在本仓群高度强化且写入多文件**：G-06/G-29/G-30/G-36~G-40、L0-8、workflow.md:57-73、execution.md:87-113——opencode/workbuddy 必开子代理、模型必须实时查 cost=0 的免费模型、禁写死模型名、一轮并发蜂群禁串行轮询、一文件一写者。
4. **实例边界 2026-09-27 由「一律只读」改为三类可判定边界**：L0-1 与 pitfalls v1.5.0（l0-global.md:7-39、pitfalls.md:245）、N-02（instance/index.md:17-30）——运行时数据可写先备份、宿主源码禁改、链接禁穿，判据 git check-ignore。
5. **Dev/Real 误连是当前最大风险**：端口 8001/8002/8003/8004 仅差 1 且版本完全相同，E2E 启动白名单断言、环境变量无默认值、禁改端口——P-11（pitfalls.md:113-120）、L1-MF-10/15（myfork.md:113-173）、testing.md:29-45、tavern-browser-automation SKILL.md:37-56。
6. **写卡 skill 门禁是四项 AND 且 global_allowed=false**：card pack（skill-packs.json:36-41）、C-17（tavernweave.md:5-46）、四项 AND（tavernweave.md:37-46）。
7. **符号链接/@引用分发被明确废弃，因失效静默**：P-4（pitfalls.md:36-49）、L1-JSR-19（assistant-script.md:183-199）、tavern-dev-workflow SKILL.md:86。
8. **反「造轮子」与「主代理只兜底」是反复强调的红线**：G-12/G-14/G-15/G-35/G-36、L0-3、reuse.md:5-29、execution.md:54-83。
9. **自动化/静态验证不得冒充真机或人工验收**：G-21/G-26、C-15 门清单、quality.md:83-108、packaging.md:9-32，以及多个 TavernWeave skill 的「driver-accepted 只能用户写」。
10. **TavernWeave 收录为字节级、许可与来源完整**：I-06（skills.md:43-59）、tavernweave.md:70-77、_provenance.json 逐文件哈希。

---

## 9. 漂移与需注意点（基于实证，供决策参考）

1. **【明确漂移】G-32~G-40 未进入生成物**：registry/rules.json 已登记 generic 40 条（G-01~G-40，rules.json:224-285），但 5 个 rules/generated/core-*.md 的「通用红线」只到 G-31（如 core-dev.md:8-38）。实测命令 `grep -l "G-32" rules/generated/*.md` 无命中。按 rules_sync.py:184-197 的 render_body 逻辑，`rules --render` 会把 rules.json 中该层全部规则渲染进去，说明当前生成物是渲染前的旧快照，与索引不同步；generic/AGENTS.generic.md 摘要同样只到 G-31（AGENTS.generic.md:1-53）。这属实需要按 README.md:172-181 流程重新 render/verify 的候选问题（本报告只读未执行）。
2. **【文本不一致，非规则漂移】规则块 marker 命名两写**：targets.json:5 用 `TAVERN-RULES`（带连字符），rules_sync.py:31-32 用 `TAVERN-RULES:START`/`TAVERN-RULES:END -->`（带冒号注释形式）；rules-sync.md:11 与 myfork.md 正文有 `TAVERN_RULES`（下划线）表述。实现以 rules_sync.py 常量为准，说明类文本存在三种写法。
3. **【历史文本】部分 spec/skill 仍引用迁移前路径**：tavern-dev-workflow SKILL.md:91-97 引用 `rules/pitfalls.md`、`rules/groups/*.md`（现为 specs/tavern-infra/tavern-infra/pitfalls.md，且 groups/*.md 未在当前 rules/ 存在）；tavern-helper-dev SKILL.md:103-114 记录 L1-JSR-20 路径悬空为待修项。这些是 skill 正文转述旧真源位置的痕迹，未影响规则判定（规则本体已迁 specs/）。
4. **【安全线索，已脱敏】** desensitization.md:32-42 登记 P0/P1 若干项（PAT 内嵌 remote、真实 sk- key 进历史、未跟踪凭据、本机路径/邮箱等）。本报告仅记录类型与文件位置，不含任何密钥值；按 I-10 需轮换/历史重写，属用户动作，本次未触碰。

---

## 10. gaps（未能覆盖/未命中/未执行的项，如实列出）

1. **registry 中 contributions.json（47 行）、plugin-compat.json（72 行）、surfaces.json（528 行）未逐行全文读**：任务点名的 registry 五个 JSON 已全文读，这三个为补充目录项，本报告只在 tavern-plugin-ecosystem SKILL.md 转述层面提及 surfaces.json（17 条接缝、unverified 区、判据只读 surfaces.json）。若需这三个文件的逐条内容，需另开一轮。
2. **TavernWeave 23 个 skill 的 references/、scripts/、assets/、tests/ 子文件未逐一全文读**：本次按「SKILL.md 全文」覆盖 23 个写卡 skill 的主文件；_provenance.json 已读全（逐文件哈希清单）。各 skill 的 references（如 reference design-wiki、st-guides 等数百文件）与脚本源码未逐一读，报告对它们的描述基于对应 SKILL.md 的转述。
3. **9 个 tavern-* skill 的 references/ 与 agents/openai.yaml 未逐一全文读**：如 references/luker-development.md、permissions.md、host-matrix.md、workflow-playbook.md、ttavern-api.md、matrix.md 等仅在 SKILL.md 引用层面提及。
4. **其他顶层与目录文件未纳入本次全文**：CHANGELOG.md（36150 字节）、NEXT.md、PROGRESS.md、index.json（54 行）、docs/、workflows/、mcp/、scripts/ 除 rules_sync.py 外的模块、skills-src/、.archive/、.backups/、.githooks/、rules/generated 之外的脚本与测试均未逐行读——任务点名清单未包含它们。
5. **未执行任何校验/渲染/同步命令**：按只读硬约束与「禁止 AI 自测」，本报告未运行 `rules --render`、`--verify`、`doctor`、`verify` 等会写盘或自测的命令；第 9 节的漂移结论来自静态比对（rules.json 与生成物、实测 grep），非运行 verify 的结果。需要确认漂移请以用户授权的流程命令复核。
6. **未验证 TavernWeave 字节一致性**：_provenance.json 列出哈希，但本次未对每个收录文件重算 SHA-256 与上游比对（只读盘点，且上游仓未纳入本轮）。
7. **探测失败记录**：输出目录 `v2` 首次 `ls` 报 "No such file or directory"，随后 `find .../11-21-unified-agent-workflow -maxdepth 3 -type d` 确认该目录实际存在（竞态或首次 ls 时序问题），报告已成功写入该目录；除此之外任务点名路径均实测命中，无其他探测不中项。

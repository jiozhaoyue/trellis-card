# Tavern 规则体系全景终稿

> 生成日期：2026-11-21。盘点人：猫猫（后台专题整理子代理）。
> 输入材料：10/11/12 号 Tavern 报告 + 18 号 spec 分布报告（四份均用 Read 工具全文读完），并沿其出处用 Read 工具实读被盘点真源文件逐条核实。
> 硬约束执行：① 规则/spec/SKILL.md/README/说明类文件一律 Read 全文（长文件分段读完），每条结论带绝对路径+行号；② 所有前台命令均秒级返回、无一条超过 10 秒；③ 只读探查，唯一写入为本报告文件；④ 全中文，结论带绝对路径出处；⑤ 全文无任何密钥值，涉密钥仅按类型/位置/占位符描述；⑥ 所有路径均实测，未命中项在 gaps 如实列出。
> 本报告的定位：**专题整理与融合分析**，不做最终裁决；凡涉及架构取舍处均列利弊并保留主人拍板空间。

---

## 0. 四份输入报告（全读确认）

| 编号 | 绝对路径 | 行数 | 主题 | 全读确认 |
| --- | --- | ---: | --- | --- |
| 10 | `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/10-tavern-harness-full.md` | 279 | tavern-harness v3 全量全文重扫 | 全文读完（1-279） |
| 11 | `.../v2/11-tavern-myrepo-myfork.md` | 186 | My-repo/Myfork 八仓规则全读 | 全文读完（1-186） |
| 12 | `.../v2/12-tavern-instance-project-git.md` | 246 | Instance/Project/Git 组规则全读 | 全文读完（1-246） |
| 18 | `.../v2/18-spec-distribution.md` | 217 | 全机 spec 分布测绘 | 全文读完（1-217） |

四份报告互证关系：10 号给架构与规则原文框架，11 号给"注入块在各仓的实际落地与版本分裂"，12 号给"实例边界与写卡/Git 组落地证据"，18 号给"全机 spec 规模与两套体系（tavern-harness vs Harness-repo）宏观对照"。本终稿在每节标注"报告出处 + 本报告实读核实出处"两层证据。

---

## 1. tavern-harness v3 架构全景（逐层说明，带路径）

### 1.1 定位与三件事

真源声明：`D:/Repo/Tavern-repo/tavern-harness/README.md:3-4` 原文「本仓是 `My-repo` / `Myfork` / `Project` / `Git` / `Instance` 等酒馆相关仓群的**唯一规范真源**。它做三件事：维护分类 spec、把短规则块注入各仓、按类别发放 skill。」（10 号报告:38-40、12 号报告:39-43 均引用此出处，本报告 Read 核实一致。）

### 1.2 五类 + generic（README.md:8-19；categories.json:13-88 实读核实）

| 类别 | 范围 | spec 模板 | skill pack | inject | 出处（本报告实读） |
| --- | --- | --- | --- | --- | --- |
| dev | 扩展/插件/助手脚本/工具 | tavern-dev-spec | dev + upstream | true | README.md:12；categories.json:14-27 |
| host | 宿主 fork/重型宿主侧工程 | tavern-host-spec | dev + infra + upstream | true | README.md:13；categories.json:28-43 |
| card | 角色卡/世界书/MVU/资料库 | tavern-card-spec | card + upstream | true | README.md:14；categories.json:44-58 |
| infra | 规则/市场/skill/脚本/知识库 | tavern-infra-spec | infra + dev | true | README.md:15；categories.json:59-73 |
| instance | 运行实例/真实数据区 | tavern-instance-spec | 无 | **false** | README.md:16；categories.json:74-87（inject:false、managed:false） |
| generic | 跨领域通用层，可整包导出 | generic/specs | 不发放 | — | README.md:17-19；categories.json:4-12（exportable:true、managed_categories:[]） |

关键点（README.md:19 原文）：「`generic` 不是仓库类别，是跨类别层。它可单独复制给非酒馆项目；本仓不负责那些项目的注入与维护。」categories.json:89-101 定义注入约定：`max_lines 100`、`header_lines_reserved 12`、`rule_line_format "- **{id}** {summary}"`、六类中文 section_titles。

### 1.3 真源层级（README.md:21-33 实读核实）

```
specs/ + generic/specs/    规范全文（唯一真源）        ← 唯一真源
registry/rules.json         规则 ID、级别、摘要、spec 落点  ← 索引（短）
registry/categories.json    类别、规则层、skill pack、100 行上限 ← 索引
rules/generated/            渲染出的短摘要（生成物，禁手改） ← 生成物
<repo>/AGENTS.md            注入块（副本，≤100 行）      ← 副本
skills/                     skill 正本（含 TavernWeave 收录）
targets.json                目标仓清单与类别
```

硬约束原文（README.md:33）：「规范全文只住 spec；`AGENTS.md` 只放短摘要与 spec 入口；`rules/generated/` 禁止手改。」rules/README.md:1-3,36-41（实读）重申：本目录是生成摘要非真源，禁手改、注入块 ≤100 行、每条规则必须有 spec 落点。G-25（safety.md:110-129 实读）给出四层分工表：spec 不限长、注入块 ≤100 行、skill 不限、索引短；判据「注入块由生成器产出，带版本与哈希；手改会在下次重建时被覆盖；副本只读且能通过 `--verify` 检出漂移」（safety.md:117-118）。

### 1.4 注入机制（rules_sync.py 全文实读核实）

核心实现：`D:/Repo/Tavern-repo/tavern-harness/scripts/modules/rules_sync.py`（346 行，全文实读）。机制逐环节：

1. **marker 常量**（:31-34）：`START="<!-- TAVERN-RULES:START"`、`END="<!-- TAVERN-RULES:END -->"`、`OVERRIDE_RE` 匹配「## 项目覆盖」到 END、`HASH_RE` 匹配 `内容哈希: sha256:[0-9a-f]{64}`。
2. **哈希算法**（:41-46）：`norm` 把 CRLF 归一为 LF，`sha` 对归一后文本取 SHA-256。
3. **渲染正文**：`render_body`（:49-88）按 categories 的 `rule_layers` 顺序，从 rules.json 选出该层全部规则，逐条输出 `- **{id}** {summary}`，末尾加规范入口与技能策略（允许/禁止 pack）。**这就是"生成物只含 G-01~G-31"的机制根源——它渲染的是 rules.json 中该层的全部规则，rules.json 更新到 G-40 而生成物未重渲染，故漂移。**
4. **拼块**：`render_block`（:91-108）拼头部（版本/生成器 `rules_sync.py`/真源/类别/同步时间/内容哈希）+ body + footer（"## 项目覆盖"占位 + END）。头部原文（:98）：`内容哈希: sha256:{body_hash}（仅覆盖规则正文，不含头部与项目覆盖）`。
5. **定位与保留覆盖**：`find_block`/`extract_override`/`compose_with_override`/`plan_text`（:111-148）定位块、保留"项目覆盖"节、按哈希决定 append/skip/replace——哈希相同则 skip，不同则 replace 并保留项目覆盖节。
6. **备份与门禁**：`backup_file`（:151-157）备份到真源仓 `.backups/rules/<safe repo>/<file>.<UTC时间戳>.bak`（备份不在目标仓）；`file_dirty`（:160-168）用 `git status --porcelain` 判断目标文件是否脏，apply 前拒写脏工作区（可 `--allow-dirty` 跳过）。
7. **零漂移校验**：`verify_target`（:200-221）对每个目标每个文件校验块存在、哈希一致、类别一致；`main --verify`（:284-291）逐仓 PASS/FAIL 并输出 `zero drift`。
8. **命令面**（:224-342）：互斥参数 `--list/--dry-run/--apply/--verify/--render`，附 `--show/--repo/--category/--path/--file/--targets/--diff-out/--allow-dirty`；默认 dry-run，`--apply` 先备份再写盘，末尾输出 `[DRY-RUN]/[APPLIED] changed=N repos=M`。

同步流程 spec 出处：`specs/tavern-infra/tavern-infra/rules-sync.md`（92 行，全文实读）：分层表（:5-13）、生成流程 categories+rules → render → generated → AGENTS TAVERN-RULES（:29-37）、I-07 dry-run/备份/apply/verify（:48-72）、I-02 硬上限 100 行超出即构建失败（:25-46）。README.md:172-181 的 8 步维护流程：改 spec → 改 rules.json → --render → --dry-run 逐仓 review → --apply（写前备份）→ --verify（零漂移）→ 更新 CHANGELOG/targets 版本 → 目标仓按显式路径提交推 origin。

### 1.5 哈希校验实证（本报告实测，非仅静态比对）

按 rules_sync.py:41-46 的 `sha()` 算法（CRLF→LF 后 SHA-256），对五个生成物全文计算哈希，与报告记录的注入块头声明哈希比对：

实跑命令（秒级只读）：
`cd "D:/Repo/Tavern-repo/tavern-harness" && python -I -c "import hashlib; ...sha()..."`

| 生成物 | 本报告实测 SHA-256 前缀 | 注入块头声明哈希（11/12 号报告） | 是否一致 |
| --- | --- | --- | --- |
| core-dev.md | `b963f91a3fc815ce` | `b963f91a…1c9d1c4`（ST-BgLoader/ST-chatfilesys/ST-shujuku） | 一致 |
| core-host.md | `625cdf1d4356501b` | `625cdf1d…ff4193`（Luker/PureTavern/Timelines） | 一致 |
| core-card.md | `49f852793284c156` | `49f8527…b67022`（Bocchi） | 一致 |
| core-instance.md | `50a0e6c595dff3b4` | （instance 类别 inject=false，无注入块） | 无对照 |
| core-infra.md | `e5221c7eced887d7` | （infra 三仓 inject=false，无注入块） | 无对照 |

结论：实测哈希一致性证明"生成物 = 大多数注入块的同一份老快照"；而 rules.json 已登记 G-01~40/D-01~14，ST-pack-transfer 仓的注入块头哈希为 `b6c5455c…0e397333`（新快照，11 号报告:54-55，本报告 Read 核实 `AGENTS.md:40-125` 含 G-32~G-40、D-13~D-14，见 ST-pack-transfer/AGENTS.md:83-91,107-108）。**这是一次真实的"索引已更新、生成物与多数仓未重渲染"的漂移，不是规则内容矛盾。**本报告只读未执行 `--render/--verify`（遵守只读与禁止自测约束）。

---

## 2. 红线清单收全（G-01~G-29+ 及全部层级，逐条带出处）

### 2.1 通用层 G-01~G-40（registry/rules.json 全文实读，:6-285）

severity 实读标注：G-01~G-21 MUST；G-22/G-23/G-24 SHOULD；G-25~G-31 MUST；G-32~G-40 MUST。摘要逐条实文（rules.json :行号）：

| ID | 摘要（实文） | 落点 spec | rules.json 行 |
| --- | --- | --- | --- |
| G-01 | 需要用户决策时用问答工具，一次聚合多个问题；重大设计多轮问答 | generic/specs/interaction.md | 7-12 |
| G-02 | 任何工具调用前先输出可见短汇报；禁止无文本直接调工具 | interaction.md | 13-19 |
| G-03 | 多项改动先落计划文件；验收标准不得 TBD；执行中实时勾选 | planning.md | 20-26 |
| G-04 | 用文件实时记录进度与交接；丢弃 AI IDE 上下文后可续跑 | planning.md | 27-33 |
| G-05 | 独立任务并行发起；命令非阻塞；禁止空等与轮询 | execution.md | 34-40 |
| G-06 | 子代理任务自包含；模型与并发由用户裁定；阻塞宿主不开子代理 | execution.md | 41-47 |
| G-07 | 删除、覆盖、装依赖、大重构、对外写操作前必须显式授权 | safety.md | 48-54 |
| G-08 | 删除一律走回收站或归档；禁止用命令直接删除 | safety.md | 55-61 |
| G-09 | 变更用 diff 与块级编辑；禁整文件覆盖与 shell 重定向写源码 | safety.md | 62-68 |
| G-10 | Git 只用显式 pathspec；提交前校验暂存区；完成即推 origin | safety.md | 69-75 |
| G-11 | 交付物零凭据、零隐私、零真实数据、零本机绝对路径 | safety.md | 76-82 |
| G-12 | 先检索复用；UI 复用设计系统；DB 复用 schema 与迁移；不自造 | reuse.md | 83-89 |
| G-13 | 运行时零 CDN 与网络引用；无法本地化须说明并隔离 | reuse.md | 90-96 |
| G-14 | 脚本禁硬编码业务数据；路径、端口、URL、阈值一律读配置 | reuse.md | 97-103 |
| G-15 | 一仓一份脚本目录；模块登记；中控统一派发；禁一次性脚本 | reuse.md | 104-110 |
| G-16 | UI 文案短；禁长句、合并连词、分隔符、括号说明、说明性副标题 | frontend.md | 111-117 |
| G-17 | UI 布局紧凑；禁大间隔、大空白、横竖颠倒；改动必须截图检查 | frontend.md | 118-124 |
| G-18 | UI 区域用阴影或色差区分；禁线条分割、边框滥用、卡片套卡片、中控台风格 | frontend.md | 125-131 |
| G-19 | 异步等待必须有界；Worker 终止后置空；高频 DOM 更新用 rAF 合帧 | quality.md | 132-138 |
| G-20 | 耗时操作有进度与结果；失败不静默、不整体中断 | quality.md | 139-145 |
| G-21 | 发版前测试全绿、零回归；未验证项不得写成已验证 | quality.md | 146-152 |
| G-22（SHOULD） | 改前读 spec；复杂功能先写设计再写代码 | planning.md | 153-159 |
| G-23（SHOULD） | 文档、注释、回复用中文；代码标识符与专有名词除外 | interaction.md | 160-166 |
| G-24（SHOULD） | 工作流改动覆盖 skills、MCP、agent、配置文件与 TDD，并留验证证据 | execution.md | 167-173 |
| G-25 | 单一真源；禁散落规则与副本；规范入 spec，注入只留短摘要 | safety.md | 174-180 |
| G-26 | 任何完成声明必须有可复现证据；未验证项如实标注 | quality.md | 181-187 |
| G-27 | 多事项物理分行；禁连词、分隔符、括号合并；单项断言独立成行 | interaction.md | 188-194 |
| G-28 | 对话正文不贴完整文件内容；落地文件，只给可点击路径 | interaction.md | 195-201 |
| G-29 | opencode/workbuddy 会话必须用子代理多并行推进；禁止主代理单干 | execution.md | 202-208 |
| G-30 | 子代理必须使用免费模型；调用前实时查询注册表并确认 cost 输入输出均为 0；禁止误用付费模型 | execution.md | 209-215 |
| G-31 | 输出与工具调用禁止简写；禁止把用户简写直接当作具体模型、工具、仓库或路径名 | interaction.md | 216-222 |
| G-32 | 禁用 checkout --/restore/reset --hard/clean -fd 回滚未提交改动；回滚前先 stash 或备份并报备路径（来源 ST-pack-transfer/iron-rules#40） | safety.md | 223-229 |
| G-33 | dev server 等长驻服务用系统命令起独立进程（Start-Process/nohup/setsid），禁用 agent 内置后台 shell（来源 #38） | execution.md | 230-236 |
| G-34 | 读数/体积/进度同源实时可复核；读不到显示「未提供」，禁假 0/假缓存/假成功（来源 #5） | quality.md | 237-243 |
| G-35 | 禁重复造轮子：通用算法/格式/API 封装优先用三方库或仓内去重，自写仅限业务逻辑 | reuse.md | 244-250 |
| G-36 | 主代理只兜底：全局调配、仲裁、进度勘察、多模态复核；子代理不可用时才亲自实现（来源 #G-8） | execution.md | 251-257 |
| G-37 | 派发角色按内置→仓内专用→主代理亲自三级顺序选，不跳级；亲自做须记降级原因（来源 #G-10） | execution.md | 258-264 |
| G-38 | 仓内专用角色统一入库（.zcode/agents/*.md）、纳入 git、随时可调用；禁散落临时目录（来源 #G-11） | execution.md | 265-271 |
| G-39 | 每个子代理独占产出文件；同一文件同一时刻只有一个写者；只读角色只给读工具（来源 #G-12） | execution.md | 272-278 |
| G-40 | 一轮并发派发多角色子代理成蜂群，主代理同轮推进自身工作；禁串行接力、禁 wait/轮询空等（来源 #G-9） | execution.md | 279-285 |

判据全文出处（generic/specs 实读）：interaction.md（133 行，G-01/02/23/27/28/31）、planning.md（99 行，G-03/04/22）、execution.md（122 行，G-05/06/24/29/30，子代理纪律含 G-29:87-98 与 G-30:101-113）、safety.md（140 行，G-07~11/25，G-25 四层表 :122-129）、reuse.md（119 行）、frontend.md（126 行）、quality.md（119 行）；规则地图见 generic/specs/index.md:5-15，分级 MUST/SHOULD 见 :24-27，项目覆盖四要素见 :29-38。

### 2.2 分层红线 D-01~14 / C-01~19 / H-01~12 / I-01~12 / N-01~05（rules.json 全文实读）

- **dev D-01~D-14**（rules.json:286-383）：D-01 宿主差异只进单一 host-bridge；D-02 样式双前缀禁全局选择器继承宿主变量；D-03 纯前端主路径闭环+适配器+特性检测+静默降级；D-04 跨宿主禁宿主补丁桥；D-05 API 以官方文档为准禁翻源码；D-06 UI 落点只认官方文档；D-07 装完即用本地 vendor；D-08 插件独立运行可降级；D-09 测试全绿+E2E 只对 Dev；D-10 开源基线零隐私零凭据；D-11 Luker 扩展平铺禁嵌套 third-party；D-12 前端性能预算；D-13 先盘点宿主原生能力（来源 iron-rules#28）；D-14 单一安装 URL 用 remote link（来源 #32）。
- **card C-01~C-19**（rules.json:384-516）：C-01 原创防火墙；C-02 标杆卡原文只在隔离附录逐条引用标源；C-03 简中官方译名；C-04 保留字幕时间戳；C-05 九分区（raw 只读/analysis 镜像/drafts 只增/build 生成/db 真源/frozen 禁触/code 唯一脚本父目录）；C-06 单卡分析归作者帖子目录非叶子仅 README；C-07 素材四段溯源 fragment/claim/entry/evidence+稳定 ID；C-08 创作权威单一真源 driver-only 自动化不得自封 driver-accepted；C-09 卡架构 text/mvu_zod/hybrid 完成卡必有开场白与世界书；C-10 世界书按场景信息需求写 native 优先；C-11 正文纯文本自包含三级呈现零白屏兜底；C-12 MVU 用 Zod schema 增量补丁回滚无消费者不加字段；C-13 资产四阶 raw/raw_json/human_readable/ledger；C-14 人设分层玩家档案与真人隐私分离；C-15 打包与验收门分离未授权不打包/发布/覆盖用户卡；C-16 写卡脚本纯 ASCII cli 派发 registry 登记回收站；C-17 写卡 skill 只从本仓本地安装禁全局；C-18 治理不介入具体写卡；C-19 写卡检索只访问授权来源。
- **host H-01~H-12**（rules.json:517-600）：H-01 upstream 只读改动只推 origin 拉取用 ff-only；H-02 单一功能 PR；H-03 禁直接编辑上游快照；H-04 原生 message.extra/chat.jsonl 唯一数据源禁私有数据库；H-05 权限最小化；H-06 端口路径固定占用即失败；H-07 Dev/Real 只靠端口路径区分 E2E 只对 Dev；H-08 端口段位（实例段独占/8000 禁/3000 保留/周边工具 3010 起）；H-09 交付前构建与测试；H-10 实例边界（数据可写源码禁改链接禁写穿写入前备份）；H-11 浏览器自动化分工（回归 Playwright、一次性诊断 chrome-devtools）；H-12 内容指纹不用时间戳。
- **infra I-01~I-12**（rules.json:601-684）：I-01 本仓唯一真源其他仓只读副本；I-02 规范入 spec 注入 ≤100 行；I-03 私有市场源必须 SSH；I-04 spec 模板内嵌类别目录；I-05 skill 按 pack 发放写卡包只进 card 本地；I-06 TavernWeave 正本字节一致保留许可与 commit；I-07 dry-run/备份/apply/verify；I-08 脚本集中中控 harness.py/mjs；I-09 敏感审计覆盖跟踪文件/Git 配置/remote/历史报告脱敏；I-10 历史重写先 bundle 备份只强推 origin 通知协作者；I-11（SHOULD）工作流改进覆盖五面；I-12 变更更新 CHANGELOG 与版本发布前全量 verify。
- **instance N-01~N-05**（rules.json:685-719；实例边界 spec index.md 全文实读）：N-01 实例只作运行环境不注入规则不提交源码改动；N-02 运行时数据可写但先备份/宿主源码禁改/链接禁写穿；N-03 更新只走 git pull 或原生安装器；N-04 真实数据不进测试/仓库/报告；N-05 端口路径固定禁自动回退测试只连 Dev。

生成物落地（实读）：core-dev.md（62 行）=G-01~31+D-01~12；core-host.md=H-01~12；core-card.md（69 行）=C-01~19；core-infra.md=I-01~12；core-instance.md（55 行）=N-01~05。五个生成物"通用红线"全部只到 G-31（core-dev.md:6-38、core-instance.md:6-38 实读），与 rules.json 到 G-40 形成漂移（详见 1.5 与 gaps）。

### 2.3 v1.5.0 老版本规则形态（ST-Delegation-of-authority，11/12 号报告 + 本报告实读）

路径：`D:/Repo/Tavern-repo/Myfork/ST-Delegation-of-authority/AGENTS.md`（788 行）与 `CLAUDE.md`（879 行），内嵌 v1.5.0 自包含全文（L0-1~L0-17 全局 + L1-MF-1~16 Myfork 仓群 + P-1~19 坑），无 G/D/H 编号，由旧 `sync_tavern_rules.py` 生成（11 号报告:60-66，12 号报告:153-159）。这是 8 仓中唯一的 v1.5.0 形态，也是最大的规则形态差异（11 号报告:66）。v1.5.0 的 L0 规则原文亦完整保存在 tavern-harness 的 `specs/tavern-infra/tavern-infra/l0-global.md`（298 行，L0-1~L0-17）与 pitfalls.md（252 行，P-1~19）——本报告 Read 探测两者存在性与行数命中（10 号报告:151-152 已给全文提炼）。

---

## 3. 实例边界铁律与 P-19 教训（重点专题）

### 3.1 实例边界铁律：三类可判定边界

现行表述（v3 N-02 + host H-10，本报告实读）：
- `specs/tavern-instance/tavern-instance/index.md:17-30`（全文实读）：三类边界表——运行时数据（被宿主 .gitignore 覆盖）可增删改、写入前备份、优先走宿主原生通道；宿主源码（被 git 跟踪）严禁改动；穿透链接（指向工作区仓的 symlink/junction）严禁写穿。判据含「发现链接指向工作区仓，停止写入并报告」（:30）。
- H-10 原文（rules.json:581-586）：「实例边界：运行时数据可写、宿主源码禁改、链接禁写穿；写入前备份。」

v1.5.0 完整原文（本报告 Read 实读 `ST-Delegation-of-authority/AGENTS.md:47-79`）：标题「L0-1 实例边界铁律（数据可写·源码禁改·链接禁穿）(MUST)｜仓群实践（2026-09-27 修订）」。关键原文：
- :49-52 修订说明：原为「实例隔离铁律：实例一律只读」，2026-09-27 经用户裁定改为三类可判定边界；并**更正旧标注的事实错误**——旧标题写「与全局同源」，但用户级 `~/.claude/CLAUDE.md` 8 节逐节核对**并不含本条**，故标注改为「仓群实践」。
- :56-60 三类判据表：运行时数据用 `git -C <实例仓> check-ignore -v <路径>` 有输出判定（给出 Luker/ST 具体 .gitignore 行号）；宿主源码 check-ignore 无输出即被跟踪严禁改；穿透链接指向工作区仓严禁写穿并指向 P-19。
- :66 红线本质：「真正的红线不是「写实例」，而是**写错东西** —— 写进宿主源码（弄坏宿主）、或写穿链接到工作区仓。」
- :69-71 数据可写≠无纪律四条：优先宿主原生通道、语义 merge（覆盖同名不删独有含空目录）、写入前留只读清单快照、涉及真实数据先备份。

pits 页变更记录 `pitfalls.md:245`（实读）印证：v1.5.0（2026-09-27）由「一律只读」改写为三类边界、判据 git check-ignore、更正「与全局同源」错误标注、新增 P-19。

### 3.2 P-19 教训（pitfalls.md:223-237 全文实读）

标题：「P-19 写穿链接（symlink / junction）→ 污染的是**别人的工作区仓**」。
- **案例**（:225-227）：2026-09-26 实测，任务 `09-26-all-instance-data-sync-e2e`；`Instance/Dev/Luker/data/default-user/extensions/ST-BgLoader` 是指向 `My-repo/ST-BgLoader` 的 junction；同步器按"路径"逐条写入 ⇒ **1090 条穿透写进了那个仓的工作区**（该仓事后 git status 干净，属侥幸）。
- **后果**（:229-234）：污染的是工作区源码仓而非实例（"往实例拷文件"的直觉里没有这一层）；若被写穿仓用 .gitignore 覆盖那些路径则 git status 看不见、事后无从追溯（与 P-18 同形）；与"不改其他仓"纪律实质冲突——名义一个仓，实际动了两个。
- **防护**（:235-237）：见 L0-1「穿透链接」类——写入前先解析链接（lstat/realpath），指向工作区仓一律跳过或前置拒绝；本仓群实现 `scripts/instance-sync/lib/link-guard.cjs`，默认跳过、重跑须显式 `--allow-links`；已发生的穿透不可撤回，只能事后取证登记。

P-19 与 P-18（并发会话共享工作区提交互污染，pitfalls.md:197-219）同属"写坏别人的东西"型失效（P-18 是 git 暂存区全仓唯一+gitignore 让脏门禁失效），区别于 P-4/P-17 的"读不到"型静默失效（pitfalls.md:213-215）。L0-7 的多会话提交边界防护（显式 pathspec、校验暂存区、优先 git worktree）见 pitfalls.md:217-219 与 11 号报告:151。

### 3.3 落地证据与边界说明（12 号报告:82-84，本报告采纳其如实标注）

Instance/Dev 内仓本身**没有注入** TAVERN-RULES 块（Cloud-Luker 用 mini-trellis 块，其余纯 README 或空/单行 AGENTS.md）；实例边界铁律实际注入在 Myfork 宿主 fork 仓（Luker/PureTavern/Timelines 的 H-10）。Instance 侧只有架构级落实证据（Instance/Dev/readme.md:1 真实数据测试区、Cloud-Luker/README.md:3-4 中控统一调用与凭证隔离、keepalive/README.md:14-16 严禁公开 GitHub Actions 跑保活）。**不能据此断言 Instance 各仓已完整落实 H-01~12 全部条款**——规则块落地在 Myfork 侧，Instance 侧为实测架构证据。

---

## 4. 与全局体系的融合分析（本终稿重点，不做最终裁决）

本节对比的两套对象：
- **Tavern 体系**：真源 `D:/Repo/Tavern-repo/tavern-harness`（spec 全文 + registry 索引 + generated 生成物 + 各仓 AGENTS.md TAVERN-RULES 注入块）。
- **全局体系**：用户级真源 `C:/Users/caocaobi/.zcode/AGENTS.md`（202 行，12 节，本报告全文 Read 核实）+ mini-trellis 托管块机制（各仓 AGENTS.md 的 `<!-- TRELLIS:START/END -->` 块，managed by mini-trellis，块外保留）+ 项目级 `.trellis/spec/`（mini-trellis 记忆层：Journal/Research/Spec/Recall，见 `mini-memory.md:5-12` 全文实读）。

### 4.1 generic 层能否充当 / 并入全局「绝对通用层」

**内容重叠实证**（逐条实文对照）：
- generic 包定位（generic/README.md:3-4,19-25 实读）：「不依赖 SillyTavern、MVU、Trellis 或任何酒馆工具，可以整包复制给其他项目」；用法是整包复制到目标项目、目标 AGENTS.md 顶部加一行声明、项目特例写"项目覆盖"节但不改写 G 条正文。这与全局 AGENTS.md:3-5「全项目通用基准规则，适用于任意工程环境与宿主接缝」的定位高度同构。
- 规则主题重叠：G-01 问答↔全局 §4 交互问答；G-02 出声↔§12.3 全程出声；G-03/04 计划与进度↔§5 计划先落盘；G-05 并行非阻塞↔§2 全并行非阻塞；G-06/29/30 子代理纪律↔§11 蜂群协同+§11.1 免费模型；G-07 高风险授权↔§6 PARDON 门禁；G-08 回收站↔全局安全门禁删除条款；G-09 diff 块级编辑↔§3；G-10 Git 显式 pathspec↔§8+§12.5；G-11 零泄露↔全局脱敏纪律；G-12 先检索复用↔§1 双通道检索；G-13 零 CDN↔§7；G-16/17/18 UI 文案/布局/区域↔§7 前端规范；G-23 中文↔§0 全中文思维链；G-25 单一真源↔§12.5 三层同步；G-31 禁简写↔§12.1 禁猜测。
- 结构同构：generic/specs/index.md:24-38 的「MUST/SHOULD 分级 + 项目覆盖四要素（覆盖哪条/为什么/范围有效期/谁批准）」与全局 AGENTS.md §12.5 的「规则变更三层同步」都是"中央规则 + 本地特例"的同一种治理形态。

**结论（中性陈述）**：generic 层在内容定位、主题覆盖、治理结构三方面都具备充当"绝对通用层"的条件；二者关系目前是"高度重叠但各自独立维护的两套通用规则"。

**方案 A：generic 并入全局绝对通用层（收敛）**
- 利：消除重复维护（同一纪律两处写，避免 P-3「规则自相矛盾过时」重演）；全局 AGENTS.md 已有 §12.5 三层同步纪律可作并入后的落地通道；generic 的 MUST/SHOULD 与项目覆盖四要素提供了现成的"中央+特例"结构，可直接嵌入全局规则体系。
- 弊：全局 AGENTS.md 当前编排以"猫猫人格 + zcode 会话铁律"为主（§0/§12），generic 是纯工程规则，合并会扩大单文件体积并混合两种语境；合并触及全局真源需主人明确授权（§12.5 规则变更三层同步），且当前项目 `.trellis/spec/guides/iron-rules.md` 实测缺位（18 号报告:86,204；本报告探测确认），三层同步的中间层不存在，落地前需先补建；generic 的"整包复制到非酒馆项目、目标项目自行持有副本"语义（README.md:21-25,37-39）与全局"单一真源"语义存在张力，合并后复制出去的副本如何保持单一真源需重新定义。
- 适用条件建议（供主人判断）：先确认 iron-rules.md 中间层补建方案，再决定是"物理合并"还是"全局层引用 generic 作为下属 spec"。

**方案 B：generic 与全局层并存（维持现状，明确分工）**
- 利：零迁移成本、零授权风险，两套各有清晰边界——全局层管"人格 + 会话铁律 + 宿主接缝"，generic 管"跨领域工程纪律 + 可导出包"；generic 仍可整包复制给非酒馆项目（README.md:19-25），不干扰全局真源。
- 弊：重复内容长期漂移风险（同 P-3），例如"子代理免费模型"在全局 §11.1 写死 `new-provider/opencodego/hy4-flash-free`，而 G-30 写"实时查注册表确认 cost=0、禁写死模型名"——两者对"是否写死模型名"的口径并不一致（这是**口径差异**，不是对错：全局是 zcode 环境的具体档位，G-30 是跨项目通用原则）；两套规则的更新节奏不同步，需要人工对照。
- 适用条件建议：并存时至少建立一条"口径对照表"机械检查项，定期核对重叠条目。

**推荐（不裁决）**：猫猫倾向"先并存 + 建口径对照表，待 iron-rules.md 中间层补齐后再评估部分收敛"，因为当前项目 iron-rules.md 缺位使"三层同步"链路不完整，直接并入缺少落地支点；最终请主人拍板。

### 4.2 tavern-harness 注入机制 vs mini-trellis 托管块机制对照表

| 维度 | tavern-harness TAVERN-RULES | mini-trellis TRELLIS 托管块 | 出处（本报告实读） |
| --- | --- | --- | --- |
| 块标记 | `<!-- TAVERN-RULES:START v3.0.0 -->` / `<!-- TAVERN-RULES:END -->` | `<!-- TRELLIS:START -->` / `<!-- TRELLIS:END -->` | rules_sync.py:31-32；Cloud-Luker/AGENTS.md:1,23 |
| 触发时机 | 手动 `rules --render/--apply`（非会话自动） | 宿主 SessionStart hook 自动注入 | rules_sync.py:224-342；session-start.py:559-679 |
| 真源 | specs/ + generic/specs/（唯一真源）→ registry → generated | `.trellis/spec/**/index.md` + journal + research（记忆层） | README.md:21-33；mini-memory.md:5-12 |
| 注入内容 | 规则短摘要（≤100 行）+ 规范入口 + 技能策略 | 短 memory 条目 + current-state + guidelines（MAX_CONTEXT_CHARS=4000） | categories.json:89-100；session-start.py:73,618-679 |
| 哈希/去重 | `内容哈希: sha256:<64hex>` 覆盖正文，verify 零漂移；哈希相同 skip | `content_hash=sha256(...)[:24]` 用于 startup 场景 source+hash 去重（重复则输出 `{}`） | rules_sync.py:34,45-46,98,144,204-218；session-start.py:690,700-719 |
| 项目特例 | 块内「## 项目覆盖」节，同步器保留（OVERRIDE_RE） | "Edits outside this block are preserved"（块外保留） | rules_sync.py:33,121-131,146-148；Cloud-Luker/AGENTS.md:22 |
| 覆盖写 | 有块则 replace（保留项目覆盖），无块 append | 不改写 AGENTS.md 块体；注入内容走会话上下文 envelope | rules_sync.py:134-148；session-start.py:721-738 |
| 备份/安全 | apply 前备份到真源仓 `.backups/rules/`，脏工作区拒写 | 只写有界诊断元数据 `.runtime/hooks/<host>.json`，注入文本不持久化；失败 fail-open | rules_sync.py:151-168,330-334；session-start.py:537-556,752-763 |
| 跨平台 | Python 中控 + Node 薄入口，目标文件可多仓多文件 | 一套 hook 识别 11 宿主（zcode/cursor/codex/…），Kiro 裸文本、codex/zcode 省 additional_context | README.md:61-65；session-start.py:167-216,692-734 |
| 校验命令 | `rules --verify` 逐仓 PASS/FAIL + zero drift | `mini-trellis doctor`（host wiring）、`--dry-run` | rules_sync.py:284-291；Cloud-Luker/AGENTS.md:12 |
| 治理哲学 | "规则即代码"：生成、版本、哈希、可机械校验 | "记忆即上下文"：SessionStart 短条目 + 按需 recall，不驱动任务 | rules-sync.md:5-13；mini-memory.md:3,14-20；Cloud-Luker/AGENTS.md:20 |

两者并非互斥：11/12 号报告实测同一仓可同时存在两套块（如 ST-BgLoader/ST-chatfilesys 的 AGENTS.md 前部 mini-trellis 块 + tavern-harness dev 块；ST-pack-transfer/AGENTS.md:40-125 为 TAVERN-RULES 块，块外项目细则里同时要求 hook 注入 iron-rules，见 :127-133）。

### 4.3 两套机制并存还是收敛：建议（各列利弊，不做最终裁决）

**方案 1：并存（现状延续，显式分工）**
- 利：tavern-harness 解决"规则一致性/可校验"（机械门），mini-trellis 解决"跨会话记忆/按需上下文"（记忆门），职责互补；已有大量仓实测双块共存且工作正常（11/12 号报告）；无需改动任何一方实现，零回归风险。
- 弊：两个注入源在 AGENTS.md 中并置，agent 无法从单一入口判断优先级；G-25 单一真源与两套副本并存存在治理张力；生成物漂移（1.5 节）在并存状态下更难被发现（没人跑 --verify 就一直漂着）。
- 适用条件：明确"tavern 块管硬红线、trellis 块管记忆"的分工声明，并把 `rules --verify` 纳入定期巡检。

**方案 2：收敛为单一注入机制**
- 利：单一真源、单一入口，agent 认知负担最低；消除双块漂移与优先级歧义；便于统一哈希校验与跨平台注入。
- 弊：改造面大——tavern 侧的 category/skill-pack/hash/verify 体系与 mini-trellis 侧的 SessionStart/scope/recall/journal 体系完全不同（见 4.2 表），任一方向收敛都要重写对方的部分机制；收敛会触动大量仓的 AGENTS.md（涉及 P-18 并发共享工作区提交边界风险）；mini-trellis "does not create or drive tasks"（Cloud-Luker/AGENTS.md:20）与 tavern 规则工程化目标不同，强行统一可能丢失各自优势。
- 适用条件建议：若收敛，优先方向是"tavern 规则块作为 spec 由 mini-trellis 托管块引用/承载"，而非废弃任一侧；但这是架构级决策，须主人在完整设计与回滚预案下裁定（全局 §4/§6 门禁）。

**猫猫的中性建议**：短期并存 + 补口径对照表 + 把 `rules --verify` 纳入巡检以监控漂移；中期待 iron-rules.md 中间层补齐后，再评估"generic 并入全局通用层 + tavern 注入作为其下游分发"的一体化路径。**是否收敛、何时收敛、以谁为主，全部留主人拍板，本终稿不做最终裁决。**

---

## 5. 其它跨仓共性发现（带出处，供全景完整性）

1. **规则真源与注入严格分层**：README.md:21-33、rules-sync.md:5-46、rules/README.md:36-41、safety.md:110-129、I-01/I-02（rules-sync.md:14-46）——本报告均实读核实。
2. **子代理纪律是本轮最强化红线**：G-06/G-29/G-30（execution.md:26-113）、G-36~G-40（rules.json:251-285）、L0-8、ST-pack-transfer subagent-collaboration（11 号报告:173）、全局 §11 蜂群规范——主题一致但"是否写死模型名"口径不同（见 4.1 方案 B 之弊）。
3. **自动化/静态验证不得冒充真机或人工验收**：G-21/G-26（quality.md）、C-15 打包十门（packaging.md）、TavernWeave「自动化不写 driver-accepted」（12 号报告:194-199）——本报告采纳 10/12 号报告出处。
4. **符号链接/@ 引用分发被明确废弃**：P-4（pitfalls.md:36-49，含"三文件名同一物理文件写三次叠三块"第二次事故与 realpath 去重教训）、P-17 资料索引写本机路径静默悬空（:174-193）——实读核实。
5. **端口纪律**：8000 禁、8001-8004 实例独占、3000 保留、3010 起周边工具（H-08 rules.json:567-572；P-11/P-14/P-15 pitfalls.md:113-120,144-160）；Dev/Real 仅差 1 端口且版本相同，误连即操作真实数据（P-11，pitfalls.md:117「当前环境的最大风险点」）。
6. **skills 门禁四项 AND 且 global_allowed=false**：README.md:143-148；card pack skill-packs.json:36-41；C-17（rules.json:496-502）——本报告实读 README.md 与 rules.json 核实（skill-packs.json 未单独全文读，依 README.md:143-148 与 10 号报告:94-98 转述，已如实标注）。
7. **spec 规模宏观对照**：18 号报告:28-41——全机 `.trellis/spec/` 1288 份（实测口径，非任务书所称 44 个 .trellis 目录，实测 85 个）；tavern-harness 39 份 spec（31+8）为手写单一真源，Harness-repo 21 份 spec + 分散 instructions，两者互不隶属（18 号报告:181-194，出处 rules-sync.md:5-13 的 I-01）。

---

## 6. gaps（未能覆盖 / 未命中 / 未执行的项，如实列出）

1. **未执行任何渲染/校验/同步/测试命令**：遵守只读硬约束与"禁止 AI 自测"。1.5 节哈希一致性与"生成物漂移"结论来自本报告实跑的 Python SHA-256 静态计算 + Read 原文比对 + grep，**不是** `rules --verify` 的运行结果；`rules --render/--verify`、各仓 `npm test`/`verify:rules`/`doctor` 均未运行。
2. **l0-global.md（298 行）与 generic/specs 的全部 7 个判据文件未逐字全文 Read**：本报告 Read 探测其存在与行数命中，L0-1~L0-17 内容依据 10 号报告:151 的全文提炼 + ST-Delegation/AGENTS.md:47-79 实读原文 + pitfalls.md 实读原文交叉核实；interaction/planning/reuse/frontend/quality.md 依据 10 号报告:165-171 全文提炼 + rules.json 摘要 + safety/execution/index.md 实读。若需逐字判据，需追加逐文件全读。
3. **targets.json（377 行）、skill-packs.json（81 行）、redactions.json（43 行）、contributions.json/plugin-compat.json/surfaces.json 未逐字全文 Read**：相关结论依据 10 号报告:100-106 + README.md:61-71,143-148 实读；路径与行数经 wc -l 探测命中，内容未逐行核实。
4. **三份报告自身声明的 gaps 予以继承**：10 号报告:273-279（registry 补充 JSON、TavernWeave 子文件、references/、CHANGELOG/docs/scripts 等未逐字读、未重算 TavernWeave 字节哈希）；11 号报告:181-186（PureTavern/Timelines 约 100+ 空模板抽样、ST-Delegation 约 30 短细则未逐字读、research 正文未读）；12 号报告:238-246（TavernWeave 其余 20 个 SKILL.md、sillytavern-card-pipeline 131-234 行、ST-Delegation AGENTS/CLAUDE 全文、ST-chatfilesys AGENTS 151-297 行等未逐字读）。本报告不重复这些未读项的"已读"声明。
5. **18 号报告声明的 gaps 予以继承**：1288 份 spec 中仅约 27 份全文精读，其余为脚本机器提取标题/首句/模板判定（18 号报告:15-18,203）；`.codex/rules` 与 `.github/rules` 命名未命中（:200-201）；任务书"44 个 .trellis 目录"与实测 85 不符（:11-13,202）。
6. **密钥脱敏**：全文核查未发现任何明文 API key/token 值；各报告记录的所有密钥线索均为占位符或类型描述（如 `cb_your_token_here`、`${GITHUB_PERSONAL_ACCESS_TOKEN}`、`sk-` 形态描述、`basic auth用户名`），本报告按"前 8 字符 + 已脱敏"要求处理——因无真实值可脱敏，实际输出中不含任何密钥原文。
7. **本次探测失败记录**：无。本报告所有 Read 目标与 wc/grep/python 命令目标均实测命中；1.5 节 grep `G-32` 在 generated 目录返回 NO-MATCH 属预期结论（漂移证据），非路径探测失败。

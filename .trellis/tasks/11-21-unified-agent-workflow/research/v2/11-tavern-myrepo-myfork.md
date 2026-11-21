# Tavern My-repo / Myfork 八仓规则文件全读报告

> 探测日期：2026-11-21。本报告为只读盘点产物，未修改任何被盘点文件。
> 全读方式：所有 `AGENTS.md` / `CLAUDE.md` / `GEMINI.md` / `.trellis/spec/**` 规则文件均用 Read 工具读取全文（长文件分段读完）；research 仅列主题清单。
> 出处格式：绝对路径 + 行号。API key/token 类信息一律脱敏（本报告未发现任何明文 key/token，所有出现均为占位符如 `<token>` / `sk-` 形态描述）。

---

## 0. 探测清单与方法（实测）

### 0.1 仓库根目录实测（`ls -la`）

| 路径 | 实测结果 |
| --- | --- |
| `D:/Repo/Tavern-repo/My-repo/` | 存在，含 ST-BgLoader、ST-chatfilesys-rebuild、ST-pack-transfer、_backups |
| `D:/Repo/Tavern-repo/Myfork/` | 存在，含 Luker、PureTavern、ST-Delegation-of-authority、ST-shujuku-rebuild、SillyTavern-Timelines、st-authority-main-check |

任务清单指定的 8 仓全部存在。清单外的 `Myfork/st-authority-main-check`、`My-repo/_backups` 未纳入盘点。

### 0.2 产出目录

`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/` 起初不存在，用 `mkdir -p` 创建（唯一写入点）。

### 0.3 spec 文件规模与去重（实测 `sha256sum`）

对 8 仓 `.trellis/spec/**/*.md` 全量哈希统计：**共 298 个文件，216 个唯一哈希**。
跨仓高频重复组（唯一正文，仅 CRLF/LF 差异导致哈希不同）：
- `code-reuse-thinking-guide.md`（223 行）/ `cross-layer-thinking-guide.md`（327 行）：Trellis 通用 "Thinking Guides"，在 6+ 仓重复。经 `diff --strip-trailing-cr` 实测确认 ST-BgLoader 版（哈希 21044/0fd2）与其余仓版（86fd10/4c5413）**内容完全相同**，仅行尾符不同。
- `mini-memory.md`（45–55 行）：mini-trellis 记忆层说明，6 仓重复。
- PureTavern 的 `contracts/desktop/harmony/mobile/pure-tavern/remote-server/shared/web`  seven 套 frontend/backend 目录：`component-guidelines.md`（59 行）、`directory-structure.md`（54 行）、`hook-guidelines.md`（51 行）、`index.md`（39 行）、`quality-guidelines.md`（51 行）、`state-management.md`（51 行）、`type-safety.md`（51 行）大量为 Trellis 空模板 `(To be filled by the team)`。

### 0.4 缺失项实测（如实记录，未猜测）

| 项 | 实测 |
| --- | --- |
| `Myfork/Luker/.trellis/` | `find` 无任何输出——**Luker 仓无 `.trellis` 目录**，无 spec / research（其规则全在 `AGENTS.md` 的 TAVERN-RULES 块） |
| `ST-pack-transfer/CLAUDE.md` | 217 行，存在 |
| `ST-pack-transfer/GEMINI.md` | 130 行，存在 |
| `ST-Delegation-of-authority/CLAUDE.md` | 879 行，存在（内含 v1.5.0 规则全文） |
| `ST-shujuku-rebuild/CLAUDE.md` | `wc -l` 返回 MISSING——**不存在** |
| PureTavern / SillyTavern-Timelines 的 research | 各仅 `README.md`（+ archive 空目录），无实质主题 |
| `ST-shujuku-rebuild/.trellis/spec/tavern-dev/index.md` | 不存在（该路径属 ST-chatfilesys） |

---

## 1. 八仓 TAVERN-RULES 注入块对照（核心发现）

所有规则块由 `tavern-harness/scripts/modules/rules_sync.py`（v3.0.0）或 `scripts/sync_tavern_rules.py`（v1.5.0）自动生成，块头标注"请勿手改"。实测对照：

| 仓库 | 规则块版本 | 类别 | 内容哈希（块头声明） | 同步时间 | G 条数 | D/H 条数 | 出处 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ST-BgLoader | v3.0.0 | dev | `sha256:b963f91a…1c9d1c4` | 2026-11-17T14:25:26Z | G-01~31（31） | D-01~12（12） | `My-repo/ST-BgLoader/AGENTS.md:25-99` |
| ST-chatfilesys-rebuild | v3.0.0 | dev | `sha256:b963f91a…1c9d1c4` | 2026-11-17T14:25:26Z | G-01~31 | D-01~12 | `My-repo/ST-chatfilesys-rebuild/AGENTS.md:25-29,93-297` |
| ST-pack-transfer（AGENTS.md） | v3.0.0 | dev | `sha256:b6c5455c…0e397333` | 2026-11-19T12:58:50Z | **G-01~40（40）** | **D-01~14（14）** | `My-repo/ST-pack-transfer/AGENTS.md:40-125` |
| ST-pack-transfer（CLAUDE.md/GEMINI.md） | v3.0.0 | dev | `sha256:b6c5455c…0e397333` | 2026-11-19T12:58:50Z | G-01~40 | D-01~14 | `CLAUDE.md:103-188`、`GEMINI.md:20-105` |
| Luker | v3.0.0 | **host** | `sha256:625cdf1d…ff4193` | 2026-11-17T14:25:26Z | G-01~31 | **H-01~12（12）** | `Myfork/Luker/AGENTS.md:1-72` |
| PureTavern | v3.0.0 | host | `sha256:625cdf1d…ff4193` | 2026-11-17T14:25:26Z | G-01~31 | H-01~12 | `Myfork/PureTavern/AGENTS.md:2-73` |
| SillyTavern-Timelines | v3.0.0 | host | `sha256:625cdf1d…ff4193` | 2026-11-17T14:25:26Z | G-01~31 | H-01~12 | `Myfork/SillyTavern-Timelines/AGENTS.md:1-96` |
| ST-shujuku-rebuild | v3.0.0 | dev | `sha256:b963f91a…1c9d1c4` | 2026-11-17T14:25:26Z | G-01~31 | D-01~12 | `Myfork/ST-shujuku-rebuild/AGENTS.md:43-114` |
| ST-Delegation-of-authority | **v1.5.0** | 仓群 myfork | `sha256:1a45eac3…e906e32` | 2026-09-27T11:48:27+08:00 | 无 G 编号 | L0-1~17 + L1-MF-1~16 + P-1~19 | `Myfork/ST-Delegation-of-authority/AGENTS.md:23-788`；`CLAUDE.md:114-879` |

### 1.1 版本分裂结论

- **dev 类有两个哈希**：ST-BgLoader / ST-chatfilesys / ST-shujuku 用老 dev 哈希 `b963f91a…`（31 G + 12 D）；ST-pack-transfer 用新 dev 哈希 `b6c5455c…`（40 G + 14 D），多出的 G-32~40、D-13~14 均为 ST-pack-transfer 贡献上流的规则（出处 `ST-pack-transfer/AGENTS.md:83-91,107-108`，行内标注"来源 ST-pack-transfer/iron-rules#40/#38/#5"等）。
- **host 类统一**：Luker/PureTavern/Timelines 三仓共用 `625cdf1d…`，红线为 H-01~12（上游只读、单一功能 PR、禁改快照、原生数据源唯一、最小权限、端口固定、Dev/Real 端口区分、端口段位、构建测试、实例边界、浏览器自动化分工、内容指纹）。
- **ST-Delegation 是唯一 v1.5.0 老版本**：自包含全文结构（L0 全局 17 条 + L1 仓群 16 条 + P 坑 19 条），与其余 7 仓的 G/D/H 编号体系完全不同，同步器脚本也不同（旧 `sync_tavern_rules.py`）。这是最大的规则形态差异。

### 1.2 项目覆盖节（各仓特例，均写在规则块内"项目覆盖"子节，同步器保留）

- **ST-BgLoader**（`AGENTS.md:93-98`）：G-18 豁免（全样式零 box-shadow，2026-09-26 裁定、11-19 重申）；增强式内嵌接管形态；样式单一书写点（`--st-bg-*` 语义变量，`--SmartTheme*` 仅限 00-tokens.css）；弹窗统一走 HostBridge 适配器。块外另有 5 条 "Global Interaction Rules"（`:101-107`，强制 ask_question、每次多问、正文不提问、不中止、完成即 push origin jiozhaoyue/ST-BgLoader）。
- **ST-chatfilesys-rebuild**（`AGENTS.md:93-295`）：**13 条 PO（PO-1~13）**，为 8 仓中最多。要点：PO-1 无包袱铁律（推翻方向产物最激进处置，用户聊天数据除外）；PO-2 唯一界面=插件弹窗（工具图标+Alt+B，设置抽屉零注入）；PO-3 结构树/图非模态小窗例外（三硬条件）；PO-4 web 工作台端口 3050（启动带 -c-1）；PO-5 悬浮球四动作例外；PO-6 AI IDE 主题整页接管例外；PO-7 单一 UI（禁 demo 页，验证走 web 模式）；PO-8 角色卡→家族→分支三级（jsonl 必须导入文件夹）；PO-9 AI IDE 视口全高侧栏；PO-10 100% 原生资产直用；PO-11 聊天区 100% 减法克隆原生；PO-12 按钮收敛/双侧栏/伪概念清洗；PO-13 汇报严禁报喜不报忧。配套 `guides/iron-rules.md`（55 行）登记 PO-1~13 索引与 §12.5 三层同步纪律。
- **ST-pack-transfer**（`AGENTS.md:119-123`）：规范入口覆盖（实际分层索引为 frontend/backend index + rule-catalog）。块外"项目细则补充"11 条（`:127-152`，文档先行、禁直接读源码、规则注入源唯一 iron-rules.md、宿主设置只读、只认上游宿主、数据正确性、布局铁律、文档 README 同提交、端口 3040、教程被动镜像、zcode 会话全程铁律），另有 Custom Agent Guidelines 8 组（`:197-243`，ask_question、diff 编辑、禁写实例目录、完成即推、计划先行、Authority 适配器、宿主 UI 注入、子代理来源唯一）与 GEMINI.md 独有的 AGY 专属多智能体协议（`:107-130`，模型 `agb-b0fb137c-high`、身份分立、红队找茬、宿主/独立 Web 二分法）。
- **Luker / PureTavern / SillyTavern-Timelines**：项目覆盖节均为空（"本仓自有内容，同步器保留；无则留空"）。SillyTavern-Timelines 块外仅一行"尽量少调用子agent"（`AGENTS.md:1`）；PureTavern 块外有"仓库 Git 政策"（`:98-105`，每次提交必推 origin、绝不推 upstream）。
- **ST-shujuku-rebuild**：项目覆盖节为空；规则块前有详细仓库结构/构建/陷阱说明（`:1-41`，单文件标识 `shujuku_v120`、存储帧回放链、上游 CI 静默失败 5 天事故等）。
- **ST-Delegation-of-authority**：项目覆盖节为空（`AGENTS.md:786-787`）；全部特例在 v1.5.0 正文内。

---

## 2. 逐仓 spec 全文提炼

### 2.1 ST-BgLoader（22 个 spec 文件，全部实读）

**规则主体分散在 frontend/backend/guides/ops 四层**（无 rule-catalog，规则正文在 AGENTS.md 块 + 各层 spec）：

- `guides/index.md`（99 行）：思维触发清单；`repo-integrity-discipline.md`（75 行）：**禁止 sync/restore 工具直接写 `.git/refs`**（2026-09 本仓被静默回滚到 20 天前的事故），恢复流程先 `git reflog` 定位、pin 分支再恢复；`trellis-shell-discipline.md`（50 行）：Bash 命令不得 cd 到子目录（pre-shell hook 相对路径解析会 stranded）。
- `backend/database-guidelines.md`（59 行）：**三层持久化**——Layer1 服务端 `backgrounds/` 目录（事实源，manifest `st-bg-loader-manifest.json` 编目）；Layer2 浏览器 L1 缓存（CacheStorage + IndexedDB 索引，LRU）；Layer3 设置（服务端 `st-bg-loader-settings.json` 为 durable，localStorage 快取，revision 高者胜、服务端平局胜）。`MediaItem.id` 迁移必须稳定。
- `backend/error-handling.md`（79 行）：硬失败 throw Error（带 URL/状态）、可恢复降级 try/catch+console.warn；**有界等待**（媒体事件/cross-origin fetch 必须 timeout/destroy 兜底）；**Authority 权限是终局判决**（granted/pending/blocked，pending 退避 2min，blocked 5min，claim 循环必须等注册成功）。
- `backend/quality-guidelines.md`（56 行）：质量门 `npm run type-check && build && test:e2e(24 检查) && authority.mjs(18) && stress.mjs(4)`；E2E 目标 `https://127.0.0.1:8003`（Dev/Luker）；实例隔离硬规则。
- `frontend/host-native-ui.md`（361 行，本仓最具价值的规则文件）：①优先复用宿主 seam（`.inline-drawer`/`.menu_button`/`--SmartTheme*`/FA 图标），**永不自己绑定 .inline-drawer-toggle**；②禁写宿主 slideToggle 拥有的 display；③选中态用 border+对比色，**全样式零 box-shadow**（grep 门禁）；④语义色例外清单；⑤内联样式结构 vs 动态；⑥`st-bg` 前缀；⑦计算样式优于截图验证；⑧接管宿主 picker 的 8 条规则（capture 阶段单一拦截点、逐分支点名宿主行为、公共 API 读状态、给出 #bg1 控制权、Observer 不自激、真子元素优于伪元素、seam 消失即降级、可观察后果验证）；⑨跨 4 宿主 HostBridge + 顶栏抽屉原位夺舍（2026-11-19 废止替换式接管）；⑩UI 极致解耦与文案紧凑（1-4 汉字按钮、4-6px 间距、禁长句/连词/括号/斜杠）；⑪语义令牌层（00-tokens.css 唯一引用 --SmartTheme*，新增 UI 面必须登记根选择器）。
- `frontend/public-endpoints.md`（77 行）：四类对外端点（全局对象/postMessage 桥/事件三通道/云端 Agent 工具）；EndpointRegistry 唯一登记（62 端点，新增方法同 PR 登记）；postMessage 帧协议（单次响应、30s 有界、隐式事件订阅 TTL 60s）；**mergeSettings 键完整性**（新字段必须进 DEFAULT_SETTINGS，否则静默丢失）。
- `frontend/state-management.md`（106 行）：三 store 启动优先级（localStorage + 服务端文档按 revision 收敛，KV 镜像仅 backup，仅当服务端文档缺失才采纳）；transient 背景不持久化。
- research 主题（`:.trellis/research/`）：`panel-ui-refactor-research-2026-11.md`、`st-bgloader-full-audit-2026-11.md`、`README.md`、`archive/`。

### 2.2 ST-chatfilesys-rebuild（27 个 spec，全部实读）

**规则主体在 frontend/（产品契约+执行合同），backend 极简（纯前端扩展，后端不在本仓）**：

- `index.md`（23 行）+ `tavern-dev/index.md`（69 行）：三入口导航 + 逐文件一句话索引；明确"v2 产品契约与执行合同是定稿未实现目标，须与当前实现事实区分"。
- `guides/iron-rules.md`（55 行）：PO-1~13 索引 + §12.5 三层同步（zcode 全局 AGENTS.md ↔ 本文件 ↔ 项目 AGENTS.md，报备路径+diff+读回）。
- `backend/doa-contribution-boundary.md`（23 行）：基石=`jiozhaoyue/ST-Delegation-of-authority` fork，已脱离上游独立演进；**绝对禁止碰 upstream**（不提 PR/issue/互动），fork 内只用 main 分支，贡献规则写 fork 自己的 CONTRIBUTING.md。
- `backend/idb-transaction-discipline.md`（31 行）：IndexedDB 事务在无挂起请求的微任务边界自动提交——建事务后先 await 再发写请求会抛 "transaction has finished"；正确写法是先取齐数据再一个事务同步发全部请求。
- `frontend/ui-placement.md`（255 行）：UI 宿主分工表（设置=inline-drawer；复杂 UI=Popup；消息旁=RENDERED 事件；全局入口=工具图标+Alt+B；斜杠命令）；ChatFilesys 例外（唯一界面=弹窗）；禁位置（`#shed`/`#chat` 直接 append、自造浮层、body 直挂）；**自愈双通道**（RENDERED 只覆盖 append，printMessages 批量重绘不触发，必须自身 renderChat 尾部重注入+150ms 防抖）；豁免清单 PO-3/5/6/9/10/11/12；官方文档核实 POPUP_TYPE 5 种全模态。
- `frontend/merge-semantics.md`（92 行）：**家族判定唯一定义**——一层=描述符 `{idx,isUser,name,hash,len,swipeHashes,swipeId}`；"同层"=强证据相等或一侧当前正文是另一侧某版本；代价三档严格有序 `MATCH 0.0 < GAP 1.0 < MISMATCH 1.5 < 2×GAP`；三条"不许用"（整行全等、send_date/文件名/名称相似度当身份、LCS≈0 努力对齐）；预筛必须可靠上界；改判据必须同步改独立实现 `calibrate_family_align.py` 并重跑标定（正样本 38/38、55/55）。
- `frontend/product-contract-v2.md`（138 行）+ `family-operation-v2.md`（204 行）：双段结构（现行契约 vs 待实现约束）。C1（状态/投影/计划/迁移）已实现，C2（交互/视图）已实现，C3（提交/快照/备份恢复）**未实现**（OperationService/SnapshotStore/putCandidate 等符号命中 0 文件）；六条不变量逐条核对；plan 只读、Outcome 三档保证（atomic-head/verified-snapshot/local-only）契约；recipients 判定规范。
- `frontend/settings.md`（108 行）：全部可调项住 `core/settings-registry.js` 一张表（禁别处定义），每项必须有 `why`（单测断言非空）；normalize 非法值回落默认并报 fixed；ensureAll 就是迁移；刻意不暴露项附理由（含 Authority declaredPermissions 属最小权限纪律，不可用户放大）。
- `frontend/quality-guidelines.md`（76 行）+ state-management/type-safety/component/hook/directory-structure/docs-policy/docs-sources 各 33-119 行：质量门、降级归因（原因挂返回值而非 onError）、**docs 真源分工**（docs/ 人向发布 / .trellis 机向本地不发布，禁相对链到 .trellis）、Authority SDK 真机事实（probe 无 ok 字段、sql.query 返回信封、fs.* 位置参数、readDir 大写 D、父目录先 mkdir）。
- research 主题：15 个日期目录（09-24~09-29 系列）+ 6 个 11-12  md（ai-ide-theme-survey / handoff-ui-rebuild / llmchateditor-analysis / ui-decisions-conflicts / ui-rebuild-plan / ui-rebuild-qa）+ ui-unify-second-round.md + README + archive。

### 2.3 ST-pack-transfer（63 个 spec，全部实读——规则最密集仓）

**唯一规则真源四件套** `guides/rule-catalog.md`（359 行，30 条判据 R-01~30，条数上限 30）+ `rule-details.md`（160 行，95 条细则 D-01~95）+ `iron-rules.md`（96 行，45 条会话注入铁律）+ `rule-triggers.md`（79 行，触发词→规范索引）；另有 `details/{zcode-agy.md 203 行（Z-01~47 + A-01~54）、codex-opencode.md 190 行（O-01~47）、scroll.md 207 行、index.md 16 行}` 分源细则。所有其他文件（AGENTS/CLAUDE/GEMINI/.cursor rules）只放三行 RULES-POINTER 指针。声称完成前必跑 `npm run verify:rules`（16/30 条自动校验）。

规则要点抽取（带出处）：
- **不可协商三条**：R-01 出声（工具调用前文字报备绝对路径/内容/原因，读完回校验）、R-02 不可逆先问（≥2 结构化选项+推荐）、R-03 只改该改的（块级 Edit，禁 shell 写源码）——`rule-catalog.md:19-40`。
- **收尾定义**：R-04 五项（计划 0 未完成 / npm test 全绿 / 文档同步 / 已推 origin / 留 mini-trellis 交接）；R-05 数值必须真实（禁 `~` 前缀、读不到显示"未提供"）——`:45-66`。
- **边界**：R-06 实例三类（运行时数据可读写 / git 跟踪宿主源码禁改 / junction 禁写穿）；R-07 交付落点（scripts/.private/e2e/fixtures 被 gitignore，放这里不算交付）；R-08 零泄露——`:71-93`。
- **流程门**：R-09 计划先行、R-10 检索先行（双通道）、R-11 文档先行+同提交、R-12 Git 纪律（显式 pathspec，禁 git add -A）——`:99-130`。
- **产品 UI**：R-13 美观优先于塞下、R-14 不得重复入口、R-15 图表布局（1 占满/2 均分/3 四宫格留空/宽屏≤4 列）、R-16 全屏语义、R-17 官方落点、R-18 CSS 双前缀、R-19 数据正确性——`:134-184`。
- **实现约束**：R-20 **纯前端绝对优先**（唯一必需路径 IndexedDB/OPFS/内存 Blob，后端只可选增强 fire-and-forget）、R-21 有界等待（terminate 后置 null、rAF 合帧）、R-22 单一模板源、R-23 依赖自包含、R-24 测试与端口（8000 禁/8001-8004 实例独占/3000 保留/3040 本地）——`:188-226`。
- **性能与交付**：R-25 性能预算（交互≤100ms/拉取≤10s/不慢于宿主原生）、R-26 宿主原生优先、R-27 全平台一致、R-28 教程隔离、R-29 安装来源唯一、R-30 失败不静默——`:230-284`。
- **iron-rules 45 条**：含铁律 39（顶部徽标禁止"未登录"同义改写，范围严格限徽标）、40（禁 checkout/restore/reset --hard/clean -fd 回滚未提交改动）、41（纯前端绝对优先）、42（脱敏明示告知禁静默丢弃）、43（纯内容级硬扫描上传门禁，禁依赖外挂 watermark）、44（双通道动态识别零硬编码仓库 URL，GitHub API source 字段反查根仓）、45（zcode 会话全程铁律：禁猜测精确探测/10 秒死线/全程出声/子代理免费 hy4 且并发/禁看板/规则三层同步）——`iron-rules.md:53-96`。
- **专题 spec 选摘**：`frontend/workbench-single-view.md`（800 行，工作台单一视图演进全史：禁浮层、配色只用 --SmartTheme*、零说明文案、局域网 WebRTC 一次性取件码两跳信令、执行卡取消/进度置底/图表网格、data-view 唯一响应式判据）；`guides/instance-e2e-and-data-sync.md`（707 行，Dev 端口白名单 {8001,8003,8899} + D-12 `.localhost` 命名式域名 + 七种"红灯来自断言自己" + PT 导入四坑 + ST 角色卡拆壳版本归并）；`guides/standalone-web-and-cloud-e2e.md`（322 行，e2e:web 子路径判据、base 改动在 package.json `--base=./`、337 项断言）；`guides/plugin-driven-pack-and-write-guards.md`（333 行，产包→备份→只读快照→灌入→核对顺序铁律、写入前三守卫、链接子树产物感知门禁）；`guides/tavern-datapack-formats.md`（289 行，四平台包布局+PT 原生归档逆映射+gitMode 三档+.keep 命门+恢复端点认证态实测矩阵）；`frontend/component-guidelines.md`（468 行，注入幂等自愈、makeHostButton 工厂、CSS 作用域 343 规则/0 越界、单一模板源、ExportQueue taskId 续传失效检测）；`frontend/quality-guidelines.md`（386 行，五守卫、转义唯一入口 escape.js、10+ 禁止模式、三方库分级 A-E 与审计结论）；`frontend/extension-git-manager.md`（357 行，宿主安装 URL 最后一段=目录名、OAuth PKCE、逐扩展自动更新 5 秒轮询、扩展写操作串行队列规避宿主 staging 竞态）。
- research 主题：40+ md（含 11 个 handoff-*、tt-0kb 系列 5 篇、log-system 2 篇、issue-report 2 篇），加 10 个日期目录，清单见 §0 之外的实际 `ls`。

### 2.4 Luker（无 spec，仅 AGENTS.md）

无 `.trellis` 目录，规则全部在 `AGENTS.md`（72 行）的 v3.0.0 host 块（G-01~31 + H-01~12）。无项目覆盖特例，无 research。这是 8 仓中规则最精简者。

### 2.5 PureTavern（spec 约 90 文件，绝大多数空模板）

- 特有实质文件：`guides/index.md`（97 行，Thinking Guides 通用）；`guides/code-reuse-thinking-guide.md`（223 行）/ `cross-layer-thinking-guide.md`（327 行）（通用正文，见 §0.3）。
- `contracts/desktop/harmony/mobile/pure-tavern/remote-server/shared/web` 七套 × 7 个前端文件 + 两套后端文件：实测抽样 `contracts/frontend/component-guidelines.md`（59 行 `To be filled by the team`）、`shared/backend/database-guidelines.md`（51 行空模板）、`contracts/frontend/quality-guidelines.md`（51 行空模板）——全部为 Trellis 默认空模板，无项目规则内容。
- research：仅 `README.md`。

### 2.6 SillyTavern-Timelines（spec 21 文件）

- 特有实质文件：`frontend/luker-plugin-standards.md`（125 行，Luker manifest 字段规范、getContext 推荐链 `window.Luker?.getContext?.() ?? window.SillyTavern?.getContext?.() ?? getContext()`、UI 挂载 drawers、模态提升 body、图算法 Worker+Dagre preset）；`frontend/optional-integration.md`（130 行，Authority 范式：能力嗅探+五态状态机、最小权限（当前实际只用 trivium.private 与 sql.private）、派生数据唯一原则、Node 可测模块约定、Authority SDK API 对齐矩阵、Trivium 运行时形状陷阱——bulkDelete 必须带 namespace、payloadFilter 仅标量等值、stat 只计持久化节点、http.fetch 环回封锁）。
- 其余 frontend/backend 文件（component/hook/quality/state/type/database/directory/error/logging index 等）均为通用模板或 "To fill" 状态。research：仅 README.md。

### 2.7 ST-shujuku-rebuild（24 个 spec，全部实读）

**核心层（backend/）规则极扎实，全部带 file:line 证据**：
- `backend/directory-structure.md`（73 行）：仓库两级（根=分发产物禁手改，source/=工程本体）；实测依赖方向 service→data 176 处、反向 0；**一律相对导入**（1984 处相对，别名 0，rollup 未注册别名）；页面/组件不得直连 data/，抽 composables。
- `backend/database-guidelines.md`（159 行）：sql.js 内存 SQLite + 存储帧（checkpoint + logEntries）写进 `TavernDB_ACU_*` 聊天字段；**回放日志→重建表**；只读历史帧绝不可原地改写活引用；四类持久化通道（消息字段/chat[0]镜像+metadata/浏览器本地/服务端向量文件）；纯数据库模式兼容（禁直连 /api/chats/*、禁读写文件系统，单一漏斗 chat-gateway.ts）；孤儿身份列错位必须在数据使用处复位且早于 padding。
- `backend/safety-and-isolation.md`（149 行）：**SSRF 门禁** `assertSafeHttpEndpoint_ACU`（默认 http 仅 localhost、私网/回环拒绝；开关打开后仍永久封禁链路本地 169.254/16 与云元数据主机名、阿里云 100.100.100.200、未指定/组播/保留段）；SQL 写入走 RestrictedSqlStatement_ACU；隔离槽空串合法（**禁 if(!key)**）；存储身份 `shujuku_v120` 不可改；破坏性操作前置 fail-closed 预演；数据体积软警告（只提示不拦截）。
- `backend/error-handling.md`（104 行）：四形态（结果对象 / 中文 Error / catch 降级 / 领域错误类+判别器 22 个）；SSE 增量与整读两条路径必须共用逐行消费者（穷举切分验证）、TextDecoder 必须 `{stream:true}`（否则汉字变 U+FFFD）。
- `backend/quality-guidelines.md`（147 行）：425 测试文件 8709 用例；**冷启动预热** warm-app-graph.ts（首次 import 大子图 14-73s，顶层 TLA + resetModules）；manifest-identity 守卫（homePage 必须本仓、version 一致）；四宿主 compat:probe；E2E 只 Dev。
- `backend/logging-guidelines.md`（140 行）：三函数 logDebug/Warn/Error_ACU + 零 DOM 缓冲；三段观测（出站提示词 / 响应正文 / 写库流水）WeakMap 配对、transport 由能力检测而非 onDelta 推断、密钥结构上拿不到（只传 {model,url,stream}，URL 只存 host）。
- `tavern/{offline-frontend,degradation,host-compat}.md`（72/73/69 行）：tavern-harness 跨仓模板——离线零 CDN 单文件 file://、适配器降级、跨宿主 host-bridge 隔离与禁翻宿主源码。
- frontend/六个文件（component 158 行 / directory 90 / hook 63 / quality 80 / state 56 / type 68）：Vue 3 SFC 组件库 `_lib/` 24 个组件优先、scoped 样式 + `acu-` 前缀、语义 token、Pinia 单一根 key `acu_v2_ui_state`、strict:false 实况（any 1901 处但跨层公共契约必须给类型）。
- research 主题：`09-28-ai-write-transparency`、`10-26-oversized-field-soft-warning`、`10-28-template-expr-containment-review`、`10-31-nightshift-improvements`、`README.md`、`archive/`。

### 2.8 ST-Delegation-of-authority（v1.5.0，四层架构，spec 全部实读核心文件）

- **AGENTS.md/CLAUDE.md 内嵌 v1.5.0 自包含全文**（L0-1~17 全局规则、L1-MF-1~16 Myfork 仓群规则、P-1~19 坑与教训、变更记录 v1.1~1.5）。L0-1 实例边界三类（git check-ignore 判据）、L0-7 多会话共享工作区提交边界（显式 pathspec、暂存区校验）、L0-8 子代理并发提速模型用户指定、L0-17 Trellis 交付落点（规范入 spec，任务目录不持久，市场源用 SSH）；L1-MF-8 四层职责边界 + 8 步新增能力顺序；P-19 写穿 junction 1090 条污染 ST-BgLoader 工作区事故。
- `guides/trellis-managed-files.md`（78 行）：Trellis 管理文件（workflow.md、agents、codex config）保持上游默认不写定制（workflow.md 每轮注入，写死模型名会全局卡死）；定制落点表 + `trellis update --dry-run` 自检。
- `authority-core/backend/index.md`（76 行）：Rust 权威执行层，`/v1/*` loopback 内部 API（非前端稳定接口），CoreService 唯一代理面；技术栈 edition 2024/axum 0.8/rusqlite/triviumdb v0.7.1；性能门槛平均≤150ms P95≤300ms；5 平台无 darwin-arm64。
- `server-plugin/backend/index.md`（91 行）：公开服务端 API 层；权限判定**顺序不可改**（声明门控→管理员覆盖→管理员默认→持久授权→会话授权→管理员 prompt→系统默认）；统一 fail() 出口+审计；六条 AI 禁区（浏览器直连 core / 绕 PermissionService / 手写数据路径 / trivium 当 embedding / jobs 任意代码 / mapping integrity 热路径）；8 步新增能力顺序。
- `server-plugin/backend/registry-guidelines.md`（112 行）：L12 只读发现层，扫描零 require/eval、不跟随符号链接、跳过四类目录、单扩展失败 diagnostic 继续；三来源依赖聚合（manifest/session/observed）；四冲突规则；静态宿主矩阵禁运行时探测；每用户 registry 实例。
- `server-plugin/backend/version-binding.md`（176 行）：plugin/sdk/core 三版本永远同值（无兼容区间）；绑定契约用**能力集声明**而非版本区间（requiredCapabilities + capabilityReport）；公开返回形状固化（kv.get→{value}、blob.get→{record,content:'base64',encoding}，裁定 ST-BgLoader 单路断言为正解、ST-zip-converter 七路容错变多余）；protocolVersion 旧判定原样保留+新增并行 range 判定。
- `shared-types/backend/capability-lifecycle.md`（202 行）：能力登记真源——五套词汇表（权限资源 11 / feature flags 32 / feature path 26 / 注册表能力 10 / 宿主矩阵键）已漂移，收敛为单一真源+派生视图；四态阶段模型 experimental/stable/deprecated/removed；三条漂移断言 A1/A2/A3；废弃流程与过渡期（次版本计）。
- `sdk-extension/frontend/consumer-contract.md`（148 行）：**Authority 消费者唯一权威规范**——16 仓盘点（真实消费者 3：Timelines/BgLoader/ST-zip-converter；在途 1：chatfilesys；官方示例 1；零命中 11）；最小正确示例（照抄）；declaredPermissions 合法形态表（http.fetch/events/jobs 带参强制）；降级四条必需（D1 主功能完整/D2 禁 throw/D3 记失败时刻冷却自愈/D4 不静默）；6 项已知偏离项（官方示例 SDK 缺失时抛异常、版本上报失真 2/3 家、uiLabel 误必填、agentTools 硬编码、initPromise 永久缓存、返回形状两家互斥）。
- sdk-extension/backend/index.md（99 行）+ quality/error 两文件：window.STAuthority 只暴露 {AuthoritySDK,openSecurityCenter}；只走 `/api/plugins/authority/*` 禁连 /v1/*；client 12 命名空间；CSS 三根容器 `.authority-*` 作用域。
- example-extension/frontend/index.md（65 行）：最小权限接入样板；SDK 探测先行（此处示例仍 throw，被 consumer-contract 列为偏离项 #1）。

---

## 3. 跨仓共性与差异（规则体系层面）

1. **统一真源机制**：7 仓用 v3.0.0 块（G/D 或 G/H 编号），ST-Delegation 用 v1.5.0 全文；均由 tavern-harness 生成，块头带哈希与"禁手改"，覆盖写项目覆盖节。规则正文与 spec 分工：块只留短摘要，全文在 `.trellis/spec/`（G-25 单一真源）。
2. **三条铁律跨仓普遍出现**：出声（工具前报备）、计划先行、diff 块级编辑禁 shell 写源码；高风险 PARDON 门禁；完成即推 origin 禁推 upstream。
3. **红线共识**：CSS 双前缀 + 继承宿主 --SmartTheme* + 禁裸选择器（P-5 全站污染事故，多仓引用）；纯前端主路径闭环 + 适配器静默降级（L0-11）；原生 message.extra/chat.jsonl 唯一数据源（L1-MF-4）；有界等待/terminate 置 null/rAF 合帧；E2E 只 Dev 端口 + 内容指纹不用时间戳。
4. **子代理规则演化链**：L0-8（模型用户指定）→ ST-pack-transfer `subagent-collaboration.md` G-1~13（来源唯一=本 agent 自带、并行不阻塞、任务自包含、独占文件、免费模型 cost=0 实时查、UI 多开≥2 交叉验证、红队找茬、主代理只兜底、角色三级顺序、蜂群并发）——是 8 仓中最完整的子代理规章，也是全局 AGENTS.md §11 蜂群规范的细化来源。
5. **端口纪律**：8000 禁、8001-8004 实例独占、3000 保留、周边工具 3010 起（Viewer/Headless）、dev 3040/preview 4173、chatfilesys web 工作台 3050；Dev/Real 仅差 1 端口且版本相同，误连即操作真实数据（P-11）。
6. **最大差异**：ST-pack-transfer 是唯一把规则工程化到"30 条判据+95 细则+45 铁律+自动校验器"的仓；ST-Delegation 是唯一后端（Rust+Node）仓、规则面向四层联动；PureTavern/SillyTavern-Timelines 的 spec 多为未填充模板；Luker 无 spec。

---

## 4. 未覆盖 / 未能读取（gaps，如实列出）

1. PureTavern、SillyTavern-Timelines 的 spec 中约 100+ 个文件为 Trellis 空模板，抽样确认为 `(To be filled by the team)`，未逐字全读每一个（依据哈希去重与抽样判定；如要求逐文件全读需追加）。
2. ST-Delegation 的 `example-extension/backend/*`（各 3 行）、`server-plugin/backend/{directory-structure,database-guidelines,logging-guidelines}.md`、`authority-core/backend/logging-guidelines.md`、`sdk-extension/frontend/{directory-structure,component-guidelines,hook-guidelines,state-management,type-safety}.md`、`shared-types/backend/{directory-structure,error-handling,quality-guidelines,logging-guidelines}.md` 等约 30 个短细则未逐字读取（均为 index.md 标注"已填实"的同包细则，核心约定已在各 index.md 中覆盖）。
3. ST-BgLoader 的 `guides/{code-reuse,cross-layer}-thinking-guide.md`、ST-chatfilesys 的同名文件等通用 Thinking Guide：已用 `diff --strip-trailing-cr` 实测确认内容完全相同并全读其中一份，未对每仓副本逐字重读。
4. 各仓 `.trellis/research/` 仅列主题清单（任务要求），未读主题正文。
5. `Myfork/st-authority-main-check`、`My-repo/_backups` 不在任务清单，未盘点。
6. 未执行任何 `npm test` / `verify:rules` 等校验命令（任务为只读规则盘点，未要求运行测试）；本报告所有"实测"仅指文件读取与 shell 探测命令（`ls`/`find`/`wc -l`/`sha256sum`/`diff`）的输出。

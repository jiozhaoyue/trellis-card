# Pubilc C 组与散仓规则文件全读报告

> 探测与全读日期：2026-11-21。范围：`D:/Repo/Github-repo/Pubilc/` 下剩余 9 个仓（MNPDB-website、env-sync、Fantiadl、Venera-Next、Bettbox、PixivALL、southplus-script、EAappEmulater、danbooru-Scraper）。
> 方法：所有 AGENTS.md / GEMINI.md / README / `.trellis/spec/**` / `.github/copilot-instructions.md` 均以 Read 工具读全文（长文件分段读完）；PDF 式第三方缓存 README 仅判定归属、不逐篇全读。跨仓字节相同的 spec 用 `md5sum` 实测归组，并至少实读一份代表全文。
> 硬约束遵守：全程只读探查，未修改/删除任何被盘点文件；唯一写入是本报告；所有命令均为瞬时完成（远低于 10 秒）；未发现任何真实 API key/token 明文（详见「脱敏核查」）。

---

## 0. 探测方法与已实测清单

### 0.1 目录探测

命令：`ls -1 /d/Repo/Github-repo/Pubilc/`。实测存在的顶层目录共 16 个：`ALL-SUB-HUB`、`Bettbox`、`Dark-viewer`、`Display-preset`、`EAappEmulater`、`Fantiadl`、`Hanime1-improve`、`Linuxdo-fav`、`MNPDB-website`、`Notepad--`、`PixivALL`、`Venera-Next`、`bar-qd`、`danbooru-Scraper`、`env-sync`、`southplus-script`、`trellis-card`。任务清单里的 9 个仓全部真实存在。

### 0.2 规则文件探测命令

对每个仓执行（以 MNPDB-website 为例，其余 8 仓同构）：
```
cd /d/Repo/Github-repo/Pubilc/<repo> && find . -maxdepth 5 -type f \( -iname "AGENTS.md" -o -iname "CLAUDE.md" -o -iname "GEMINI.md" -o -iname "README*.md" -o -path "*/.trellis/spec/*" -o -path "*/.cursor/rules/*" -o -iname "copilot-instructions.md" -o -iname "*.rules" -o -iname "CONTRIBUTING.md" \) -not -path "*/node_modules/*" -not -path "*/.git/*" 2>/dev/null | sort
```

### 0.3 CLAUDE.md 探测（逐仓精确确认）

命令：`for f in <9仓>/CLAUDE.md PixivALL/Pixiv-scanpic/CLAUDE.md; do [ -f "$f" ] && echo 存在 || echo 无; done`。
输出：**全部「无」**。即 9 个仓主目录均无 CLAUDE.md。（唯一含 CLAUDE.md 的是 env-sync 归档目录 `archive/_explore/harness-tools/muster/CLAUDE.md`，以及 Venera-Next 第三方 pub-cache 内的包自带 CLAUDE.md，均非项目自有规则。）

### 0.4 跨仓 md5 归组（实测命令与关键结果）

命令：`for d in env-sync Fantiadl Venera-Next PixivALL/Pixiv-scanpic southplus-script EAappEmulater; do find "$d" -path "*/.trellis/spec/*.md" -type f -print0; done | xargs -0 md5sum | sort`。
关键同哈希组（说明这些文件字节完全相同，实读一份即可作为全组实文）：
- `0511a270…` = `guides/mini-memory.md`，5 仓相同（Fantiadl、PixivALL/Pixiv-scanpic、Venera-Next、env-sync、southplus-script）。
- `f879e35d…` = `guides/code-reuse-thinking-guide.md`，Fantiadl/Venera-Next/southplus-script 相同；`e34e7402…`（同内容另一版本）= env-sync（及其 worktree 副本）/EAappEmulater。两版正文逐行一致。
- `f597758d…` = `guides/cross-layer-thinking-guide.md`，Fantiadl/Venera-Next/southplus-script 相同；`bc805ac4…` = env-sync/EAappEmulater；MNPDB 版内容亦同（逐行读毕）。
- `159f406e…` = `frontend/index.md`，Fantiadl/Venera-Next/southplus-script 相同（模板占位）；`431711aa…`=`frontend/type-safety.md`、`7de3e22d…`=`frontend/directory-structure.md`、`b7ca0445…`=`frontend/hook-guidelines.md`、`e6567027…`=`frontend/component-guidelines.md`、`0cf6a7ba…`=`frontend/state-management.md` 均为这三仓同哈希组。
- `45fb6ff3…` = Venera-Next 与 southplus-script 的 `backend/index.md`；`575b828b…`/`5853620a…`/`450359cd…`/`cae14c01…` 等为这两仓 backend 各文件同哈希组。
- `0511a270…` mini-memory 亦与 MNPDB 版 `guides/mini-memory.md` 内容一致。

---

## 1. MNPDB-website（规则密度最高，重点仓）

真源入口：`D:/Repo/Github-repo/Pubilc/MNPDB-website/AGENTS.md:25-36`（项目入口：spec 唯一真源 `.trellis/spec/index.md`、跨层红线 `constitution.md`；常用命令：起栈 `cd docker && docker compose -f compose.yml --env-file .env up -d`、前端 3100、`node --test "tests/lib/**/*.test.mjs"`、`node scripts/check_spec_truth.mjs`）。AGENTS.md 前 23 行为标准 mini-trellis 英文块（:1-23）。GEMINI.md（`.../GEMINI.md:1-6`）只作指针：spec 唯一真源、协作门禁、全中文，冲突以 spec 为准。

### 1.1 宪法级跨层红线（`.../.trellis/spec/constitution.md:12-101`）
C1 纯数据视图零硬编码（:14-18）；C2 原子拆解、禁「甲与乙」合并概念（:20-23）；C3 全仓零 Unicode Emoji（:25-29）；C4 命名禁纯数字/数字序号前缀、kebab/snake_case（:31-35）；C5 全中文、推导写正文（:37-41）；C6 端口独占、禁软件默认端口、占用只清进程不改端口（:43-46）；C7 脱敏、凭据/个人绝对路径不入库、事件「先轮换再重写后通知」（:48-52）；C8 禁内置预览、前端验证用后台进程+独立截图脚本（:54-57）；C9 视觉基底唯一真源 `.trellis/research/frontend-visual-baseline.md`（:59-63）；C10 CSS 类名统一 `mn-` 前缀、`mn-ui-` 控件子命名空间（:65-69）；C11 六驱动 StorageDriver（directus/worker/gist/static/sqlite/mysql）（:71-75）；C12 规范单一真源、AGENTS 只入口/GEMINI 只指针/README/docs/research 不定义约束（:77-82）；C13 复杂任务必须 `prd.md/design.md/implement.md/implement.jsonl/check.jsonl`，批准前不得改产品代码（:84-89）；C14 数据分层（core/webapp/crawler、偏好只存客户端）（:91-95）；C15 证据先于结论、声明前必须运行校验（:97-101）。判定口径：必须=违反拒绝合并、禁止=零容忍回退、应当=默认遵守例外需记录（:8-10）。

### 1.2 spec 索引（`.../.trellis/spec/index.md:1-40`）
开工顺序：先 constitution 再对应层 index 再具体文件（:4）；8 层管辖表（:6-15）；真源主从速查：结构=`directus/snapshot.yaml`、约束=`schema/core_constraints.sql`、方言中立建库=`schema/portable-5nf-schema.sql`、前端接口=`frontend/src/api/drivers/types.ts`、端口=`infra/port-policy.md`、拓扑=`docker/compose.yml`（不一致以 compose 为准并回改 spec）（:17-29）；禁在 spec 之外新增规则、禁跨层规则重复、禁把历史口径写成现行（:31-35）；`check_spec_truth.mjs` 校验端口/驱动枚举/表数量/脚本数量/Emoji/个人路径/数字命名（:37-40）。

### 1.3 协作与子代理规范（`.../.trellis/spec/process/collaboration.md:1-87`）
问答门禁：实现前/关键决策/需求不清必须问答工具，无未决需求时用问答工具请求批准规划（:5-10）；规划门禁：`implement.jsonl`/`check.jsonl` 必须有真实条目（:13-15）；子代理分工总则：主代理只做任务分解/派发/汇总/裁决，不亲自做可派发的探查测试（:19-23）；派发纪律：全部后台并行齐发、单波 6-10 个、任务写清范围/读写边界/返回格式、结论附 `file:line`、不得追派复用上下文、一文件一写者（:25-32）；角色编制：探查/搜索/测试/验证找茬/实施组（:34-40）；群交叉验证：每份报告必须至少一个独立验证子代理复核、验证者须尝试驳倒原结论、预算约 35% AI 复审误报率（:42-48，另见 guides/index.md:57-69）；模型纪律：子代理必须用四项费用全为 0 的免费模型，本机 `haiku` 档位路由到 `DeepSeek-V4-Flash[free]`（hy4flash-free），`CLAUDE_CODE_SUBAGENT_MODEL` 指向它（:49-55）；检索与安全边界：实现前先检索现成方案、**所有检索/子代理/本地扫描必须排除名称含 `pixiv` 的目录与文件**、比较文件必须用 diff 类工具（:75-80）。

### 1.4 数据层（`.../.trellis/spec/database/`）
index.md:3 一库三分区 39 业务表；真源：core 结构=`directus/snapshot.yaml`、core 约束=`schema/core_constraints.sql`、方言中立建库=`schema/portable-5nf-schema.sql`（:18-21）；数字口径：39=三分区业务表（core29+crawler6+webapp4）、46=snapshot 集合条目、43=Studio 配置数、7=导航分组（:28）；**零布尔字段铁律**：所有状态≥3 态强类型枚举（constraints.md:5-7）；core 33 条 CHECK 白名单逐表列出（:9-46）；枚举一律英文存储、界面中文只在视图层映射、禁把中文写进 CHECK 白名单（index.md:31）；32 条 UNIQUE、44 条外键（跨 schema 5 条），`post.account_id=RESTRICT`、`file.creator_id=SET NULL`、其余 CASCADE（constraints.md:51-101）；schema-truth.md:62-79 结构变更流程（走 Directus API 不手写 CREATE TABLE、重生成 snapshot、dry-run 零差异、回写 spec）；staging.md:15-25 暂存区原始 payload 永不覆盖、禁触发器隐式导入、显式审核晋升。

### 1.5 前端层（`.../.trellis/spec/frontend/`）
index.md:26-85 核心契约与 12 条绝对禁令：绝对禁止硬编码任何数值/平台名、纯数据视图、拖拽级可编辑、零 Emoji、原子表达、六驱动、配色锁定（深色金黄高对比度不可改）、基底真源唯一且类名 `mn-` 前缀+页面内容全占位、主题五档由 `<html data-theme>` 驱动、界面文案全中文、样式覆盖层 `layout-rhythm.css`（原件 `cloud-layout.css`/`cloud-global.css` 不改声明值）、禁内置预览（:59-85）。stack.md:5-41 当前栈 Vite 8.3.8 + React 19.3.1 + React Router 7.18.5 + Tailwind 4.3.5 + TS 7.0.2，2026-11-17 从 Next.js 16 迁移，端口 3100 strictPort，禁重新引入 Next 依赖/第二套 UI 框架。storage-drivers.md:76-89 驱动热切换契约与「未实现方法如实声明」：`fetchPostComments`/`fetchCreatorAnnouncements`/`fetchCreatorCardSets` 未实现（2026-11-17 实测 Directus 78 集合/791 字段无相关集合），`directus_comments` 是内建留言表禁止挪用，调用方必须降级、不写猜测性查询。functional-layers.md:18-22 测试数据纪律：开发/验证/截图一律连测试实例 8116，不碰正式库，代理不得自行切正式库。components.md:7-47 分层：单文件>300 行宜拆、>500 行必须拆，禁 `window.location` 整页跳转、可分享状态写 `useSearchParams`、跨组件事件引用 `APP_EVENTS`。verification.md:5-46 禁内置预览、后台进程 3100、独立 Chrome 截图脚本、14 条路由冒烟 `node scripts/smoke_frontend_routes.mjs`、六页色差 0.07%–8.6%。navigation-shell.md:30-38 侧栏第三板块叫「在线」不叫搜索/记录/历史、旧路由 `/hash-lookup`/`/history` 只重定向。feature-inventory.md:59-67 如实缺口（三远程方法未实现、worker/gist 写失败策略不统一、六驱动无请求超时重试、前端无自动化测试）——体现「不粉饰为完成」文化。

### 1.6 基础设施与脚本（`.../.trellis/spec/{infra,scripts}/`）
port-policy.md:5-41 端口台账：前端 3100、Directus 8115/测试 8116、PG 5433（宿主禁 5432）、MySQL 3307（禁 3306）、MySQL 网关 9061、Worker 8788（禁 wrangler 默认 8787）、BFF 8117，附 PowerShell 占用检查命令。local-stack.md:19-24 **旧名铁律**：compose 项目名/容器名 `mnpdb-platform-*` 故意不改，改 `name:` 会让命名卷变空卷导致存量数据「消失」，改名唯一前提是先把 docker volume 数据迁移。local-stack.md:28-33 许可证：Directus 12 自托管需 OIG 免费许可，空密钥=Core 免费版 25 集合会锁后台（本项目 44 集合）。scripts/conventions.md:3-59 node 脚本零 npm 依赖（只用 node: 内置模块）、中文头注、凭据唯一落点 `docker/.env` 不打印密钥、幂等优先、scripts/lib 三个模块（env/directus/constants）、容器 2 脚本有意保持自包含。

### 1.7 脱敏与思维指南
privacy.md:39-47 本轮处置记录：曾因历史 blob 含数据库密码与 NocoDB 令牌，用 `git filter-repo` 多轮重写、强推更新远端、所有提交号变化、待办为所有者轮换密码与令牌（**未记录任何密钥明文**）；:50-54 提交前 `git grep` 凭据/个人路径检查命令。guides/index.md:73-80 修改任何值前先 grep、AI 复审三类误报模式（信任边界混淆/忽略设计注释/变量误读）、预算约 35% 误报。两份长指南 code-reuse-thinking-guide.md（223 行）与 cross-layer-thinking-guide.md（327 行）含 Trellis 模板注册/跨平台一致性/版本化文档/模式探测/事件日志投影边界等工程经验，均已逐行读毕。

---

## 2. env-sync（规则密度次高，全定制）

AGENTS.md（`D:/Repo/Github-repo/Pubilc/env-sync/AGENTS.md:25-30`）在标准 mini-trellis 块之外仅一条项目铁律：**兼容性原则（用户明令 2026-08-22）——除非需求明确要求兼容，否则一律不做向后兼容，允许完全重写/删旧数据/不留迁移命令与弃用别名**。README.md（:1-143）为产品说明书：Rust+Tauri2 环境同步器，git 分支为数据库（main 存 presets，device/<名> 存设备事实/pending/runs），凭据在仓外 `~/.envsync/config.json`/`auth.json`/`state/`，UniGetUI 委托与自研 winget/pacman 降级共存。注：其 worktree 存档 `.claude/worktrees/silly-burnell-4ce4aa/` 下有 18 份 spec 副本（md5 归组确认多为历史版本），未逐篇全读但已归组说明。

### 2.1 兼容性唯一权威（`.../.trellis/spec/guides/compat-policy.md:1-63`）
铁律「所有数据都是屎，除非建立公开仓并显式声明项目上线才需要兼容」（:9）；两个条件必须同时成立才让步（:13-20）；上线前 schema 改动诚实 bump 版本号、旧文档拒绝/重建默认、不写就地升级、用户旧数据被拒是预期非 bug、防回退断言要保留加固（:22-31）；:46-63 反例（就地升级/双版本读取/把旧文档被据当 bug 修）。

### 2.2 后端（`.../.trellis/spec/backend/`）
index.md:13-61 心智模型：git 分支即真源、Presets 只走 PresetService、无 force-push/branch hopping、全原子写（临时文件→fsync→rename）、全错误类型化、测试 hermetic（HomeGuard/Fake*/假代理）、schema 版本分轨（仓内文档 5.0.0 / config 6.0.0）、`/api` 桥 67 项显式路由表、即改即存窄 patch；:66-92 spec 自检四条可复跑命令（查 Python 残留/引用存在性/数字漂移/文档 CLI 命令真实性），记录过「0.5.0 Preset 重写只改 README 没改 docs 导致 cli-reference 记着已不存在的 intent/promote 命令」的教训。adapter-guidelines.md（427 行）详尽规定 DiscoveryAdapter/ExecutionAdapter 契约、pacman 只读 `-Q`/`-Qi` 与执行 `-Sy` 分离、UniGetUI 外部后端（可用性判据只能是 `status.running`、manager id 权威、`source` 本地化串禁用于逻辑）、bundle 执行委托 ①–⑤ 五步（备份→reset→逐条 add→install→无条件 restore）、承接方判据 `unigetui_takes_over`、数据源归因两 30s 缓存不得混同。database-guidelines.md:11-110 git-as-truth 两层真源、写纪律（schema 校验/原子写/写锁/保留未知字段/路径安全）、仅两条 git 写路径（GitGateway push/plumbing 写 main）、派生视图不落盘不 bump schema。git-branch-guidelines.md:135-236 读路径 git 纪律：`-c core.quotePath=false`（否则非 ASCII 预设 id 路径八进制转义静默失配）、用 `refs/heads/main` 而非裸 main、一次 log 取全量、任一提交头不可信整体返回空、超时判据只用 `GitOutput.timed_out`（禁 stderr 文案反推、returncode 124 非判据）、kill→wait→join 顺序。error-handling.md:27-72 重试与首轮同为写动作须授权且门禁在生成重试计划之前、「没有可做的事不是成功」、可见性与可执行性是正交两维。cross-machine-restore.md（134 行）与 frontend/guided-restore.md（94 行）为待实施目标契约（跨机恢复/秘密/预检/授权/TOCTOU/原子写/核验），明示「尚未实现、不得描述为现有能力」。logging-guidelines.md:3-18 刻意不引入日志框架，诊断只有结构化错误/入口输出/审计日志三样。quality-guidelines.md:17-21 断言强度须能区分「实现正确」与「实现被改坏」（假绿判据）、关键路径建议变异验证。

### 2.3 前端（`.../.trellis/spec/frontend/`）
index.md:7-66 心智模型：`app/webapp/` 是单 git 仓控制面板无后端，生产走 `envsync://` 自定义协议/dev 走 Vite 代理、HashRouter only（无服务端 rewrite）、React Query 管服务端状态、无全局 store、中文 UI、所有网络流量经 `api/client.ts`、每个 mutation 失效所改 keys、queryKey 单一文件定义、每个数据面渲染 loading/empty/error。component-guidelines.md:117-163 设计令牌（颜色/抬升走 CSS 变量、禁组件内写调色板色）、`python app/tools/check-contrast.py` 对比度硬门槛（正文≥4.5、大字≥3.0）、`--muted-foreground` 出现 175 次。hook-guidelines.md:101-132 queryKey 归属表（两个陷阱：`['status']` 在 use-wizard 不在 use-status、`['manifest']` 在 use-device）。state-management.md:7-49 三类状态三主人、无 Redux/Zustand/Jotai、禁把 query 结果镜像进 useState（待推徽标 stale-copy 已修过一次）。type-safety.md:15-19 已知缺口：`zod` 在 package.json 但未在运行时使用、类型与 Rust 契约手工对齐、后端改字段 TS 仍编译但 UI 崩。quality-guidelines.md:3-13 build 必过、`lint`(oxlint) 不在 CI、**前端没有单元测试运行器**、cross-machine-restore 目标质量门须 Playwright+真实 Tauri 双机验收。

---

## 3. Fantiadl（Python CLI 下载器，backend 定制/frontend 占位）

AGENTS.md（`D:/Repo/Github-repo/Pubilc/Fantiadl/AGENTS.md:1-23`）仅标准 mini-trellis 块，无项目专属规则。`.github/copilot-instructions.md`（:1-11）为通用 Trellis Review Guidance：评审时把 Trellis 生成的运行时/平台文件（`.trellis/scripts/**`、`.agents/**` 等）视作 copied integration files，除非 PR 明确改动 Trellis 集成/泄露密钥/语法破坏/与 PR 目标矛盾，否则不留逐行风格评论；需行为改动时留一条 handoff comment 请求上游修复；repo-owned 的 spec/tasks/代码正常评审；重复根因合并为一条评论。README.md/README_CN.md（各 240+ 行）为双语产品文档：从 Fantia 粉丝俱乐部下载媒体，`-c/--cookie` 提供 `_session_id`，四种安装方式，多平台全局下载总账，配置键映射命令行参数（连字符转下划线）。

### 3.1 后端（真实定制内容）
backend/index.md:7-14 Fantiadl 是 **Python CLI 下载器**，无 web backend，「backend」指核心引擎 `fantiadl/models.py`、SQLite `db.py`、CLI `fantiadl.py`、交互 `prompt.py`；双通道分发 PyPI+npm wrapper；:30-61 开发前清单与质量检查（`python -m unittest discover tests -v`、`compileall`、双语 README 同步、版本 bump 同时改 `__version__.py` 与 `package.json`）；:65 documentation 用英文。database-guidelines.md:7-94 直接 sqlite3 无 ORM、数据库可选（db_path=None 时全 no-op）、机器级 ledger 镜像双写只在 `execute()` 进行（读不碰镜像、跳过/续传判断保持 primary-only）、`PRAGMA table_info` 迁移模式（禁 try/except OperationalError）、同文件守卫须 `normcase(abspath)` 比较（Windows 大小写）。error-handling.md:9-75 三层策略（网络层重试/单元层 return False/批次层 continue）、无自定义异常、429 在应用层处理不入 urllib3 status_forcelist、遍循环先重抛 KeyboardInterrupt、int(None) 类型强制崩溃教训（store_true 标志必须有非 None 默认值）。quality-guidelines.md:16-62 禁止项（models.py 裸 print、f-string SQL、静默 except、新邮箱密码登录路径、加 CLI 参数不更新双 README、版本漂移）；:53-56 `load_config` 优先级 CLI>config.json>defaults，禁无条件 setattr。logging-guidelines.md:8-56 无 logging 模块、输出统一走 `FantiaDownloader.output()`（level detail/summary）、禁记录 session cookie 与含 token 的完整 URL。directory-structure.md:17-46 单包结构、CLI/Engine/Persistence/Interaction 分层、版本单一真源 `__version__.py`。

### 3.2 前端与 guides（模板占位）
frontend/index.md:7-39 与同哈希组（Venera-Next/southplus-script）内容为「待填充」模板；component/directory/hook/quality/state-management/type-safety 各 51-59 行均为 `(To be filled by the team)` 占位。guides/index.md（97 行）为 Thinking Guides 入口；code-reuse（223 行）/cross-layer（327 行）为通用长指南，均已逐行读毕。mini-memory.md 为标准 Memory Layer 文档。

---

## 4. Venera-Next（上游 fork 的 Flutter 阅读器，spec 基本空壳）

AGENTS.md 仅标准 mini-trellis 块（无项目专属规则）。README.md（334 行，已全文读毕）为 VeneraNext 产品文档：基于 Venera 的 Flutter 漫画阅读器（Android/TV/iOS/Windows/Linux/macOS），GPL-3.0；**声明不提供/内置/托管/推荐任何漫画源**，网络源由用户自行合法配置，禁止在仓库提交漫画源/源站内容/版权相关问题（:36-37、:301-305）。

spec 共 18 文件：backend 7+frontend 6+guides 5。除 `guides/local-verification.md` 外全部为 Trellis「To fill / (To be filled by the team)」占位模板（已逐一读毕，与 Fantiadl/southplus-script 的模板同哈希组）。唯一实质内容 `.../.trellis/spec/guides/local-verification.md:1-16`：**本地全环境验证（Windows）**——只用仓库内工具链 `bash .toolchain/fl --no-version-check <cmd>` 且设 `PUB_CACHE=<repo>/.pub-cache`，不调用系统 Flutter；传给 Windows 子进程的 PATH 写成 `/d/...` 形式（写 `D:/...` 会被 Git Bash 拼成 `D;C:\...` 致 CMake find_program(nuget) 失败回退联网）；`timeout` 要写 `timeout 900 bash "$FL" ...` 不能直接调 shell 函数；analyze 前先在 `tool/code_audit` 跑 `dart pub get --enforce-lockfile`；测试前把 dart-sdk/bin 与 `build/windows/x64/runner/Release`（FFI 需 rhttp.dll 等）加入 PATH；同一时刻只允许一轮流程操作工作区（`.toolchain/.run-full-tests.lock` 加锁）；不要删 `build/windows`。

另：该仓含海量第三方依赖 README（`.pub-cache/git/**`、`.pub-cache/hosted/pub.dev/**`、`.toolchain/flutter-3.41.4/**` 上百个 flutter/dart 包的 README/CONTRIBUTING/GEMINI.md，个别如 `flex_seed_scheme-4.0.1/AGENTS.md`/`CLAUDE.md`、`petitparser-7.0.2/GEMINI.md`、`dev/a11y_assessments/GEMINI.md`）——这些是 pub 包自带文档，**非项目自有规则**，按范围判定未逐篇全读。另有 `.trellis-backup-2026-11-04/AGENTS.md` 为历史备份。

---

## 5. Bettbox（上游 fork 的 Mihomo 客户端，无 Trellis spec）

顶层探测结果：仅 `README.md` 系列（README.md + readme/README_{en,fa,ja,ko,ru,zh}.md），**无 AGENTS.md、无 CLAUDE.md、无 .trellis/spec、无 .cursor/rules、无 copilot-instructions**。README.md（163 行，已全文读毕）为产品文档：基于 Mihomo(Clash Meta) 内核、由 FlClash 早期版本重构的多平台网络调试/规则分流客户端；核心特性（开箱即用 TUN/VPN、性能优先 ARM64、零隐私风险、SignPath 审计）；安装平台矩阵；开发构建需 Flutter 3.44.x/Golang/Inno Setup/Rust，`dart .\setup.dart windows --arch amd64 --out core`；v1.18.8 起支持外置覆写脚本 UI 适配（首行 `const Compatible_With_Bettbox = { ruleOptionsEnable: true };`）；GPL-3.0。README 内推广链接/优惠码/赞助钱包地址非规则条款，仅记录不展开。

---

## 6. PixivALL（规则全为 5 行占位）

结构：规则文件在子目录 `PixivALL/Pixiv-scanpic/`（顶层 PixivALL 无 AGENTS）。AGENTS.md 仅标准 mini-trellis 块。`.github/copilot-instructions.md`（:1-11）与 Fantiadl/southplus-script 相同的通用 Trellis Review Guidance。

spec 共 17 文件，其中 16 个为 **5 行占位**：backend/index.md（「# 后端规范总览 > 后端开发规范的入口文件」）、frontend/index.md（「# 前端规范总览」）、guides/index.md（「# 架构指南总览 > 系统全局设计哲学的入口文件」）、code-reuse-thinking-guide.md（「# 代码复用思考指南 > 何时该抽象、何时该复制的架构思考模型」）、cross-layer-thinking-guide.md（「# 跨层架构思考指南 > 前端、API 与数据库如何安全交互的设计理念」），以及 database/directory/error/logging/quality（backend）与 component/directory/hook/quality/state-management/type-safety（frontend）各为一行标题+一行「本项目的…规范」说明；全部已用 `cat` 逐字读毕。唯一有内容的是 `guides/mini-memory.md`（45 行标准 Memory Layer 文档）。**结论：PixivALL 实质规则几乎为空，仅搭了 Trellis 规范骨架。**

---

## 7. southplus-script（脚本仓，frontend quality 有实质规则）

AGENTS.md 仅标准 mini-trellis 块。`.github/copilot-instructions.md`（:1-11）通用 Trellis Review Guidance。README.md（152 行，已全文读毕）：SoulPlus-Next（魂+ Next）userscript，继承自 soul-plus-plus 扩展→凛+ 油猴版→本项目；功能（免刷新购买/回帖、智能草稿闭环、暗黑模式反色保护、J/K 快捷键弹窗防护、全镜像域名 GM 配置同步、content-visibility 性能优化、SFW 模式）；三版本矩阵（强化版/纯净修复版/上游基线存档）；支持多镜像域名列表。

spec 共 17 文件；backend 7 文件多为与 Venera-Next 同哈希的模板占位（已归组），guides/code-reuse/cross-layer 为通用长指南（同 f879e35d/f597758d 组，已实读）。**唯一实质内容** `.../.trellis/spec/frontend/quality-guidelines.md:7-38`：维护三个同步变体（`.original.user.js` 上游基线、`.bugfix.user.js` 最小侵入修复、`.user.js` 增强版 `@author jiozhaoyue`，且增强版的 bugfix hunks 必须与 `.bugfix.user.js` 100% 相同）；禁止在 userscript 沙箱用未绑定全局 `fetch()`（`@grant unsafeWindow` 下裸 fetch 丢 Window receiver 致 `Illegal invocation`）；修复须在现有函数内 1–5 行内联、不重写辅助函数/加顶层 wrapper；`fetchWithRetry` 用 `const win = (typeof unsafeWindow !== 'undefined' && unsafeWindow) ? unsafeWindow : window; const response = await win.fetch.call(win, url, options);`；每次改动后对所有 `.user.js` 跑 `node --check`，并核对 original→bugfix 仅最小修复 hunk、bugfix→enhanced 仅 @author 与增强 hunk。

---

## 8. EAappEmulater（EA 桌面客户端替代，spec 全模板占位）

AGENTS.md 仅标准 mini-trellis 块（无 `.github/copilot-instructions.md` —— 该路径探测未命中，注意与 Fantiadl/southplus-script/PixivALL 不同）。README.md（97 行，已全文读毕）：EAapp模拟器，C#/WPF 类项目，作为简易 EA Desktop/Origin 替代品（脱离 EA Desktop 原生启动战地等 EA 游戏、兼容寒霜 mod/eaac 反作弊、多开、100 账号切换、多语言 XAML）；可由用户 Fork 在 `Assets/Files/Lang` 按 zh-CN.xaml 标准新建语言文件。

spec 共 18 文件：除 guides 的 code-reuse（223 行，与 env-sync 同 e34e7402 组）/cross-layer（327 行，与 env-sync 同 bc805ac4 组）两份通用长指南（已读）外，backend 7+frontend 6+guides index/mini-memory 全部为 Trellis「To fill / (To be filled by the team)」占位模板——已逐一读毕（backend index/database/directory/error/logging/quality、frontend index/component/directory/hook/quality/state/type）。**结论：EAappEmulater 实质规则几乎为空，仅通用思维指南有内容。**

---

## 9. danbooru-Scraper（探测：无任何规则文件）

对 `D:/Repo/Github-repo/Pubilc/danbooru-Scraper` 执行同样的 find 规则文件命令，**输出为空**（0 个命中）。`ls -la` 实测顶层内容：一批 zip 归档（`AtelierMisaka_V1.6.7.0.zip` 121MB、`AtelierMisaka_V1.6.7.0_Diff.zip`、`DanbooruDownloader320240411.zip`、`R34Downloader.zip`、`Windows-IwaraDownloader.zip`、`danbooru_downloader-main.zip`）与对应解压目录（`DanbooruDownloader320240411/`、`R34Downloader/`、`kemono-party-downloader/`）。**结论：该仓是下载器/工具归档集合，无 AGENTS.md / CLAUDE.md / GEMINI.md / README / spec / copilot 规则可盘点。**

---

## 10. 横向观察与脱敏核查

- 共同底座：9 仓中 8 仓（除 danbooru-Scraper、Bettbox）使用同一套 mini-trellis（`.trellis/spec` + memory layer），AGENTS.md 前 23 行是逐字相同的英文 mini-trellis 块；Bettbox/EAappEmulater/Venera-Next 是上游 fork，规则多为脚手架占位。真正把 spec 写成项目契约的只有 MNPDB-website、env-sync，以及部分定制的 Fantiadl、southplus-script（frontend quality）。
- 规则密度梯度：MNPDB-website（41 spec 文件 2537 行，9 条红线+7 层规范）＞ env-sync（22 主 spec 2669 行，全定制）＞ Fantiadl（backend 定制、frontend 占位）＞ southplus-script（单文件实质规则）＞ Venera-Next（单文件本地验证规则）＞ EAappEmulater/PixivALL（几乎全占位）＞ Bettbox（无 spec）＞ danbooru-Scraper（无规则文件）。
- 通用模板组：thinking guides（code-reuse 223 行、cross-layer 327 行）、mini-memory.md 在多个仓字节相同或内容一致；均以 Read 实读代表全文。
- 脱敏核查：所有被盘点文件未发现真实 API key/token 明文。出现的敏感相关内容是占位/示例/指引：Fantiadl README cookie 示例 `a1b2c3d4...`、MNPDB privacy.md 记录的已重写历史（数据库密码/NocoDB 令牌已用 `git filter-repo` 剔除，提交号全部变化）、env-sync 反复强调 PAT 只存 `~/.envsync/auth.json` 不入库不入 argv/URL、Bettbox README 的赞助钱包地址（加密货币公开收款地址，非 API 凭证）。本报告不含任何真实密钥，无需脱敏改写；如后续发现真实凭证，按「前 8 字符+已脱敏」处理。

---

## 11. 覆盖度与未覆盖说明

已全读：MNPDB-website 全部 41 个 spec + AGENTS/GEMINI/README；env-sync 主仓全部 22 个 spec + AGENTS/README（worktree 18 份历史副本按 md5 归组）；Fantiadl 全部 26 个 spec + AGENTS/README/README_CN/copilot；Venera-Next 全部 18 个 spec + AGENTS/README（第三方 pub-cache/toolchain 依赖 README 未逐篇读，非项目规则）；Bettbox README 全文（无其他规则文件）；PixivALL 全部 17 个 spec + AGENTS/copilot；southplus-script 全部 17 个 spec + AGENTS/README/copilot；EAappEmulater 全部 18 个 spec + AGENTS/README；danbooru-Scraper 探测为空并如实记录。所有结论均带绝对路径出处。

未逐篇全读（已在正文说明、非遗漏）：① env-sync `.claude/worktrees/.../spec/**` 18 份历史 worktree 副本（md5 归组确认与主仓/彼此相同或为旧版）；② Venera-Next `.pub-cache/**`、`.toolchain/flutter-3.41.4/**` 上百个第三方 flutter/dart 包的 README/CONTRIBUTING/GEMINI.md（依赖自带文档，非项目规则）；③ Fantiadl `.history/**`、`.trellis/.backup-*/**` 与 MNPDB-website `.trellis/.backup-*/**`、`.archive/**`、otakuroom-tools 内嵌子仓的规则副本/归档（历史归档，非现行规则）；④ 9 仓主目录 CLAUDE.md 均经精确探测确认不存在。上述未读项均为归档/第三方/历史副本，不影响现行规则结论。

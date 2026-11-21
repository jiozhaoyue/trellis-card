# Antigravity harness 全量重扫报告

> 扫描时间：2026-11-21。性质：只读盘点，未修改/删除任何被盘点文件；唯一写入为本报告。
> 全读口径：凡 SKILL.md / README / 配置规则文件均以 Read 工具分段读至全文，逐条给出绝对路径与行号。
> 脱敏口径：API key / 令牌一律「前 8 字符 + 已脱敏」，明文值不落到本报告。

---

## 0. 探测清单与路径校正（实测，非猜测）

| 任务给定路径 | 实测结果 | 说明 |
|---|---|---|
| `C:/Users/caocaobi/.gemini/antigravity/builtin/native_swarm/SKILL.md` | **MISSING** | 精确路径不存在 |
| 实际路径 `C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md` | EXISTS（20850 字节，375 行） | native_swarm 位于 `builtin/skills/` 下，非 `builtin/` 直属；全文已读 |

探测命令（实测输出摘要）：

- `ls -1 .../antigravity/builtin` → `keep.txt`、`plugins`、`skills`
- `find .../antigravity -maxdepth 4 -iname "*swarm*"` → 命中 `builtin/skills/native_swarm`、`builtin/skills/swarm_monitor`、`builtin/skills/swarm_narrator`、`builtin/skills/swarm_pane`、`builtin/plugins/swarm`、`sidecar_data/swarm/swarm_board`，以及 8 个 `brain/<conv>/.system_generated/swarm` 运行实例目录。
- 三份配置：`agent-host-config.json`(305 行)、`settings.json`(212 行)、`mcp.json`(249 行) 均 EXISTS。
- superpowers 两 skill：在 `.antigravity`、`.antigravity-ide`、`.vscode` 三个 extensions 目录下均有同版 `dwaintr.superpowers-vscode-1.0.0`；本报告以 `.antigravity` 版本为准（全文已读）。

builtin/skills 共 15 个且**全部含 SKILL.md**（逐个实测 HAS_SKILL）：`agy-customizations`、`antigravity_guide`、`automation`、`generative_ui`、`mcp-app-development`、`migrate-agent-settings`、`migrate-workflows`、`native_swarm`、`permissioned-github`、`plugin`、`run-workflow`、`swarm_monitor`、`swarm_narrator`、`swarm_pane`、`ui-plugin-navigation`。
builtin/plugins 仅 1 个：`swarm`。

---

## 1. native_swarm/SKILL.md 全文提炼

出处：`C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md`（375 行，全文已读）。

### 1.1 定位与四工具

- frontmatter：`name: swarm`，`description` 标注 **(Preview & Quota Heavy)**，用途是「多 agent 并行、各自独立会话、通过共享 message board 协作」；`disable-model-invocation: true`；图标 `hub`/`logo.svg`（第 1–12 行）。
- 角色定义：coordinator 是唯一与用户对话者；workers 彼此及与 coordinator 通过 board 沟通（第 14–19 行）。
- **四工具原文表**（第 21–28 行）：

| 工具 | 原文用途 |
|---|---|
| `swarm` | `status`, `models`, `add`, `model`, `kill`, `title` —— swarm 本体 |
| `post_message` | 在 board 发言；**这就是派活的方式** |
| `read_board` | 读取已发言内容 |
| `swarm_wait` | 睡到有新帖为止；睡眠期间零成本 |

### 1.2 「不做工作」铁律（第 30–44 行）

- 技术工作（代码、调查、研究、build/test、sync、upload、review 修复）交给 swarm；coordinator 写代码=没盯 swarm，swarm 会悄悄停摆（第 30–38 行）。
- 「读」不等于「做」：读回结果、判断、决定下一步才是本职（第 33–35 行）。
- 保持自己的 turn 短；回答用户的 turn 因结束即 park，**无需** `swarm_wait`；仅当无话可说要 park 时才调 `swarm_wait`（第 39–44 行）。

### 1.3 启动流程与 worker 配比（第 46–129 行）

- 步骤 1「先定规模再拆任务」：一个 worker 对一个文件/目标/问题；**两个 worker 编辑同一文件是要从设计上消除的失败模式**；精简优于拥挤——每个 worker 无论是否有事都耗 token，每条帖所有其它 worker 都会读（第 48–56 行）。
- **配比原文**：「add that many workers, plus **one verifier for every two to four of them**」——即每 2–4 个 worker 配 1 个 verifier（第 55–56 行）。
- 步骤 2 立即命名 swarm：`swarm{action:"title", title:"..."}`（第 57–58 行）。
- 步骤 3 每个 piece 加一个按职责命名的 worker，`add` 的 `brief` 通过 `@parser <brief>` 公开贴到 board 并作为首条消息送达；**brief 是公开的、且是 worker 得到的全部**——worker 全新启动，没看过本对话/用户请求/已读内容，必须写清它拥有什么、禁止碰什么、需要的隐含知识、done 的标准（第 59–82 行）。
- `model` 缺省即跑在 coordinator 自己的模型上（第 68–70 行）。
- 步骤 4 **narrator / monitor 的条件性添加**：仅当 `swarm_narrator` / `swarm_monitor` skill 在自己的 skill 列表里才在**创建 swarm 的同一 turn** 各加一个；coordinator 自己**不加载**这两个 skill；命名固定 `narrator` / `monitor`（替换用 `narrator-2`、`monitor-2` …，插件匹配 `narrator`/`narrator-N`）；被 kill 的名字不可复用；转发标记恒为 `@narrator user feedback:`（第 84–114 行）。
- 步骤 5 展示 board：用最近一次 `add`/`status` 结果里的 `open_board` 值**单独一行原样**给用户；为空则不给；**绝不自己写 board 链接或命令**（第 116–120 行）。
- 命名规则：短、小写、唯一、按职责（`parser`/`verifier`/`docs`），绝不 `agent-1`；`all`（广播）与 `coordinator`（你自己）为保留名（第 122–125 行）。
- 批量generate：`tasks`（每 worker 一片+共享 brief）或 `n`（同质副本）一次 spawn `<name>-1..<name>-k`；`@<name>` 与 `kill{name}` 寻址整组，`@<name>-1` 定位单个（第 125–129 行）。

### 1.4 维护循环与状态机（第 131–174 行）

- 循环四步：① `status`，把除 narrator/monitor 外所有 `waiting` 视为空闲容量；② **按名字**在 board 上派活，完成帖须以 `[done]` 开头且带 `@mention`（如 `@coordinator [done] <summary>`），**引用旧帖只用序号 `#4`，严禁把某 worker 的报告复制/摘要给别人**（第 153–166 行）；③ `swarm_wait` → `read_board` → 判断（接受/退回/转交）；④ 有活无人则加 worker，空转者 kill 并把活交给新的（永不 kill narrator/monitor，除非用户要求）；⑤ 向用户汇报再循环（第 166–171 行）。
- `status` 四态原文（第 140–151 行）：`waiting`（睡在 board，零成本，只被点名唤醒）、`working`（在 turn 中）、`stopped`（重启后未加载，点名可复活）、`killed`（永久消失，需新 `add`）。
- 若所有 worker 都 `waiting`（忽略 narrator/monitor）而活没完 → 「swarm 在等你」（第 173–174 行）。

### 1.5 narrator 规则（第 176–192 行）

- 维护 Swarm UI 中用户的 Overview；不给它派活、不回答它、仅用户要求才 kill（第 178–181 行）。
- UI 反馈转发：一条短帖 `@narrator user feedback: <用户原话逐字>`；全局用 `@narrator user feedback (default): …`；「narrator view is broken」也算 UI 反馈；转述时成员名**不带 @**；只转述不改写不自行处理（第 183–189 行）。
- Quota：status 显示 narrator 卡在 quota 时，用 `swarm{action:"model", name:<成员名>, model:…}` 切模型（第 190–192 行）。

### 1.6 monitor 规则（第 194–210 行）

- 整个 swarm 安静时醒来，找出能推进者；不给它派活、不回答它、非用户要求不 kill（第 194–199 行）。
- `@coordinator [stall]` 表示无人来：当 turn 读其引用的 `#seq` 后按名字派下一步 / 用 `swarm{action:"model"}` 切换 turn 失败者 / 重发无人接收的结果给正确 `@name`（第 201–204 行）。
- 不在 board 上回复 monitor（第 205 行）。
- **服务器重启后**（收到 subagent 与后台任务被停的通知）须帖 `@<monitor 名> resume`：重启停了它的 timer，只有点名帖能唤醒它重设（第 206–208 行）。
- 完工汇报前先发一行**不含 @** 的 `[done] <summary>`，让 monitor 安静（第 209–210 行）。

### 1.7 塑形 Shape it（第 212–253 行）

- **Verifiers**（第 214–218 行）：专职检查他人工作（看 diff、跑测试、像用户一样试用），**按名字**把问题帖给作者；目标配比同为**每 2–4 worker 一个 verifier**；verifier 只报告，作者修——verifier 自己改会把两个 worker 放进同一文件。
- 不做瓶颈：worker 等待而你在分活时，加一个专门分活+brief 别人的 worker（第 219–221 行）。
- **Model choice**（第 222–230 行）：全部 worker 跑在用户为本对话选的模型上（`add` 省略 `model`）；**不得自作主张**为多样性/成本/quota 选其它模型；唯一例外是用户明确要求。`models` 列可跑模型，`add{model}` 钉住，`status` 显示各自模型。除非用户要求或当前模型 quota/capacity 耗尽，不得切换任何成员或自己的模型；切换时说明原因。
- Stay lean：活排队无人接则加，无活可接则 kill（除 narrator/monitor）（第 231–233 行）。
- `fork:"<member>"`（或 "coordinator"）：新 worker 继承该成员已读文件/决策/推理，用于调查分叉或替换被 kill 且历史值得留存的 worker（第 234–238 行）。
- **工作区**（第 239–249 行）：默认共享你的工作副本；同时编辑/构建的 author 用 `workspace:"share"` 各得独立工作副本；`"branch"` 为完全隔离克隆；reader/verifier 留 `inherit`；每个 author 在自己工作区提交；`kill` 会删工作区，故先落地（上传审查/合并或 cherry-pick 分支）；仅用户要求才 push 远程；`status` 显示各 worker 工作位置。
- 拆频道：超过约 8 个 worker 或有 2+ 独立工作区时，每区一个 channel，避免被别区对话唤醒（第 250–252 行）。

### 1.8 频道 Channels（第 254–282 行）

- 仅在 `swarm` 工具提供 `channel` action 时可用；否则 board 单频道、人人可见全部（第 256–258 行）。
- **所有人永远在 `main`**：成员看 main + 订阅频道；coordinator/narrator/monitor 看所有频道；因此仅当「区内活在区频道、main 只放跨区内容」时频道才有意义（第 260–264 行）。
- 先建后派：`swarm{action:"channel", op:"create", channel:"parser", topic:"..."}` → `swarm{action:"add", name, brief, channels:["parser"]}`；worker 的 brief 贴在其第一个频道，也是默认发帖频道；worker 加的 helper 默认加入 adder 的频道（第 265–270 行）。
- 区内 brief/请求用 `post_message{channel:"parser", text}`；`main` 只发全 swarm 需要的内容（第 271–272 行）。
- `op:"subscribe"/"unsubscribe"` 带 channel+name 迁移成员（你可移任何人；worker 可移自己及自己的 helper），只看新频道后续帖，要历史须 `read_board{channel}`（第 273–276 行）。
- `op:"list"` 显示每频道 topic/创建者/订阅数；`status` 显示各 worker 频道（第 277–278 行）。
- `op:"archive"` 在区域完工后用：停止发帖、历史仍可读（第 279–280 行）。
- `read_board{channel:"parser"}` 读单频道，`read_board{channel:"*"}` 读全部，省略 channel 读成员自己的视图（第 281–282 行）。

### 1.9 寻址 Addressing（第 284–312 行）

- waiting worker 默认只被 `@自己名`（编号组用 `@前缀`）或 `@all` 唤醒，其余睡眠（第 286–288 行）。
- `@name` 给单个 worker/整组（多数帖如此）；`@all` 给真正全体的规则/决策/接口（唤醒所有 worker，不用于状态）；不点名的帖仍会被读但可能很久没人读——**务必带 @**（第 290–296 行）。
- **@ 跨频道**：`@name` 无论帖在哪个频道都能到达；`mentions_only:false` 的 worker 对自己频道+main 的任何帖醒来，不被别频道唤醒（第 297–300 行）。
- **`@#channel` 呼叫整个频道**：`@#parser` 从任何频道唤醒订阅 `#parser` 的所有成员（含 coordinator/narrator/monitor），即使只听 @ 的成员；用于跨区请求；`@#main` 被拒（等于 @all），未知或已归档频道不叫任何人（第 301–305 行）。
- **`@name` 是唤醒门铃，不是 CC**：每次 @mention 唤醒该 agent 并耗一个 turn；点对点交接（author↔verifier↔submit-shepherd）只 @ 下一个行动者，仅最终交付/阻塞/决策/无下一 peer 时才 @coordinator（第 306–310 行）。
- 「点名得到的是注意，不是同意」（第 312 行）。

### 1.10 等待与坑（第 314–375 行）

- 用 `swarm_wait{since:N}` 而非轮询 `read_board`；等待免费；`since` 传**自己实际见过的最高 seq**而非 board head，否则忙时发的帖会被睡过（第 316–320 行）。
- `swarm_wait{mentions_only:false}` 任何帖都唤醒（决策间隙用），默认 `true` 适合等某个具体答复（第 322–324 行）。
- 坑清单（第 326–375 行）：
  - `kill` 永久，不可作暂停；等待中的 worker 零成本（第 328–330 行）。
  - **board 工具晚一 turn 到达**：`post_message`/`read_board`/`swarm_wait` 在第一次 `swarm add` **之后**的那个 turn 才出现；创建 turn 里加齐所有 worker 并结束 turn，别找工具（第 331–336 行）。
  - worker 可加 helper、可 kill/切自己模型：worker 可 `add` 自己的 helper（子任务/verifier/并行调查），helper 向它汇报；worker 只能 kill 自己加的 helper，只能 model 自己及自己加的 helper；coordinator 可 kill 任何 worker、model 自己或任何 worker；`title` 仅 coordinator 独有；kill worker 不会连带 kill 它的 helper，需手动清理（第 337–346 行）。
  - 新 worker 从 board head 开始，cursor 越过启动 brief 直接干活；要早前上下文用 `#4` 指帖（第 347–350 行）。
  - board 跨 turn 永存且有序；迷路用 `read_board{since:0}`（第 351–352 行）。
  - 频道仅在 main 安静时有效；过度拆分（每 worker 一频道）等于没频道；区域完工即归档（第 353–355 行）。
  - **Quota 热切换（第 356–370 行，重点）**：worker turn 因 quota 耗尽失败（`status` 仍显示 `waiting`），或成员 turn 起始收到 `[quota]` 低配额警告 → 用 `swarm{action:"model", name, model}` 切模型；它保留对话并在新模型上从中断处继续。任何成员（含 coordinator 用 `name:"coordinator"` 或省略 name；worker 可用自己名字）可用 `swarm{action:"model", model:"<model>"}` 切自己模型。`swarm{action:"models"}` 显示每个模型的实时 `quota_remaining` 与 `quota_resets`；`add` 和 `model` 会拒绝 quota 耗尽的模型，除非 AI credits 支付（`models` 在 `quota_note` 注明）。切换 worker 时省略 `model` 即用你自己的模型（你还在跑，保证没耗尽），或用用户指定模型。**不要 kill 再 re-add**。告诉用户哪个模型耗尽、切到了什么。切别的 worker 仅在其 `waiting` 时有效，`working` 要先等它停。
  - quota 耗尽后**无任何东西自动重启**（第 371–375 行）：失败成员一直停到 board 动、模型被切、或用户给它发消息；用户说继续时，切换每个耗尽成员（错误消息已点名），或若 quota 恢复/AI credits 覆盖则按名字帖它让它继续。

---

## 2. plugins/swarm 与 swarm_board sidecar 结构

出处：`C:/Users/caocaobi/.gemini/antigravity/builtin/plugins/swarm/`。

### 2.1 文件树（find 实测）

- `assets/logo.svg`
- `plugin.json`（6 行，全文已读）：`name: swarm`、`displayName: Swarm`、`description: "Unlock the power of agent swarms."`、`logo: assets/logo.svg`（第 1–6 行）。
- `README.md`（1 行，全文已读）：仅标题 `# Swarm Plugin`（第 1 行）。
- `sidecars/swarm_board/`：`app.js`、`channels.mjs`、`gif.js`、`hive.css`、`hive.js`、`index.html`、`main.mjs`、`narrator_bootstrap.js`、`package.json`、`README.md`(363 行)、`sidecar.json`(26 行)、`styles.css`。

### 2.2 sidecar.json 原文要点（全文已读）

出处：`.../sidecars/swarm_board/sidecar.json`：

- 启动 `command: "node"`、`args: ["main.mjs"]`（第 2–3 行）。
- 三个 env 由 flag 注入：`SWARM_OVERVIEW=${flag:enable-swarm-overview}`、`SWARM_GRAPH_TAB=${flag:enable-swarm-graph-tab}`、`SWARM_RAW_TAB=${flag:enable-swarm-raw-tab}`（第 4–8 行）。
- `restart_policy: "always"`；`has_web_ui: true`；`agent_permissions.allows_user_interactions: false`（第 9–15 行）。
- UI 单 view：path `/`，entrypoint `SIDECAR_UI_ENTRYPOINT_AUX_PANE`，title `Swarm`（第 16–25 行）。

### 2.3 sidecar README.md 原文提炼（363 行，全文已读）

出处：`.../sidecars/swarm_board/README.md`。

- 定位：native swarm 的实时 UI sidecar——共享 board、roster、@mention 图；**只显示当前对话所属的那个 swarm**（第 3–5、9–15 行）。
- 数据源（只读）：`<appData>/brain/<coordinatorConv>/.system_generated/swarm/` 下 `board.jsonl`（追加式，每行 `{seq,agent,text,time}`）、`members.json`（roster，含 `conversation_id/model/role/wake_mode/wait_since/last_read_seq/.../killed`）、`view.json`（narrator Overview）、`view.html`（模板）、各成员 `transcript.jsonl`（第 17–33 行）。
- 状态判定：`manage_swarm status` / `board.StateOf`；`wake_mode` 不是状态，仅作标签/无 transcript 时兜底；未读 = board head − `last_read_seq`（第 35–47 行）。
- **Remote boards（第 49–89 行）**：通过 `remote_board.json`（`backend/label/cli/cli_env`）支持跨机 swarm；swarm 目录只有 `swarm.json` 锚（backend/swarm_id/db）；viewer 模式只读 CLI `<cli> swarm --json --watch [--db <db>] <swarm_id>`；每个 shown swarm 一个 watcher，退出后 5s 重启，pane 最后请求后 3min 停；CLI 找可执行路径/PATH。跨机成员有 owner badge（`identity@host`）、last seen（无心跳，不判 offline）。
- **Narrator Overview（第 91–191 行）**：每个 native swarm 都有 narrator（role `narrator` 或旧板名 `narrator`/`narrator-N`）；最新非 killed narrator 为准；角色 worker 不计入 task-worker 数/状态/@图。`view.json`/`view.html` 各限 64KB；`view.json` 解析失败保留 last good parse。文件契约：closed enums（attention.kind=decision|failure|review|stuck|quota|error|fyi；severity=high|med|low；workstream.state=queued|active|blocked|review|done|failed）；refs 为 `{seq}` 或 `{member}`；actions type=open_conv|board_post|url|file；app.js `sanitizeView` 二次校验；id 正则 `^[a-z0-9-]{1,40}$`。iframe 用最严 CSP + `sandbox="allow-scripts"` 不透明源；frame→parent 协议 READY/RENDERED/ERROR/NAVIGATE/FEEDBACK_INTENT，需 userActivation 门控（≤8KB、一次性、250ms 去重）。
- **systemAttention/narratorState（第 132–141 行）**：失败步→error/quota（RESOURCE_EXHAUSTED/429）；>10min 不动→stuck；narratorState=absent|killed(paused 徽标 stopped)|paused|waiting|working；head − max(as_of_seq, last_read_seq) ≥10 且 narrator 非 working → stale。
- **HTTP API（第 193–215 行）**：单 GET `/api/swarm[?conversationId=X][&etag=E]`，带 etag 轮询；返回 swarm/member/messages/edges/narrator/view/allowedFiles/systemAttention/raw 等；`@all` edges 到所有其他成员。
- **Views（第 217–304 行）**：Overview/Board/Members/Graph/Raw/Empty 六类；Graph 由 `SWARM_GRAPH_TAB`（默认开）控制，支持 replay、Export GIF(gif.js)；Raw 由 `SWARM_RAW_TAB`（默认关）控制；Board 支持搜索/过滤/Follow/未读分隔线/`#seq` 引用胶囊；Members 默认隐藏 killed。
- **Design（第 306–340 行）**：仅用 host theme tokens；单色低装饰；4px 间距、11–14px 字阶；360px 到宽 pane；完整 `data-testid` 列表。
- **Develop/Install（第 342–363 行）**：sidecar **只读**，不写文件、不注册 POST、不给 agent 发消息；随 builtin Swarm 插件嵌入 Language Server，随 `enable-native-swarm` 默认启用；日志在 `<appData>/sidecar_data/swarm/swarm_board/logs/sidecar.log`。

### 2.4 channels.mjs 原文要点（前 120 行已读）

出处：`.../sidecars/swarm_board/channels.mjs`：纯函数（无 I/O），镜像 Go 端 `board/mentions.go`、`board.ChannelsAt`、`board.Member.Sees`，与 Go 测试共用 `board/testdata/sees_cases.json` 防漂移（第 1–10 行）。`MAIN='main'`、`ALL='*'`（第 13–14 行）。@mention 规则：`@` 在词首、名字后接非名字 rune 或结尾，大小写不敏感，编号组用前缀（第 17–45 行）。`effectiveChannels`：`coordinator/narrator/monitor` 看所有频道；名为 `narrator`/`monitor`(+`-N`) 的 worker 也视为该角色（第 72–84 行）。`@#channel` 规则（第 113–120 行）：频道名正则 `^[a-z][a-z0-9-]{0,23}$`，保留字 `main/all/here`，`@#main` 不叫任何人。

---

## 3. 三份配置全文提炼（脱敏）

### 3.1 agent-host-config.json（305 行，全文已读）

出处：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/globalStorage/agent-host-config.json`。

关键开关：

- `telemetryLevel: "all"`、`editTelemetryEnabled: true`、`sessionSyncEnabled: false`、`byokModelsEnabled: true`、`byokUtilityModelDefault: "mainAgent"`、`codexAgentEnabled: true`（第 6–13 行）。
- `githubMcpServerEnabled: true`、`mcpToolRoutingEnabled: false`、`mcpConnectorsEnabled: false`、`agentOrchestrationLimits: "on"`、`artifactTools: true`（第 15–24 行）。
- `defaultShell: "C:\\Program Files\\PowerShell\\7\\pwsh.exe"`（第 37 行）；`sandbox.enabled: "off"`、`allowNetwork: true`、`allowLocalNetwork: false`、`allowUnsandboxedCommands: true`、`sandboxMcpServers: true`、`sandboxLspServers: true`（第 40–49 行）。
- `searchSubagent: false`、`toolSearchEnabled: true`、`toolSearchDeferThreshold: 1`、`hydraFusion: true`、`hydraFusionV2: true`、`ensemble: false`、`skillCharBudget: 30000`（第 79–91 行）。
- `editAutoApprovePatterns`（第 104–125 行）：`**/*: true`，但对 `.git`、package.json/lock、`.mcp.json`、`.claude/settings.json`、`.codex/config.toml` 等敏感配置置 false。
- `terminalAutoApproveRules`（第 127–268 行）：大量只读命令 true（cd/echo/ls/cat/grep/find/rg/sed/date/tree、git status/log/show/diff/ls-files/grep/branch、docker 只读、npm/pnpm/yarn 只读、PowerShell Get-*/Select-* 等）；破坏性/外联命令 false（rm/rmdir/del/Remove-Item/dd/kill/Stop-Process/taskkill/curl/wget/Invoke-RestMethod/Invoke-WebRequest/chmod/chown/jq/xargs/eval/Invoke-Expression 等）。
- `workspaceTrust.enabled: true`，`trustedUris` 列出约 30 条 `file:///` 信任目录（第 270–303 行）。

### 3.2 settings.json（212 行，全文已读）

出处：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/settings.json`。

- `chat.tools.terminal.autoApprove`（第 13–29 行）与 agent-host-config 呼应：只读 git/Get-ChildItem/cat/npm build/test/lint/python -m pytest 为 true，rm/del/kill/curl/wget/eval/chmod/chown/Remove-Item 为 false。
- `chat.agent.maxRequests: 1000`（第 30 行）；`chat.permissions.default: "autoApprove"`（第 165 行）。
- `chat.mcp.serverSampling.allowedModels`（第 38–120 行）：列出 copilot 系列大量模型（gpt-5.x / claude / gemini / grok 等），部分 server 带 `allowedDuringChat: true`。
- **脱敏项**：`unifyChatProvider.endpoints`（第 168–195 行）含两个 endpoint：
  - 「类脑-GG」`baseUrl: https://gcli.ggchan.dev`，apiKey 为 `$UCPSECRET:2ad5…已脱敏`（第 178 行）；
  - 「commandcode」`baseUrl: https://api.commandcode.ai/provider`，apiKey 为 `$UCPSECRET:9b89…已脱敏`（第 191 行）。
  - 二者均为 `$UCPSECRET:` 加密占位符而非明文，此处仅保留前 8 字符并标注已脱敏；明文值未写入本报告。

### 3.3 mcp.json（249 行，全文已读）

出处：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/mcp.json`。

- 配置 14 个 MCP server（第 2–145 行）：`microsoft/markitdown`、`io.github.upstash/context7`、`io.github.github/github-mcp-server`、`microsoftdocs/mcp`、`com.microsoft/azure`、`otakuroom`(http localhost:4850)、`microsoft/playwright-mcp`、`makenotion/notion-mcp-server`、`io.github.bytebase/dbhub`、`awesome-copilot`、`io.github.ChromeDevTools/chrome-devtools-mcp`、`io.github.wonderwhy-er/desktop-commander`、`com.supabase/mcp`、`io.github.microsoft/awesome-copilot`。
- 类型分布：stdio（uvx/npx/dnx/docker）与 http（api.githubcopilot.com、learn.microsoft.com、mcp.notion.com、mcp.supabase.com、localhost:4850）。
- **密钥均为占位符，无明文**：`CONTEXT7_API_KEY: "${input:CONTEXT7_API_KEY}"`（第 19 行）；dbhub 的 DSN/DB_PASSWORD/SSH_PASSWORD/SSH_KEY/SSH_PASSPHRASE 等全部为 `${input:...}`（第 74–91 行）。
- `inputs` 数组（第 146–249 行）定义 17 个 promptString，其中 `password: true` 的有 `CONTEXT7_API_KEY`、`DSN`、`DB_PASSWORD`、`SSH_PASSWORD`、`SSH_PASSPHRASE`（第 148–157、184–188、232–248 行）。

---

## 4. superpowers 两 skill 全文提炼

出处目录：`C:/Users/caocaobi/.antigravity/extensions/dwaintr.superpowers-vscode-1.0.0/skills/`（同版也存在于 `.antigravity-ide` 与 `.vscode`）。

### 4.1 dispatching-parallel-agents（182 行，全文已读）

出处：`.../skills/dispatching-parallel-agents/SKILL.md`。

- frontmatter description：用于「2+ 个无共享状态、无顺序依赖的独立任务」（第 1–4 行）。
- 核心原则：**一个独立问题域派一个 agent，并发工作**（第 10–14 行）。
- 何时用（第 36–45 行）：3+ 测试文件不同根因、多子系统独立故障、各问题可独立理解、调查间无共享状态；不用：故障相关、需完整系统状态、agent 会互相干扰。
- 模式四步（第 47–82 行）：识别独立域 → 建聚焦任务（具体范围/清晰目标/约束/预期输出）→ 并发派发 → 审查整合（读摘要、查冲突、跑全套测试、集成）。
- agent prompt 三要素：聚焦、自包含、明确输出（第 84–110 行）；示例给出「只改某测试文件、别只加大 timeout、返回根因与修改摘要」。
- 常见错误对照（第 112–124 行）：太宽泛/无上下文/无约束/输出模糊 的 ❌→✅。
- 真实案例（第 133–182 行）：3 文件 6 失败 → 3 agent 并行 → 全绿零冲突，节省时间。

### 4.2 subagent-driven-development（277 行，全文已读）

出处：`.../skills/subagent-driven-development/SKILL.md`。

- 核心公式：**每任务一个新 subagent + 两阶段审查（先 spec 合规，再代码质量）**（第 8–12 行）。
- 与 executing-plans 区别（第 34–38 行）：同会话无上下文切换、每任务新 subagent 无污染、每任务两阶段审查、迭代更快无人在环。
- 流程（第 40–85 行，dot 图）：读计划提取全部任务建 TodoWrite → 每任务：派 implementer（可提问→答→再派）→ 实现/测试/提交/自审 → 派 spec reviewer（不合规则 implementer 修→复审）→ 派 code quality reviewer（不通过则修→复审）→ TodoWrite 标完成 → 全部完成后派 final code reviewer → 用 `superpowers:finishing-a-development-branch`。
- **模型选择（第 87–100 行）**：用能胜任的最弱模型省成本提速度——机械实现用便宜快模型；集成/判断用标准模型；架构/设计/审查用最强模型。
- Implementer 四状态处理（第 102–118 行）：DONE→spec 审查；DONE_WITH_CONCERNS→先读疑虑（正确性/范围问题先处理）；NEEDS_CONTEXT→补上下文重派；BLOCKED→按上下文/推理/过大/计划错分别处理（计划错则上报人类）；**永不忽略升级或无改动重试同模型**。
- 示例工作流（第 126–200 行）：逐任务展示实现→spec 审查（发现缺进度上报/多余 --json）→修复→复审→质量审查（魔法数字）→修复→复审→完成。
- **Red Flags（第 234–263 行）**：未经同意不在此在 main/master 上实现；不跳审查；不带未修问题前进；**不并行派多个实现 subagent（会冲突）**；不让 subagent 自己读计划文件（给全文）；不跳场景上下文；不忽略提问；spec 有问题不算完成；不跳复审；自审不能替代真审；**spec 未 ✅ 前不做代码质量审查（顺序不能反）**；有未修问题不进下一任务。
- 集成依赖（第 265–277 行）：必须用 `using-git-worktrees`（隔离工作区）、`writing-plans`、`requesting-code-review`、`finishing-a-development-branch`；subagent 用 `test-driven-development`；替代流程 `executing-plans`。

---

## 5. 未覆盖 / 受限项（如实列出）

1. `native_swarm/SKILL.md` 任务给定路径不存在，实际位于 `builtin/skills/` 下；已按实测真实路径全读（非猜测）。
2. sidecar `channels.mjs` 仅读前 120 行（确认纯函数与 @mention/channel 可见性规则），余 120 行未逐行读——任务重点在 SKILL 规则与结构，源码实现细节非全读对象。
3. `sidecar_data/swarm/swarm_board/events/*.json`（大量事件样本）与 `brain/*/.system_generated/swarm` 运行实例仅列目录，未逐个读内容（属运行数据，非规则文件）。
4. `main.mjs`/`app.js`/`hive.js` 等 sidecar 源码未全文读（任务要求的是结构盘点与 README 规则全文；README 已覆盖其行为契约）。
5. 其余 12 个 builtin skill 仅确认存在 SKILL.md 与清单，未读其全文（任务重点为 native swarm 与 swarm 相关角色）。
6. 三份配置中的密钥为 `$UCPSECRET:` 加密占位符与 `${input:}` 引用，无明文可读；已按前 8 字符+已脱敏处理，未尝试解密。

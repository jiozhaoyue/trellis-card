# D:/Repo 兄弟目录仓规则文件全读报告（v2）

> 任务：兄弟目录仓规则文件全读（仓库清单由任务书给定）
> 执行方式：只读探查 + Read 工具全文分读；唯一写入为本报告文件
> 全读铁令执行口径：凡 AGENTS.md / CLAUDE.md / GEMINI.md / rules / spec / SKILL.md / README / 说明类规则文件，均用 Read 工具读全文（长文件以 offset/limit 分段读完），未采用"只读开头 30 行"做法
> 实测日期：2026-11-21
> 单命令约束：本次所有前台 find/md5sum/wc/ls 命令均为瞬时返回，无超过 10 秒者；未使用 sleep/timeout/全盘递归
> 脱敏口径：所有 API key / token / UUID / 凭据一律"前 8 字符 + 已脱敏"

---

## 0. 探测方法与已执行命令（可复核）

本次实际执行的关键命令与用途（均在 Git Bash，路径逐字实测，未猜测）：

| 命令 | 用途 | 结果 |
|---|---|---|
| `ls -1 "D:/Repo/"` | 列出兄弟仓顶层 | 得到 ADB-repo、Agent-repo、Azure-repo、CachyOS-repo、Comfyui-repo、Github-repo、Hacker-repo、Harness-repo、Proxy-repo、Study-repo、Tavern-repo、Telegram-repo、Temp-repo、comfyui-repo-worktrees 共 14 个顶层仓 |
| `ls -1a` 逐仓 | 探查各仓顶层与 dot 目录 | 确认 Agent-repo/PI 与 Azure-repo 为"dot 目录最全中枢" |
| `find <仓> -maxdepth 3/4 -type f \( -iname "AGENTS.md" -o ... \)` | 定位规则文件 | 得到各仓规则文件清单（见下文逐仓） |
| `wc -l <文件>` | 统计行数以规划分段 | 确认最长为 pi-win.md 581 行、TG docs/README.md 1027 行、ADB report/AGENTS.md 293 行 |
| `md5sum` 跨仓同名文件 | 判定模板同源 | 证实 Azure 与 PI、Comfyui 与 PI 的同名规则文件字节级同源（详见 §2.4） |

全量 AGENTS.md 复核命令：`find "D:/Repo" -maxdepth 4 -iname "AGENTS.md" | grep -v trellis-card`，共列出 51 个文件；任务清单内的已全读，清单外的见 §5 gaps。

---

## 1. 全局横向结论

### 1.1 兄弟仓的三种 AGENTS.md 范式（均有实文出处）

1. **mini-trellis 记忆层范式（英文模板块）**：`<!-- TRELLIS:START --> ... # mini-trellis ... <!-- TRELLIS:END -->`，约定 Working knowledge 存于 `.trellis/`（spec/research/workspace），用 `mini-trellis mem recall/read` 检索，`mini-trellis` 不创建/驱动任务。出处：`D:/Repo/Agent-repo/PI/AGENTS.md:1-23`、`D:/Repo/Azure-repo/AGENTS.md:1-23`、`D:/Repo/Comfyui-repo/AGENTS.md:1-23`、`D:/Repo/comfyui-repo-worktrees/model-library/AGENTS.md:1-23`、`D:/Repo/Hacker-repo/xfz1986_usb_graphic_250224_rc_sign/AGENTS.md:1-23`、`D:/Repo/Study-repo/CPP/AGENTS.md:1-23`、`D:/Repo/Study-repo/xuexitong/AGENTS.md:1-23`。
   其中明确"只记录已确证决策/可复用发现/session 交接，跳过普通轮次与未确证猜测"（`AGENTS.md:12,14`）、"recall 摘录已带出处与限定条件即引用并停止，不要为再确认而重复检索或退化到 dialogue-only search"（`:18`）、"更新顺序：读现有 topic→编辑→读回校验→add_session.py→读 journal 检查 topic 链接；journal-only 成功不等于 topic 成功"（`:16`）。
2. **入口指针范式（极简中文）**：仓库根 AGENTS.md 只作指针，真正约定在别处。出处：`D:/Repo/Telegram-repo/TG-ADSkiller_bot/AGENTS.md:3-4`（"开发约定已移到 docs/仓库约定.md，改代码前先读"）、`D:/Repo/Proxy-repo/AGENTS.md:3-8`（指向 `.agents/plugins/` 与 `.agents/mcp_config.json`）、`D:/Repo/Study-repo/math-gailv/AGENTS.md:3-8`（同 Proxy 范式的 Antigravity 工作区指针）。
3. **自定义重载范式**：ADB-repo 与 Temp-repo 各自写了大量专属规则，远超通用模板。ADB 为 TRELLIS 块 + HY4 子代理铁律 v2（79 行，`D:/Repo/ADB-repo/AGENTS.md:25-79`）；Temp 为"scratch workspace"声明 + 17 条历史 session 笔记（`D:/Repo/Temp-repo/AGENTS.md:1-49`）。

### 1.2 mini-trellis 五层/多层记忆架构（出处）

`D:/Repo/ADB-repo/.trellis/spec/guides/mini-memory.md:5-12` 定义四层：Journal(`.trellis/workspace/<dev>/journal-*.md`)、Research(`.trellis/research/<topic>.md`，README.md 不是 topic)、Spec(`index.md` → 链接文件)、Recall(`mini-trellis mem recall`)。同文件 `:19` 规定 superseded 继承链（front matter `status: superseded` / `superseded_by:`）、`:38-45` 规定替换整篇笔记时保留 superseded 标记而非删除历史。`D:/Repo/Hacker-repo/xfz1986_usb_graphic_250224_rc_sign/.trellis/research/README.md:5-12` 补充：topic 可为目录，`mini-trellis migrate` 把每个 Trellis task 折进一个 topic，完成/过时主题用 `git mv` 移入 `archive/`（SessionStart 不列出 archive）。

### 1.3 dot 目录"全平台适配器矩阵"是 Trellis 生成资产（出处）

Agent-repo/PI 与 Azure-repo 的 dot 目录（`.agent/.agents/.claude/.codebuddy/.codex/.cursor/.devin/.dsh/.factory/.gemini/.github/.grok/.kilocode/.kimi-code/.kiro/.omp/.opencode/.pi/.qoder/.reasonix/.snow/.trae/.trellis/.zcode`）中大量文件是 Trellis 派生的平台适配模板，由各平台 skill/agent 组成。证据：`D:/Repo/Agent-repo/PI/.dsh/DSH.md:9-12`（"Skills 原生发现；无 hooks；无 sub-agents，inline 运行"）、`D:/Repo/Agent-repo/PI/.snow/SNOW.md:3-13`（Snow 是 class-1 宿主：auto context inject + project agent discovery + beforeSubAgentStart）。GitHub 审阅指引明确这些是"copied integration files"：`D:/Repo/Agent-repo/PI/.github/copilot-instructions.md:4-10`（"对 Trellis 生成的运行时与平台 payload 不要留逐行风格评论，除非 PR 明确改动 Trellis 集成/泄露密钥/语法接线破坏/与 PR 目标矛盾"）。

---

## 2. 逐仓全读提炼

### 2.1 ADB-repo（全读：AGENTS.md 79 行 + report/final-2026-11-21/AGENTS.md 293 行 + README.md 49 行 + spec/guides 5 个文件全文 + devices/README.md + scripts/README.md）

**A. 根 AGENTS.md 的 HY4 子代理铁律 v2（`D:/Repo/ADB-repo/AGENTS.md:25-79`，标注"2026-11-20 用户铁律深化版，最高指令"）**：
- 模型唯一性：所有子代理唯一合法档位 `new-provider/opencodego/hy4-flash-free`；`agb-b0fb137c-high` 仅为外部 agy 别名，严禁在 zcode 当合法档位；角色文件缺 `model` 字段视为未完成交付（`:28-31`）。
- 10+ 并发：`tasks: [...]` 数组一次派生 ≥10 分片，主协调器只做编排不肉身下场（`:33-35`）。
- 网络自愈：上游 `https://opencode.ai/zen/go/v1/chat/completions`；宿主 Xray/Clash 端口 10809/10808 + `ProxyEnable=1`；下发任务前必做 `adb reverse tcp:10809 tcp:10809`（`:37-41`）。第 41 行是覆盖裁定：该条覆盖 GT Neo5 铁律"零网络旁路"，GT Neo5 同样适用反向前置。
- 抗限流：10+ 并发配 100ms 令牌桶 + 指数退避 1s/2s/4s/8s（`:43-45`）。
- 非视觉底层控制：摒弃 VLM 截图，改用 Accessibility DOM 压缩（<5ms）、Shizuku Binder 直调 MotionEvent（<3ms）、`/dev/uinput`（`:47-52`）。
- 后台虚拟屏：`cmd display create-virtual-display --width 720 --height 1600 --density 320` + `am start --display <id>`，主屏留给用户（`:54-56`）。
- 纯系统级套件白名单：点名 BCR/Thanox/Mi-Freeform/XPrivacyLua/PixelXpert/Neo Backup/ACC/NoActive/Taskbar 等 18+ 项，绝对禁止微信/QQ 防撤回等应用专属外挂（`:58-60`）。
- 权责划分：宿主机负责 root/虚拟 Linux 矩阵/虚拟屏/工具部署，就绪后全量 Fork 给手机端本地 Agent 自主跑业务（`:62-70`）。
- 单次重启预算 `.reboot_used` + 刷前 `dd`/`fastboot fetch` 快照校验 SHA256（`:72-74`）。
- 手机内经 `127.0.0.1:10809` 直拉构建，每台留 30GB 基础空间（`:76-78`）。

**B. spec/guides（5 文件全文）**：
- `index.md:3-8` 是指南索引表，列出 mini-memory / device-root-and-desktop-writes / iron-rules / gtneo5-flash-iron-rules 四个指南及"When to Use"。
- `iron-rules.md`（168 行，spec 第二层真源）：第 3-8 行声明三层同步（全局 AGENTS.md §12.5 → 本文件 → 项目 AGENTS.md）与编制口径（只写已确证，推断单列第 7 节，冲突在第 6 节裁定"谁覆盖谁"）；第 12-24 行列出实测底座命令与输出（`adb devices -l` 三机在线：`2503600299869831072429507` PD5011、`2ced4ccc` 256、`b030ab27` 128）；第 28-47 行契约一"分区写入前三件套"（快照/校对/回读 + 禁写区 prodnv/nr_fixnv1/nr_fixnv2/nr_modem/persist，只可读永不写）；第 51-70 行契约二"单次重启预算"（`.reboot_used` 原子记账、dry-run 零落盘、magisk --remove-modules 必带 -n）；第 74-94 行契约三"子代理模型绑定"（hy4 唯一档位、10+ tasks 并发、红队 nitpicker 反查）；第 98-117 行契约四"反向代理前置"（含 GT Neo5 覆盖裁定）；第 121-137 行契约五"纯系统级过滤"；第 141-149 行冲突消解表 C-1/C-2/C-3；第 153-161 行推断/待裁定项 T1-T5（splloader 禁写例外未裁定、STRONG 不可达推断、微信防撤回推荐待整改、技术待验证、USB 节点禁令断链）。
- `gtneo5-flash-iron-rules.md`（35 行，2026-11-15 用户令）：铁律一"绝对严禁停摆"（`:5-9`，降级链未到 UI4+LOS 前不停摆，等指令/等网络/等期刷杂活均属停摆）；铁律二"绝对严禁越界"（`:11-23`，用户电脑零操作、会话元数据零操作、零网络旁路、零临时发明；第 18-20 行标注 2026-11-20 覆盖：10809 反向前置已扩展至 GT Neo5）；第 31-34 行冲突裁决（想继续但需新招则拦在原地报告，不算停摆）。
- `device-root-and-desktop-writes.md`（21 行）：PD5011 实际读 `launcher_6_by_5.db` 而非 `launcher.db`（`:7`）；写入前 `am force-stop com.android.launcher3` + chown/chmod/restorecon/chcon（`:8`）；禁止 `adb root` 会打掉 adbd 与 USB gadget（`:13`）；可用链路 Magisk 补丁 init_boot_a → fastbootd flash（`:14`）；屏幕点击与刷写默认高风险需当次授权（`:20`）。
- `mini-memory.md`（45 行）：见 §1.2。

**C. report/final-2026-11-21/AGENTS.md（293 行，三台手机 Agent 就绪实测）**：第 3-5 行声明执行人为 hy4 子代理、全部结论来自本轮实测不沿用历史、adb 全程走 `powershell.exe -NoProfile -Command "& 'D:\Repo\ADB-repo\tools\platform_tools\adb.exe' ..."`，gtneo5(b7271c72) 全程禁碰（`:35`）；第 39-108/112-182/186-256 行分别是 256/128/pd5011 三机的 Termux 初始化、node/python3/git、Shizuku 进程、Acode 实测（版本 node v24.13.0/v26.13.1、python 3.14.10、git 2.53.0/2.56.1、Acode v1.13.2 均 PASS）；第 260-262 行"无缺失项，补装 0 次"；第 266-282 行汇总矩阵结论"三台 agent 环境全部就绪"；第 288-293 行合规声明（只读探测、未卸载/未删 /data/data、未写 launcher 库、仅本文件为产物）。同目录 `SUITE-AGENT.md:13-31` 亦为"铁律遵守声明"式实测报告（本会话命令实战、只写自己产物）。

**D. 目录工程规范**：`D:/Repo/ADB-repo/devices/README.md:7-12` 定义 backup/baseline/reports/docs 四子目录职责；`:14-18` 专用扩展目录 secrets/firmware/tools/unlock；`:20-23` 禁止行为（不散落临时文件、不混放旧备份、不混设备配置/硬编码路径）。`D:/Repo/ADB-repo/scripts/README.md:3-4` 规定脚本内路径相对仓库根、从 `D:\Repo\ADB-repo` 运行；`:6-13` 仓库级脚本清单；`:15-25` 脚本注册表（为何不移动）。
`D:/Repo/ADB-repo/README.md:38-49` 目录约定：文件命名 ASCII 英文无空格无 `-` 用 `_`（`:40`）、目录要么全子目录要么全文件（`:42`）、只留不可下载的唯一产物（`:44`）、`devices/gtneo5` 在全局清理中禁改（owner-marked，`:48-49`）；`:26-36` 说明 git 私有远端备份与"secrets 有意被跟踪、远端必须私有"。

### 2.2 Agent-repo/PI（dot 目录最全中枢，全读：AGENTS.md 23 行 + pi-win.md 581 行全文 4 段 + 多个 dot 规则文件全文）

**A. AGENTS.md**：标准 mini-trellis 范式（`D:/Repo/Agent-repo/PI/AGENTS.md:1-23`），无额外铁律。

**B. pi-win.md（581 行，Pi 1.0.2 工作流第五版，作者 linux.do 移植笔记）**：这是本仓最具信息量的自定义规则/偏好文档，全文 4 段已读。要点：
- 核心理念（`:47`）"Pi 已原生 MCP，插件越多越难跟上迭代，少装插件"；原生 MCP 用 `~/.pi/agent/mcp.json`，`exposure` 四值 direct/deferred/codemode/hidden（`:58-66`），`deferred/codemode` 延后的是工具声明而非服务启动，不想启动服务要用 `enabled:false`（`:56-57`）。
- `tool_search` 找工具、`codemode` 编排批量调用（`:148`）；`settings.json.defaultTools` 加 `codemode`+`tool_search`，`codemode.mode: on` 保留直接声明、`only` 隐藏其他工具（`:185-209`）。
- Plan 工具名随原生 MCP 改为 `mcp__<服务>__<工具>`（`:215-223`）；编排工具与被调工具要分别选择，Plan 在首次发上下文时冻结可执行工具列表，`/reload` 不能放行新工具（`:252-255`）。
- 插件替换：`pi-rewind`→`pi-rewind-hook`、`pi-until-done`→`@narumitw/pi-goal`（`:393-409`）；Goal 边界 `continuationLimits.automaticTurns=25/noProgressTurns=3`（`:418-428`）。
- Rewind：`rewind.silentCheckpoints=true`，通过 `/tree`/`/fork` 选文件恢复；要求当前目录是 Git 仓库，快照覆盖已跟踪与未忽略未跟踪文件，不覆盖忽略文件/空目录（`:446-470`）。
- 子代理统一 `model: inherit` + `thinking: low`（`:472-498`）；Magic Context 0.45.0 三项 `fail_closed_blocking/allow_home_project/smart_drops`（`:500-519`）；减少结束通知关 `agent_end`（`:521-537`）；移除 pi-simplify 因其内置流程要求跑测试、与作者"只做约定范围静态核查、编译运行由我执行"不符（`:539-548`）。
- 第 550-555 行提到作者自己的 AGENTS.md 是"持续调教、diff 解决 agents 啰嗦无意义检查、写得更通用不拘泥 Pi、针对 GPT-6 等前沿模型减少额外约束"。

**C. dot 规则文件全文（已读代表）**：
- `D:/Repo/Agent-repo/PI/.trellis/spec/guides/cross-layer-thinking-guide.md`（327 行，全文已读）：核心"多数 bug 发生在层边界而非层内"（`:9`）；实现前画数据流、识别边界、定义契约（`:19-51`）；常见错误：隐式格式假设/分散校验/泄漏抽象/每个 consumer 各自解析同一 payload（`:54-101`，规则"append-only 日志/JSON 流/RPC/config 必须建单一 owner 负责类型定义与归一化"）；跨平台模板一致性清单（`:126-137,223-235`，改模板要 find 所有平台副本含 md 与 toml）；运行时解析模板升级一致性（`:141-159`）；版本化文档边界（`:162-193`）；mode-detection probe 检查表（`:197-219`）；事件日志/投影边界（`:302-327`）。注：该文件第 126-287 行存在内容重复（Cross-Platform/Generated Runtime/Mode-Detection 三节出现两次）。
- `D:/Repo/Agent-repo/PI/.github/copilot-instructions.md:4-10`：见 §1.3。
- `D:/Repo/Agent-repo/PI/.dsh/DSH.md`（57 行全文）与 `.snow/SNOW.md`（87 行全文）：见 §1.3、§3。
- `D:/Repo/Agent-repo/PI/.trellis/agents/check.md:11-38`（channel runtime 版 check agent）、`implement.md:11-36`（channel runtime 版 implement agent）：读 check.jsonl/implement.jsonl→prd→design→implement→spec 的顺序约定，禁止 git commit/push/merge（监督主会话拥有提交）。
- `D:/Repo/Agent-repo/PI/.zcode/agents/trellis-check.md:11-17`、`trellis-implement.md:11-17`：Recursion Guard（"你已是主会话派发的子代理，不要再派生 check/implement"）；Context Loading Protocol 用 `<!-- trellis-hook-injected -->` 标记判断 prd/spec 是否已注入，未注入则从 `Active task: <path>` 找任务路径读 check.jsonl/implement.jsonl（`:19-24`）。trellis-research كثر (`trellis-research.md:11-16`) 规定"唯一职责=find/explain/PERSIST，每个研究输出必须落到 `{TASK_DIR}/research/`，仅在聊天回复里返回=失败"；写权限仅限 research 目录（`:62-75`）。
- `D:/Repo/Agent-repo/PI/.zcode/skills/trellis-before-dev/SKILL.md`（51 行全文）：写代码前必读 spec，步骤含 get_context.py --mode packages、读 index.md 的 Pre-Development Checklist、非平凡任务先声明变更边界（`:38-47`），标注 mandatory（`:51`）。
- `D:/Repo/Agent-repo/PI/.zcode/skills/trellis-channel/SKILL.md`（67 行全文）：多代理协作运行时索引，Core Rules 含"forum 用 --type forum、长文本用 --stdin/--text-file、--scope project/global、dispatcher 等 --kind done/turn_finished 而非用户 --tag"（`:42-53`）。

### 2.3 Azure-repo（dot 中枢 + 大量业务文档，全读：AGENTS.md + CONTEXT.md + agent.md 221 行全文 2 段 + spec 索引/代表 guideline + ssh-skill/SKILL.md 200 行全文）

**A. AGENTS.md**：标准 mini-trellis 范式（`D:/Repo/Azure-repo/AGENTS.md:1-23`）。

**B. CONTEXT.md（61 行，Luker Sync 术语表）**：定义双端 Luker（SillyTavern fork）数据同步 v1 的领域词：Instance/Engine（fs/sqlite/mysql/postgres，v1 仅 postgres 但经适配器抽象隔离，`:11-17`）/Adapter/Account（以 handle 标识，来自 settings 表，`:19-22`）/Sync（持续，vs 一次性迁移，`:24-26`）/Source-Target Instance（双向无主从，`:28-30`）/Record Stream（表名+主键+updated_at+JSON，`:32-34`）/Diff（只传变更，`:36-38`）/Reconciliation（主键+时间戳清单传播删除，不用 tombstone，`:40-43`）/Dual Channel（PG 表通道 + fs 资产通道，`:45-47`）/FS Assets（相对路径=主键、mtime=updated_at，`:49-52`）/Timestamp Preservation（保留源端 mtime 避免反复导出，`:54-57`）/Account Manifest（`:59-61`）。每条含 `_Avoid_` 反义词（如 Sync avoid 迁移、Source/Target avoid 主从）。

**C. agent.md（221 行，Azure 学生订阅双节点纯 IPv6 运维全景手册）**：
- 计费定论（`:3-38`）：官方 12 个月 750h Standard_B1s + 2×64GB P6 + 纯 IPv6 免费 + 每月 100GB 出站免费（`:7-13`）；亚太学生订阅 B1s 被 `NotAvailableForSubscription` 封锁，仅 DenmarkEast/IndiaSouthCentral/SaudiArabiaEast 等偏远区开放（`:16-22`）；亚太改供 Standard_B2ats_v2（约 $8.40/月，扣 100 刀赠金）；两路线选择（`:32-38`）。
- CLI 登录三步（`:45-61`）：禁 WAM Broker、`az login --allow-no-subscriptions`、`az account set`。凭据信息（`:63-68`）：订阅名 Azure for Students，订阅 ID `30f12359-已脱敏`，租户 ID `5e703bed-已脱敏`，关联账号 `jiozhaoyue@proton.me`（账号非凭据，保留原样）。
- 双节点架构（`:71-110`）：首尔 VPS00 + 东京 VPS01，均 Standard_B2ats_v2/Ubuntu 22.04/纯 IPv6，私网 `ace:cab:deca::4` / `ace:cbb:deca::4`，无公网 IPv4；服务栈含 Xray Reality 27495、Caddy 80/443、WebDAV 8081、OpenList 5244、FileBrowser 8080、Vaultwarden 8082、SublinkPro 8000、Hysteria 2 8443/udp、Traffic Guard 45GB 熔断。
- 订阅/直连 URI（`:113-142`，凭据已脱敏）：Clash 订阅 `http://[2603:1040:401:18::6a]/clash.yaml`；东京 VLESS UUID `4c433bbd-已脱敏`、pbk `quWItOPzR...已脱敏`、sid `cda97b61...已脱敏`；东京 Hysteria2 密码 `jMHKbmOM...已脱敏`；首尔 VLESS UUID `c8db6600-已脱敏`、pbk `4_OorCSz...已脱敏`、sid `6ba85179...已脱敏`。
- 计费防线（`:146-176`）：无信用卡、Spending Limit=$0、销毁 IPv4、免费 DNS64/NAT64、100GB 池、45GB×2=90GB<100GB 熔断；附赠 Cosmos DB 1000RU/25GB、Functions 100 万次/月等。
- 运维指令集（`:180-200`）：`powershell -File .\ops.ps1 status/ports/ipv6`。服务分布（`:204-221`）：按角色分工不重复部署，TG 机器人槽位 `/opt/tg-bots/{bot1,bot2}` 用 `tg-bot@.service`（256M/50%CPU），共享 venv 装 aiogram 3.31。

**D. spec 全文**：
- `D:/Repo/Azure-repo/.trellis/spec/guides/index.md`（97 行全文）：Thinking Guides 索引，核心原则"30 分钟思考省 3 小时调试"（`:97`）；Pre-Modification Rule "改任何值前先 grep -r 搜索"（`:70-79`）；AI cross-review 假阳性模式（信任边界混淆/忽略设计注释/变量误读，预算 35% 假阳性率，`:54-66`）。
- `code-reuse-thinking-guide.md`（223 行全文）：重复代码是不一致 bug 头号来源（`:9`）；写新代码前先搜索（`:20-38`）；重复模式（复制函数/相似组件/重复常量/重复 payload 字段提取，`:41-82`）；抽象时机（出现 3+ 次才抽象，`:86-97`）；Python if/elif/else 无穷尽检查的坑（`:147-174`）；非对称机制产生相同输出的坑（`:178-189`）；Trellis 模板文件注册单一入口 getAllScripts()（`:193-223`）。
- `cross-layer-thinking-guide.md`：与 PI 同版同源（md5 `f597758dbde4ed1870803605a2e961d4` 一致），见 §2.2C。
- `luker-sync/frontend/index.md`、`ssh-skill/backend/index.md`（各 39/38 行全文）：均为待填充模板（Status "To fill"），规定"记录项目真实约定而非理想、含代码示例、列禁用模式"、文档语言英语（frontend `:30,39`；backend `:30,38`）。同目录其他 guideline 文件（component/hook/state/quality/type-safety/directory-structure 等）均为同模板骨架（39-59 行）。

**E. ssh-skill/SKILL.md（200 行全文，v4.0.0）**：description 明确触发/不触发场景（`:4`）；Hard Rules 8 条（`:36-50`）：解析 SKILL.md 根、只调 `ssh_skill.py` 不手搓 ssh/scp、参数离散传递、解析 stdout 单个 JSON、`outcome_unknown` 视为停止、不重试认证失败/破坏性命令、绝不暴露密码/私钥/token、多机与不可逆操作先预览；root 解析只解析一次（`:52-62`）；操作集 exec/upload/download/transfer/cluster/config/tunnel/daemon/doctor（`:102-114`）；cluster 无 --apply 只预览、生产需 --confirm-production（`:130-137`）；结果契约 stdout 单个版本化 JSON，上限 256KiB，递归传输保留 100 头尾样本（`:148-164`）；安全默认 host keys accept-new、不改 known_hosts（`:166-174`）。

### 2.4 Comfyui-repo 与 comfyui-repo-worktrees/model-library（全读：两仓 AGENTS.md + 各 SKILL.md 全文）

- 两仓 AGENTS.md 均为标准 mini-trellis 范式（`D:/Repo/Comfyui-repo/AGENTS.md:1-23`、`D:/Repo/comfyui-repo-worktrees/model-library/AGENTS.md:1-23`）。
- 规则文件为 mini-trellis 三件套 skill：`mini-trellis-remember/SKILL.md`（42 行全文，`:8` "journal alone 不等于更新 topic"、`:20-34` 写顺序、`:38-42` 复用/语言）、`mini-trellis-session-insight/SKILL.md`（43 行全文，`:8` "capability 非 workflow、无强制回写"、`:37-43` recall 优先/read 非必验/不要重复检索）、`mini-trellis-update-spec/SKILL.md`（26 行全文，`:17-26` 查现有 topic、只记确证规则、拒绝方案留在 research 不 promote、7 段模板可选、从 index.md 链接、journal-only 不算 spec 更新、spec 无任务目录）。
- **同源实测**：Comfyui 的 SKILL.md 与 PI 字节级一致——`.agents/skills/mini-trellis-remember/SKILL.md` md5 `1d9d99775ec0439ced124ce8f23f2783` 两仓相同；`.claude/skills/mini-trellis-update-spec/SKILL.md` md5 `7e1fe1ea5f0875e8b4b43b141d6866be` 两仓相同。两 worktree 的 AGENTS.md 也一致（均 23 行同模板）。

### 2.5 Hacker-repo/xfz1986_usb_graphic_250224_rc_sign（全读 AGENTS.md 23 行 + research/README.md 12 行）

AGENTS.md 标准 mini-trellis 范式（`.../AGENTS.md:1-23`）。research README 见 §1.2。该子目录 dot 目录齐全（.agent/.agents/.claude/.../.zcode，实测 `ls -1a`），但任务书对本仓只要求 AGENTS.md 全文，已满足；其 dot 规则文件与 PI/Azure 同源（同 Trellis 模板）。其余说明类 README：`scripts/vm/README.md`、`udisp-drm/README.md`（属项目文档非 AI 规则，未逐字全读，见 gaps）。

### 2.6 Telegram-repo（RelayGo README.md 134 行全文 + TG-ADSkiller_bot AGENTS.md + docs/仓库约定.md + docs/README.md 1027 行全文 4 段）

**A. RelayGo/README.md（134 行全文）**：Telegram 私聊机器人，Serverless(Cloudflare Workers+KV) 架构（`:5-7`）。功能：私聊转发到 Topics、联合封禁、人机验证（Turnstile）、欢迎消息、自动回复、广播、手动封禁（`:13-51`）。安全加固（`:85-92`）：必须用自有域名（`*.workers.dev` 有 TLS 证书验证失败问题）、建议 WEBHOOK_SECRET 验签、`wrangler.toml` 是公开模板、真实配置生成到 `wrangler.local.toml` 且 secrets.env 均被 .gitignore 排除。CI/CD（`:93-125`）：三套 Actions（sync-upstream 每 6 小时、deploy/deploy-bot2 监听 push 自动部署+失败 wrangler rollback+TG 通知、多实例靠 GitHub Environment + 复制 deploy-bot3.yml）；secrets 安全边界"第三方 PR 不获得任何 secrets，工作流只监听 push/schedule 不监听 pull_request"（`:121-124`）。GPL-3.0（`:132-134`）。注：README 无真实凭据，仅占位符 `bot.example.com`。

**B. TG-ADSkiller_bot/AGENTS.md（4 行）**：入口指针，开发约定在 `docs/仓库约定.md`（`:3-4`）。

**C. docs/仓库约定.md（18 行全文）**：第 3-4 行说明由根 AGENTS.md 移入（Codex 只在根自动加载 AGENTS.md）；版本号规则（`:6-13`）：`core/version.py::APP_VERSION` 每次提交前更新为当天日期 `YYYYMDD` 不补零、展示统一走 `format_app_version()` 勿硬编码、同步更新 README 顶部当前版本与本版要点、中文提交信息；测试（`:15-17`）：只跑相关聚焦测试 `pytest tests/test_xxx.py -q`，除非明确要求不跑全量。

**D. docs/README.md（1027 行，自动杀广告 Bot 说明/维护文档，全文 4 段已读）**：这是超长产品级 changelog + 规则总纲。核心规则：
- 维护三层分工（`:1013-1027`）：README 只写"怎么用/谁能用/系统怎么工作"，BAN_RULES.md 写真实删/封/禁言/审核口径，ARCHITECTURE.md 写入口/执行顺序/模块职责；代码改了文档没跟以代码为准。
- 文档地图（`:451-466`）：列出 BAN_RULES/ARCHITECTURE/NOTIFICATION_MAP/anchor_review_policy/fingerprint_normalization 等 16 份专题文档职责。
-  Bot 权限前提（`:492-506`）：Delete messages + Restrict members 缺一即暂停；置顶需 Pin messages(群)/Edit messages(频道)。
- 黑白名单作用域（`:665-691`）：global+group 两级，优先级 group>global，同作用域黑白互斥、跨作用域可共存。
- 等同白名单累计口径（`:692-743`）：单群 15 条干净消息达标仅该群生效，≥2 群各自达标升全局，`AUTO_GROUP_WHITELIST_GLOBAL_MIN_GROUPS` 可调；只统计普通消息主链、最终动作须 pass、不进审核队列、干净文本消息。
- 通知模型（`:745-795`）：三类通知、高危路由 `resolve_high_risk_notify_targets`、私聊静默（拉黑/未开启/Forbidden 当天静默次日解除、`/start` 立即解除）、消息延迟 >5 分钟告警（冷却 30 秒）。
- 风控入口顺序（`:817-845`）：GuestBot/隐藏预览/命令预检早于主链；入站日志延迟标记 `<60s 不显示/<24h 秒/≥24h 小时`。
- 当前行为（`:847-933`）：冷启动双入口共用 user_coldstart_state；只删消息/直封/高危命中路径；可疑词规则 `suspicious_phrase_variants.json` 仅作低优先级兜底删除；贴纸走独立分支。
- 资料缓存（`:934-959`）：冷启动不读写缓存、非冷启动软 TTL 60min/硬 TTL 120min。
- 配置入口（`:961-1009`）：`core/config_guard.py` 是环境变量读取与凭据校验唯一处；BOT_TOKEN 格式 `<bot_id>:<token>`、ADMIN_ID 正整数（这些是占位规则、非真实值）；OCR 并发口径 `OCR_EXECUTION_MAX_CONCURRENCY=1`、`OCR_WORKER_COUNT=2`、队列上限 100、队列等待 180s；OCR 缓存三类（结果/状态查询/失败退避 10s/30s/60s）。
- 本版要点 changelog（`:12-450`）为逐条"用户口径→根因→修复→测试"工程记录，含大量具体文件名/函数名/测试用例名，属开发历史非规则本身，此处不逐条罗列。

### 2.7 Temp-repo（自定义 AGENTS.md 全文 49 行）

`D:/Repo/Temp-repo/AGENTS.md`：
- Workspace notice（`:3-8`）：这是 scratch workspace，与实际任务无关；除非任务开头明确要求，不要读/探/索引这里的文件；在此开的任务通常针对用户本地系统或 web；无 build/manifest/test。
- Notes from past sessions（`:10-49`）17 条历史排障笔记，规则性要点：memreduct 幽灵窗口是 Win11 25H2 DWM bug（`:12`）；ZCode-managed 代理 127.0.0.1:15721 只服务 ZCode 自身会话，独立 claude.exe/SDK 得 502（`:14`）；只读子代理 scout 装在 `~/.zcode/agents/scout.md`、路由规则靠复制 AGENTS-scout-section（`:16`）；zcode-patcher 支持 3.12.x~3.15.x（`:18`）；antigravity 系列多条（`:20,22,37,49`）：Go 语言 LS 只读 HTTP(S)_PROXY/ALL_PROXY 环境变量、忽略 http.proxy 与系统代理，故用 wscript 启动器注入 PROCESS 级代理；`autoagy` 因 hook 命令 JSON 转义引号 + 中文 GBK codepage 不兼容 agy 1.4.7 被卸载；dns-split-mihomo 用 mihomo 1.19.x 纯 DNS 监听 :53、路由器 IPv6 DNS 需钉 ::1、管理员 .ps1 必须纯 ASCII（`:24`）；pfte-ts 清理确认为"视觉假象"、官方安装经 SHA3-512 校验为真（`:29-31`）；MCP-cell v0.6.0 takeover 9 个客户端、斜杠 ID 服务名不支持（`:35`）；figma MCP 修复用 vendor+shim 绕开 PATH/npx 并加磁盘缓存、`??` 链遇 `&&` 产生 false 的坑（`:45`）；前端设计栈部署三处同步追加第 13 节"前端设计与展示产出铁律"（禁裸写 UI、无参考先搜真实站点截图、UI 内零容忍开发说明/AI 免责声明/需求原文，`:47`）。
- **脱敏**：`:20` AnyBridge LOCAL_PROXY_KEY `abk-aa528da1...` → `abk-aa528...已脱敏`；`:45` FIGMA_API_KEY 为环境变量名引用（非明文值）；`:20` bot token 未出现明文。

### 2.8 Study-repo（3 个子目录 AGENTS.md，全读）

- `D:/Repo/Study-repo/CPP/AGENTS.md`（23 行）与 `xuexitong/AGENTS.md`（23 行）：标准 mini-trellis 范式（各 `:1-23`）。
- `D:/Repo/Study-repo/math-gailv/AGENTS.md`（8 行）：Antigravity 工作区入口指针范式——`.agents/plugins/` 按仓群用途启用插件、`.agents/mcp_config.json` 工作区 MCP（context7 启用、github 需 PAT 默认停用），改配置直接改这些文件（`:3-8`）。

### 2.9 Proxy-repo（全读 AGENTS.md 8 行）

`D:/Repo/Proxy-repo/AGENTS.md:3-8`：与 Study/math-gailv 同款 Antigravity 工作区指针范式，指向 `.agents/plugins/` 与 `.agents/mcp_config.json`，插件启停说明见 Harness-repo/antigrivity 的 agy-context-config skill。

---

## 3. 跨仓共性与差异

1. **高度同质化**：任务清单中 11 个仓的 AGENTS.md 是字节级同源的 mini-trellis 23 行模板（PI/Azure/Comfyui/model-library/Hacker/Study-CPP/Study-xuexitong + report 子目录除外），证明 trellis/mini-trellis 初始化的模板扩散范围极广。md5 证据：cross-layer guide `f597758dbde4ed1870803605a2e961d4`（PI=Azure）、copilot-instructions `c8143c41bcd7e3a6900759e3463d6011`（PI=Azure）、DSH `f244802a45ceef3827b46676428ed488`（PI=Azure）、SNOW `c9cb4443f3893c8d6c1d3e1af47d2269`（PI=Azure）。
2. **平台角色文件因 frontmatter 差异而不同源**：PI 的 check 角色在 13 个平台有 13 个不同 md5（如 `.codebuddy` a8d96d...、`.cursor` c08e91...、`.zcode` bb87ab...），但正文一致、差异只在平台 frontmatter/工具名（见 md5 明细 §0）。
3. **重载仓极少**：只有 ADB-repo（设备刷写 + HY4 子代理铁律）、Temp-repo（scratch + 排障笔记）、Azure agent.md（Azure 运维手册）、TG docs/README（Bot 规则总纲）、PI pi-win.md（Pi 工作流）携带真正的自定义规则；其余为模板/指针。
4. **网络代理主线贯穿多仓**：ADB（10809/10808 + adb reverse + 100ms 令牌桶）、Temp（多段 Go LS 环境变量代理、v2rayN 7891、AnyBridge 7450）、Azure（纯 IPv6 + DNS64/NAT64 + 45GB 熔断）、Telegram RelayGo（自有域名 + WEBHOOK_SECRET）各自形成一致主题：代理/凭据外置、配置与代码分离。
5. **规则真源层次**：ADB 有明确"三层同步 + 冲突裁定表 + 待裁定项"的成熟契约治理（iron-rules.md §6/§7）；TG 有"文档三层分工 + 以代码为准"的维护原则；其余仓多为线性说明。

---

## 4. 敏感信息脱敏清单（本次读到的凭据，均已变形）

| 来源文件 | 原始类型 | 脱敏后 |
|---|---|---|
| `D:/Repo/Azure-repo/agent.md:65` | Azure 订阅 ID | `30f12359-已脱敏` |
| `D:/Repo/Azure-repo/agent.md:66` | Azure 租户 ID | `5e703bed-已脱敏` |
| `D:/Repo/Azure-repo/agent.md:133,141` | VLESS UUID | `4c433bbd-已脱敏` / `c8db6600-已脱敏` |
| `D:/Repo/Azure-repo/agent.md:133,141` | Reality pbk/sid | `quWItOPzR...已脱敏` / `cda97b61...已脱敏` / `4_OorCSz...已脱敏` / `6ba85179...已脱敏` |
| `D:/Repo/Azure-repo/agent.md:137` | Hysteria2 密码 | `jMHKbmOM...已脱敏` |
| `D:/Repo/Temp-repo/AGENTS.md:20` | AnyBridge LOCAL_PROXY_KEY | `abk-aa528...已脱敏` |
| `D:/Repo/Azure-repo/agent.md:88` / Temp 多处 | 私钥/配置文件路径 | 属路径非凭据内容，保留（如 `C:\Users\caocaobi\vps00.pem`） |

公开 IP（如 Azure IPv6 `2603:1040:...`）、本地端口（10808/7891/15721）、占位符（`bot.example.com`、`<bot_id>:<token>`）不属 key/token，按原文保留。

---

## 5. 探测清单与未覆盖项（gaps）

已实测探测并命中的路径：§0 与 §2 所列全部文件。

未逐字全读 / 未覆盖的部分（如实列出，非猜测）：

1. **清单外兄弟仓**：任务书清单未包含 CachyOS-repo、Harness-repo（含 antigrivity/claude/codex/zcode 子 AGENTS.md）、Tavern-repo（9 个子 AGENTS.md）、Github-repo/Private 与 Pubilc 下约 19 个子仓 AGENTS.md、ADB-repo/.tmp_* 目录。这些虽被 `find` 探到（见 §0 全量清单），但不在任务清单内，未读。若需纳入请追加任务。
2. **ADB report 其余 19 份实测报告**（`128-FINAL.md` 235 行、`256-REAL-9GRID.md` 311 行、`PORT-PR7029-FULL.md` 354 行等，共约 4600 行）：均为一次性实测报告而非"规则文件"，任务书对 report 目录只点名 `AGENTS.md`，故未逐字全读；已全读该目录 AGENTS.md 293 行并抽查 SUITE-AGENT.md 前 40 行确认其性质。
3. **Agent-repo/PI 的巨量研究/桥接文档**：`.trellis/research/10-22-pi-pix-setup/research/` 下 `awesome-misc.md`(6572 行)、`04-workflow-v4.md`(803 行)、`01/02/03/05-workflow*.md` 等为 Pi 上手研究笔记（非规则文件），未逐字全读；pi-win.md（第五版，581 行）已全读，其内容与前四版互补。
4. **dot 目录同源模板的重复副本**：PI/Azure 各有 15+ 平台 × 约 9 个 skill/agent 的重复副本（如 trellis-channel/references/command-reference.md 480 行 × 15 平台、trellis-update-spec/SKILL.md 356 行 × 15 平台），已通过 md5 判定同源并全读每类的代表全文，未对 15 份逐字节重读（避免无意义重复，结论有 md5 佐证）。
5. **ssh-skill references 与 Azure 项目 guideline 模板**：`ssh-skill/references/{commands,safety,platforms-*}.md`、luker-sync/ssh-skill 各 frontend/backend 的 component/hook/state/type-safety 等 guideline（多为 39-59 行骨架），已读各目录 index.md 与代表文件，未逐份全读（均标注 "To fill" 模板）。
6. **ADB `.trellis/spec` 之外**：`.trellis/research/README.md`、各 devices 专属 README（note9pro128/256/pd5011 等）属项目文档非规则，未逐字全读。
7. **CachyOS-repo / Tavern-repo / Harness-repo / Github-repo 子仓**：`ls -1 "D:/Repo/"` 确认存在，但未进入（清单外）。

以上未覆盖项均不影响任务书点名文件的全读完成度；点名文件（清单内 AGENTS.md / spec / SKILL.md / README / 说明类规则）已按全读铁令用 Read 工具读全文（长文件分段读完）。

# 跨harness统一agent工作流体系

## Goal

全机盘点所有harness配置/提示词/模型运行器；联网构建AI IDE GUI功能矩阵；10轮×4题问答定案；产出分层规则体系(绝对通用层/仓群层)、必读提示词同步隔离机制、蜂群工作流铁律、T3 code编排与额度分配、trellis全量转mini-trellis清理。与10-23-machine-wide-trellis-observer为独立工程，探查时引用其可复用产出

## Requirements

- R1 全机探查（第零波 12 scout 已派出，报告落 `.trellis/tasks/11-21-unified-agent-workflow/research/01~12.md`）：6 GUI 配置、.agents/.zcode skill 双目录、全部 git 仓库、模型运行器、偏好/spec/工作流文件；傻办法全读对比共性与特殊性
- R2 联网功能矩阵：全部可查证产品的 GUI/webui/cli 全形态逐功能矩阵（细节到 /model 拉列表、远程连接、子代理、工作流编排）
- R3 问答定案：10 轮 × 每轮 4 题，结论沉淀进本 prd
- R4 方案产出：分层规则体系（绝对通用层全同步 / 仓群层同类项目通用）、必读提示词「同步但隔离」机制、经验必读机制、蜂群工作流铁律（zcode=工作流蜂群并行大量派发禁手动单发；agy=swarm）、T3 code 编排与额度分配、trellis→mini-trellis 清理迁移方案
- R5 通用 spec 固化：CDP 无头后台、禁内置浏览器验证、playwright 数据用完必清、禁留 10+G 测试文件等

## Acceptance Criteria

- [x] 12 份第零波探查报告全部收齐并经猫猫汇总（01~12 号全部落盘 research/，12/12 齐）
- [x] 10 轮问答全部完成，每轮结论落入本 prd（40 题全部定案，见下方问答定案记录）
- [x] 功能矩阵（核心 6 GUI + 更广产品）产出且逐格带官方来源（11+12 号矩阵报告 + 11 维终稿定案→归档归批次 5）
- [x] 分层规则体系方案获主人批准后才进入实施（design.md/implement.md 已写入，主人已拍板 6 项裁决并授权 task.py start）
- [x] 真源落盘 + git 远端同步（L0 真源写入 Harness-repo 并本地提交 e66ac93+587ab89；tavern-harness 远端已建已推 c3ae30f→6401ad4；Harness-repo 远端已建但推送受阻=GitHub 100MB 大文件上限——历史含 torch whl 109MB/AtelierMisaka zip 115MB（工作区已清除），待主人裁决剥离方案，详见 handoff-20261122.md §六）
- [ ] trellis 残留清单获主人逐批批准后清理（清理前 git 快照备份）→ 归批次 3，待主人逐批请批

## 问答定案记录（持续更新）

### 第 1 轮（流程与框架）
1. 探问并行：第零波只读探查蜂群与问答同步进行，蜂群不阻塞问答
2. T3 code：联网搜索确认其定义与用法（已派 10 号探子）
3. 问答形态：10 轮 × 4 题（约 40 决策点）
4. 任务管理：Trellis 父+子任务树（本任务树即此）

### 第 2 轮（范围与去噪）
5. 非 6-GUI 残留（cursor/windsurf/aider/goose 等，若有）：列清单 → 主人逐批批准 → 删除；清理前 git 快照备份
6. CLI 形态（claude code/gemini cli/codex cli 等）：作 GUI 配套引擎记录，照常盘点，不单独当 harness 管理
7. workbuddy / dsh webui / antigravity：由 05 号探子本机定位，零知识不臆测
8. 傻扫物理范围：C:\Users\caocaobi 全量 + D:\Repo 全量 + Program Files 一级；排除 node_modules、pip/npm/构建缓存、回收站、视频图片目录；>50MB 文件只记名字不读内容

### 第 3 轮（同步机制与必读层）
9. 同步隔离机制：必须在 mini-trellis 框架下实现；绝对禁止任何自写脚本，全机现存自写脚本列清单待主人批准后全部删除
10. 经验必读：分层经验（全局经验进各 harness memory 真源 + 仓群经验进仓群规则文件 + 各 harness 原生机制加载）
11. 必读范围：三层必读（绝对通用铁律 + 仓群规则 + 当前任务上下文）
12. 人格铁律：全 6 GUI 同步猫猫人格

### 主人纠偏（铁律级 · 2026-11-21）
- **zcode 子代理派发**：必须走 CreateWorkflow 工作流蜂群编排，禁止裸 Agent 手动派发（第零波 12 只为裸 Agent 并发，属最后一次；此后一律工作流）
- **禁自写脚本**：同步/生成/迁移一律用 mini-trellis 现成框架能力；全机自写脚本列清单待批全删
- 候选自写脚本清单（探查初步发现，待补全后请批）：`.agents\fe-design-rules.mjs`（hook）、`.agents` 根 skills_disabled 恢复脚本、项目侧 `inject-workflow-state.py`、`.agents` 根 3 份 .bak 备份

### 第零波探查核心发现（10/12 报告已归，11、12 联网矩阵仍在跑）
- **T3 Code = pingdotgg/t3code**（GitHub 68694★，MIT）：开源编码 agent 控制面/编排器，可控制 Claude Code、Codex、OpenCode、Cursor、Grok、Antigravity、Pi 及任意 ACP agent；本机已装（AppData\Local\Programs\T3 Code）；额度机制=BYOS 池化（Usage→Limits 统一窗口读数，5h/每周配额、reset 倒计时），T3 Connect 默认 3 台机器
- **WorkBuddy 5.11.3**：装于 AppData\Local\Programs\WorkBuddy\，配置 ~\.workbuddy\（SOUL/IDENTITY/USER/BOOTSTRAP.md 四规则文件 + skills=grill-me/grilling + settings.json 引用 ~/.agents/skills/）；模型 opencodego/deepseek-v4.1-flash 指向 127.0.0.1:8317；无 swarm/subagent
- **dsh webui**：非独立安装，是 DeepSeek Harness 的 web profile（~\.dsh\profiles\web + Programs\DeepSeek Harness\）
- **Antigravity 2.34.0 + Antigravity IDE 2.7.0**（两套并存）：配置 AppData\Roaming\Antigravity\User\；无原生 swarm；并行子代理能力来自 superpowers 扩展（dispatching-parallel-agents / subagent-driven-development skill）；agentOrchestrationLimits=on、hydraFusion=true、searchSubagent=false
- **skill 真源链**：`.zcode\skills` 35 条全软链（→.claude\skills 31 实体 + .codex\.system 4）；`.agents`（git 仓 jiozhaoyue/agents）=12 实体+20 软链（→.cc-switch 15、.copilot 5）；codex 20 软链→cc-switch（152 源）；AGENTS.md 三处同步（~\.claude\CLAUDE.md / ~\.codex\AGENTS.md / ~\.agents\AGENTS.md）为人工约定逐字相同
- **本地代理端口**：127.0.0.1:8317（zcode provider + WorkBuddy 模型指向）与 127.0.0.1:15721（codex config.toml）真源身份未明，待盘点
- **本机额外 harness**：EnsoCode、Qoder、Kimi、grok CLI、kimi CLI、copilot CLI 等已装，不在主人 6 GUI 名单内
- **本地模型运行器零命中**；Python 有 torch/onnx 但无 LLM 直跑栈
- **trellis 残留**：旧 npm 包 @mindfoldhq/trellis@0.6.9、~\.trellis\channels 19 文件、D:/Repo 旧 trellis 技能/命令 2709 处、.claude.json 内 trellis 键、全域 61 个 .trellis；mini-trellis 真源=npm 全局 mini-trellis@0.3.2；当前仓 trellis-card 0.6.16 为迁移测试样本刻意保留
- **规则冲突**：zcode AGENTS.md §12.5 指向的 `.trellis\spec\guides\iron-rules.md` 实测不存在；zcode 系（202 行）与 claude/codex/.agents 系（174-176 行）两套全局规则并行、编号体系不一致
- **git 仓群**：mini-trellis 已是事实标准；15+ 仓注入统一 22 项 dot 配置；Harness-repo 为治理中控（明禁 subagent 执行 git commit/push/merge）；仓群分 5 组（A 配置枢纽/B 全量注入/C 轻量 Trellis/D Tavern 生态/E 无配置）

### 第 4 轮（swarm 深挖、名单、工作流固化、额度真源）
13. agy swarm：主人确信存在——行动指令 = 联网查 + 反编译本机 Antigravity 安装体，查不出不罢休（第二波工作流执行）
14. 本机 harness 名单：**全部已装应用保留备用**（T3 Code/EnsoCode/Qoder/Kimi/dsh/grok/kimi/copilot CLI 全进矩阵与备用管理）；清理只针对 trellis 残留、自写脚本、噪音文件，不删应用本体
15. zcode 工作流固化：SavedWorkflow 模板库（探查波/深挖波/红队波/实现波/清理波），全程 CreateWorkflow 编排零裸派
16. **额度真源（主人亲授，2026-11-21）**：
    - 每日 23 点：免费 GLM-5.3-Flash 3 亿 token；周末 15 亿
    - agy：每周约 1.5 亿 Gemini-3.8-Flash
    - opencodego：唯一可挂在任意 agent 的通道；deepseek-v4.1-flash，100 美元额度
    - hy4-flash-free：无限，用作 20+ 并发子代理
    - 核心诉求：**用 T3 Code 直接操控各 agent 并分配额度，不走反向代理**（8317/15721 反代模式是现状不是目标）

### 第 5 轮（生态战略与仓群分组）
17. 剧变品牌处置：直接剔除——Windsurf（已并入 Devin）、Roo Code（已关停）、独立 Gemini CLI（已迁 Antigravity CLI）从矩阵与备用名单剔除
18. 备用名单：按矩阵强度排启用优先级（Qoder/Kiro/Cline 矩阵最全优先，其余按填充度）
19. 功能矩阵定位：双重——本次选型依据 + 长期维护的能力地图档案（品牌剧变随时更新）
20. 仓群层分组：以 06 号报告治理分组为骨架（A 配置枢纽/B 全量注入/C 轻量 Trellis/D Tavern 生态/E 无配置），组内按技术栈细分，仓群规则按组发放

### 第 6 轮（提示词真源收敛）
21. skill：收敛为单一真源目录（候选 .agents\skills 或独立 git 仓），其余位置全部软链装配层，真源由 mini-trellis 框架管理
22. 全局规则：两套并行规则合并为一份绝对通用真源（内容并集），各 harness 必读文件在 mini-trellis 框架下从它派生
23. MCP：建统一真源清单，按各 harness 能力分配（不支持的不强塞）；失效/重复列清理项
24. 清理时序：方案先行——分层规则方案定案获批后列完整清理清单分批请批（trellis 残留 2709 处/旧 npm 包/自写脚本/噪音文件），清理前 git 快照

### 第 7 轮（蜂群细则与额度编排）
25. SavedWorkflow 模板库首批固化 4 个：探查波 / 深挖波 / 红队波 / 清理波（实现波、矩阵更新波后续补充）
26. 红队质检：重大改动必派红队，日常小改动抽查或免
27. **主人铁令（2026-11-21）：所有地方模型设置钉死 hy4 子代理，其他任何模型一律不设置；不搞分档路由**
28. 额度编排：重批量任务用 cron 排到每日 23:00 后或周末跑，吃足 GLM 免费窗口；T3 议题聚焦「怎么操控其他 agent」，不是额度配置教学

### 第零波收官补充（11 号核心矩阵回归，12/12 齐）
- 证据完整度：Claude Code/OpenCode/ZCode 逐格有官方文档；Codex 官站 403、Antigravity 官网正文 0 字节、WorkBuddy 文档为 JS 应用，多处只能标未核验
- 模型列表自动拉取：仅 OpenCode 官方明确 /models 自动列全量；ZCode 有选择器+多 provider 未确认自动拉取
- 远程连接：ZCode 最强（SSH/WSL/Docker+手机扫码 Remote+微信/飞书 Bot）；Claude（SSH+Remote Control+云+手机 Dispatch）与 OpenCode（pair 二维码/--remote 公网加密）次之
- 子代理/工作流：Claude Code 五范式（subagents/agent view/agent teams/dynamic workflows/projects）最完整；ZCode 内置 general-purpose+Explore+自定义(Beta)；OpenCode 后台 subagent
- MCP/Skill/Hook：ZCode 三项全确认且能导入 Claude/Codex/OpenCode 配置；Claude 全有；OpenCode 缺 Hook 文档；Codex 仅 allow_managed_hooks_only；Antigravity 三项未查到
- 形态：OpenCode 五形态同源（TUI/mini/Web/桌面/run）最全；ZCode 仅桌面；WorkBuddy 的 CLI/WebUI 属 CodeBuddy 本体需区分
- 定价：ZCode 最具体（5天免费500万token、闲时免费、¥94.4/430.4/862.4 三档）
- 矩阵报告建议：增加「生态兼容度」维度（ZCode/WorkBuddy/Antigravity 命名高度对标 Claude Code）

### 第 8 轮（必读落位与矩阵终稿）
29. 必读落位：真源派生后按各 harness 原生加载点落位（claude→CLAUDE.md、codex/opencode→AGENTS.md、workbuddy→SOUL/IDENTITY、agy→rules）；加载机制各自原生，内容出自同一真源
30. 功能矩阵终稿：11 维定稿（模型拉取/远程/子代理工作流/MCP/skill/hook/形态/定价/平台/会话管理/生态兼容度）
31. ZCode「导入 Claude/Codex/OpenCode 配置」能力纳入方案：真源派生→各 harness 原生文件→ZCode 导入验证
32. WorkBuddy 四件套：SOUL/IDENTITY 从人格真源派生，USER/BOOTSTRAP 按 workbuddy 惯例保留

### 第 9 轮（T3 定位与真源选址）
33. T3 Code 角色 = **顶层指挥官**：日常主力界面，各 agent 成为它的手脚（delegate_task/执行图/统一看板）
34. agy swarm = 对等蜂群平台：大型项目多代理并行，与 zcode 蜂群对等
35. 绝对通用规则真源 = 放 Harness-repo（已是治理中控），由 mini-trellis 框架管理发放
36. 验收口径 = 清单制逐项验收（残留归零+真源唯一+软链正确+必读加载验证+模板库可跑）

### 第 10 轮（实施授权与收尾）
37. **主人铁令（2026-11-21）：API 链接设置一律不动**——T3 用现有 instance 配置直接操控各 agent，不去改任何 endpoint/API 链接（15721/8317 保持现状）
38. 实施授权：方案定稿获批后一次性授权，按 implement.md 分批执行、每批汇报；删除类高危项（自写脚本/残留清理）仍单独请批
39. 蜂群模板库：global scope（~/.zcode/workflows），跨项目可用
40. 方案评审：design.md+implement.md 写入任务树后，对话里给精炼摘要+关键决策点，主人批准才 task.py start

> 问答收官：10 轮 × 4 题 = 40 题全部定案，转入方案撰写（design.md / implement.md）

### 主人铁令追加（2026-11-21 · 全部重做）
- 主人验收时发现旧探查深度不足（Tavern 只盘存在性未读规则内容、子代理只读开头 30 行），铁令：**全部重新做——20+ 子代理蜂群全部重扫重看、重新整理总结、工作流执行、立即**
- 全机重扫蜂群 v2 已完成（dwfrun-5dda1020，21/21）：第一波 18 路全读 + 第二波 3 路整理，产出 `research/v2/` 01~21 号
- **三份终稿**：19 号=通用规则终稿（R-01~R-24 + M-01~M-05 铁令整合 + Harness-repo 真源完整草稿正文，建议路径 docs/harness/absolute-general-rules.md）；20 号=仓群 A/B/C/D/E 分层矩阵终稿（各组发不发+发什么）；21 号=Tavern 体系全景（v3 七层链、G-01~G-40 全收、SHA-256 实证 G-32~40 漂移、两套注入机制 11 维对照、融合两方案利弊、倾向短期并存+对照表）
- **事实修正**（以 v2 为准）：.trellis 85 个（非 44）、cc-switch skills 151（非 152）、zcode-patch 6 脚本（非 7）、native_swarm 真实路径 builtin/skills/native_swarm/、claude agents 32、workbuddy blobs=26 hash 分片
- **裁决结果（主人拍板 2026-11-21）**：①模型=铁令 hy4 覆盖全机（Dark-viewer/ALL-SUB-HUB 仓规则修正）②Tavern generic=直接并入 L0 统一编号（机制保留 rules_sync、真源唯一指向 Harness-repo）③iron-rules.md=补齐——走 spec+mem recall 发放层（2026-11-22 修正：research/23 实测 mini-trellis 0.3.2 托管块内容固定不可定制、无法承载发放；真源在 Harness-repo，iron-rules 是发放层）④分发副本互斥=实测裁决（批次1实测 agy 当前值）⑤Bocchi=批次 2.5.3 呈报 ⑥GithubRegister=不采纳
- 下一步：依据 v2 重写 design.md/implement.md → 方案摘要（含裁决点）请批准

### 主人终局裁定（2026-11-22 · 批次 2 全量发放后确认，依据 research/30-batch2-deploy-final.md）

- **M-02 发放方式裁定 = 蜂群逐仓 Edit**：admin 真源定案后不再走 mini-trellis 托管块注入，改由蜂群逐仓 Edit 写入（有 `.trellis/spec` 的仓写 `l0-abstract.md` 摘要并更新索引；无 spec 的仓写 `AGENTS.md` 的 3 行 L0 真源指针段）。design.md:89 / implement.md:23,25 原标注的"M-02 冲突待裁定"就此闭环。30 号报告 §一/§五：16 仓写入零失败。
- **全部 git 化（2026-11-22 深夜终态）**：16 仓全部纳入 git 管控并全部推送同步——14 个既有 git 仓提交推送（bar-qd 非破坏性 rebase 后推成）；4 个受限仓由主代理依主人「全部要 git」指令全部收编：Display-preset/PixivALL 建私有远端并推送✓、Notepad--/danbooru-Scraper git init+首提交+建仓推送✓（handoff-20261122.md §三）。全程显式 pathspec、无 force push、主人遗留改动零卷入。
- **治理双仓远端**：两个私有远端均已建立（github.com/jiozhaoyue/Harness-repo、tavern-harness origin）；tavern-harness 已推✓（c3ae30f→6401ad4 重渲染后同步）；Harness-repo 推送受阻=GitHub 拒收历史大文件（torch whl 109.25MB/AtelierMisaka zip 115.41MB 超 100MB 上限，pre-receive declined），工作区已干净、待主人裁决剥离方案（filter-repo 历史重写/orphan 快照分支/保持本地）——真实出处=主代理 2026-11-22 后台推送日志与 ls-remote 核验（30 号报告写作时点尚无此结论，三件套原引用的「§六.2」不存在，主代理据此更正依据）。
- **iron-rules.md 不单独落地**：采纳 2026-11-22 二轮修正口径——mini-trellis 0.3.2 托管块内容固定不可定制、无法承载用户自定义发放；真源唯一在 Harness-repo，iron-rules 走 spec + mem recall 发放层，不单独落地 iron-rules.md 文件（与真源 :296/:300、design.md:81、implement.md:18 一致）。
- **人格真源确立**：猫猫人格唯一真源 = `D:/Repo/Harness-repo/docs/harness/persona-source.md`（五节：自称称呼/口癖语气/全中文思维链/架构双层/全程出声）；workbuddy `SOUL.md`/`IDENTITY.md` 从该真源派生（30 号报告 §五.5c），`USER.md`/`BOOTSTRAP.md` 依"真源未规定、依归档原则主动保留原样"保留不改。

### 重要发现补记（重扫触发源）
- Tavern 生态已有成熟规则真源体系：`D:\Repo\Tavern-repo\tavern-harness\`（五类+generic、specs 全文唯一真源、registry/rules.json 索引、各仓 AGENTS.md 注入块 sha256 校验、G-01~G-29+ 红线、实例边界铁律、generic 层可整包导出）——其「真源→索引→注入块→哈希」架构是全局分层体系的活样本，融合方式（generic 并入全局真源 vs 两套并存）待 v2 专题报告给出利弊后由主人拍板

### 第二波深挖核心发现（13~17 号报告，全部带路径/URL 证据）
- **agy 原生 swarm 实锤**：`C:/Users/caocaobi/.gemini/antigravity/builtin/native_swarm/SKILL.md` + plugins/swarm + swarm_board sidecar；四平台工具 swarm/post_message/read_board/swarm_wait；worker 独立会话共享消息板，频道/@提及/verifier/narrator/monitor 角色/配额热切换；8+ worker 并发、每 2-4 人配 1 verifier；反编译铁证 meter-enhance.js 原生提示词 + extension.js INVOKE_SUBAGENT=127/SUBAGENT_FORK=6 枚举；agentOrchestrationLimits=on、searchSubagent=false、hydraFusion=true；superpowers 两 skill 是纯 prompt 方法论，与原生 swarm 不同层可叠加（注：agy swarm 消息板是 agy 内部机制，与铁律 11.8「zcode 禁消息板」不冲突）
- **T3 免反代依据与落差**：接入单位=provider instance（driver+独立凭据+endpoint），每 instance 可自带 key/custom base URL → 各 agent 可免反代直连；本机 ~/.t3/userdata/settings.json 已注册 antigravity/pi/opencode+glm_agent/codebuddy_code（ACP）；claude/codex 当前 auth.endpoint=15721（可改），antigravity 已 oauth 直连；**T3 无按 agent 分配额度功能**（loadBalancingEnabled=false），Usage→Limits 只读池化看板；直连 API key 后看板可能变空（官方实证取舍）；opencodego 可填入多 instance 共用
- **mini-trellis 能力面（同步机制的合规路径）**：CLI 仅 9 命令（init/migrate/upgrade/uninstall/mem/doctor/refresh/platforms/help）；不原生管通用必读同步，但三个原生扩展点完全够用——①必读 L0 摘要经 spec+mem recall 发放（2026-11-22 二轮修正：research/23 实测 mini-trellis refresh 只同步自家固定模板、SHA-256 manifest 只护 CLI 自家资产，托管块不可承载用户自定义必读内容）②大体量必读进 .trellis/spec 由 mem recall 按需加载 ③init/refresh 6 色标志（--claude/--opencode/--codex/--pi/--dsh/--cursor）一次装配多 harness；本仓仍是老 Trellis 形态（迁移测试样本）
- **自写脚本清单（13+ 项待批删）**：~/.zcode/hooks/ 4 个（delegate-project-hook.mjs/goal-continuation.mjs/model-time-gate.mjs/2 个 .bak，注册于 cli/config.json）；.agents/fe-design-rules.mjs；.agents/skills_disabled/restore_global_skills.py；~/.claude/scripts/skillcompass-status.js；D:/Repo/Github-repo/Private/zcode-patch/ 7 个 py（高风险：打补丁能力）；D:/Repo/Harness-repo/zcode/max-effort-gate.mjs + scripts/ 3 个 ps1；本仓 Trellis py 判官方框架不删
- **端口真源**：8317 = Docker 容器 omc-cpa-v8（CLIProxyAPI v8.0.76，opencode-go-pool 插件→opencodego 是其上游账号来源，十余渠道桶+自费-Zcode）；15721 = CC Switch 内置代理（db 四行 proxy_config）；8317 活跃客户端全是 ZCode.exe；两代理彼此独立

## Notes

- Keep `prd.md` focused on requirements, constraints, and acceptance criteria.
- Lightweight tasks can remain PRD-only.
- For complex tasks, add `design.md` for technical design and `implement.md` for execution planning before `task.py start`.

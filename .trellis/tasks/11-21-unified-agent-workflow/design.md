# 跨harness统一agent工作流体系 · 总设计 v2

> 依据：prd.md 40 条定案 + **research/v2/ 21 份全文级重扫报告**（替换旧 17 份原料）。本 v2 版以 v2 实测为准（.trellis 85 个、native_swarm=builtin/skills/native_swarm/ 等）；不 rivet 任何 API 链接设置（定案 37）。

## 1. 总架构：三层规则体系

```
L0 绝对通用层（真源，全同步）   → Harness-repo/docs/harness/absolute-general-rules.md
L1 仓群层（同类项目通用）       → 治理 5 组骨架（v2/20 号矩阵），按组发放
L2 仓级（各仓自有 spec）        → 各仓 .trellis/spec（全机 85 个 .trellis、1288 份 spec，v2/18 号地图）
```

### L0 绝对通用真源（Harness-repo）
- 内容 = v2/19 号终稿草稿正文：**R-01~R-24 通用规则**（零臆测/10秒/diff/出声/问答/计划先行/适配器/授权门禁/前端/禁自测/全中文/推送/蜂群/凭据脱敏/mini-trellis 记忆层/复用思维/单一真源/事实先行/测试门禁）+ **M-01~M-05 主人铁令**（钉死hy4/禁自写脚本/API链接不动/zcode工作流蜂群/agy swarm 对等）+ **tavern-harness generic 40 条并入**（裁决②：与 R 系去重合并后统一编号）+ 分层发放说明。
- 落点：`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`（该目录已有 5 份同级治理文档，v2/09 号实测），git 管控。

### L1 仓群层（v2/20 号矩阵终稿）
| 组 | 发放 | 内容 |
| --- | --- | --- |
| A 配置枢纽（Harness-repo/trellis-card/Agent-repo PI/Azure/TG bot） | 不发放 | 自身为生产层 |
| B 全量注入 8 仓 | 发共性基线一份 | 禁写死模型名（模型归 L0）+项目契约留下层；项目自有规则写托管块外 |
| C 轻量 Trellis 8 仓 | 发共性基线一份 | 同 B；spec 密度梯度大（MNPDB 42 文件→PixivALL 占位） |
| D Tavern 生态 | 复用 tavern-harness registry | **先修 G-32~G-40 渲染漂移**（21 号 SHA-256 实证），再谈发放 |
| E 无配置 6 仓 | 不发放 | 仅 L0 经各 harness 原生托管块加载 |

组内技术栈细分：前端/Python/Rust/C#/Go/写卡（Bocchi card 类）。

## 2. 同步但隔离机制（双轨并存，禁自写脚本）

### 轨道一：spec 知识层 + mem recall（全局体系；23 号报告实测修正 2026-11-22）
- **实测修正（`research/23-mini-trellis-mechanism.md`）**：mini-trellis 0.3.2 的 refresh 仅同步自家固定模板资产（dist/templates/markdown/agents.md 写死、无占位符），SHA-256 manifest 为自家资产防护，**不存在用户自定义内容注入通道**——原「必读文本放托管块 + refresh 发放」不可行
- 发放主通道：L0 摘要+真源入口逐仓写入 `.trellis/spec/` + 更新 `index.md`，各 harness 经 mem recall 按需加载或原生加载读取；大体量必读同走 spec 知识层
- 六色标志平台装配能力保留（--claude/--opencode/--codex/--pi/--dsh/--cursor）；refresh 覆盖 Claude/Codex/OpenCode/Pi/DSH/Cursor，WorkBuddy/agy/Gemini 无发放能力（23 号实测）

### 轨道二：tavern-harness 注入（已收敛进全局，裁决②：直接并入）
- **内容并入**：generic 40 条并入 L0 真源统一编号；tavern 五类 spec 全文真源仍在 tavern-harness/specs/（类别专属部分不动），但通用层真源唯一指向 Harness-repo
- **机制保留**：rules_sync.py render→dry-run→apply→verify 管线继续用（成熟自动化，非自写脚本）；TAVERN-RULES 注入块内容改为从统一真源派生；`rules --verify` 纳入巡检
- **口径对齐**：G-30 免费模型条目按 M-01 钉死 hy4 重写（裁决①铁令覆盖全机）

### 各 harness 必读落位（定案 29/32，v2 修正路径）
| harness | 落位 | 机制 |
| --- | --- | --- |
| zcode | ~/.zcode/AGENTS.md + 项目 AGENTS.md 托管块 | 原生加载 |
| claude | ~/.claude/CLAUDE.md（托管块） | 原生加载 |
| codex / opencode | AGENTS.md 托管块 | 原生加载 |
| workbuddy | SOUL/IDENTITY 从人格真源派生；settings.json 引用 ~/.agents/skills/ 既有模式沿用（v2/05 号：136 条 preset、四件套 read_when 机制） | 原生加载 |
| agy | AppData/Roaming/Antigravity/User/ rules；**注意铁律0 在 agy 同样生效**（v2/04 号 GEMINI.md 实证排除 Claude 类的语义裁决见裁决点③） | 原生加载 |
| gemini CLI | ~/.gemini/GEMINI.md（托管块） | 原生加载 |

## 3. 蜂群工作流体系

### zcode = CreateWorkflow 工作流蜂群（禁裸 Agent 派发）
- 子代理模型钉死 `new-provider/opencodego/hy4-flash-free`（M-01；**v2 挖出的仓内模型冲突须主人裁决后修正各仓规则**——裁决点①）
- 4 个 SavedWorkflow 模板（global）：探查波/深挖波/红队波/清理波；红队重大必派小改抽查；重活 cron 排 23 点后/周末
- 本轮 v2 重扫工作流脚本（.zcode/workflow-drafts/全机重扫蜂群v2.dwf.ts）即探查波+深挖波原型

### agy = native swarm 对等蜂群平台
- 实锤入口（v2/06 号全文实证）：`C:/Users/caocaobi/.gemini/antigravity/builtin/skills/native_swarm/SKILL.md`（375 行）
- 四工具 swarm/post_message/read_board/swarm_wait；worker 配比铁律（每 piece 一 worker、每 2-4 worker 配 1 verifier、同文件双 worker 是要消除的失败模式）；频道规则（>8 worker 才拆）；配额热切换（swarm{action:model} 保留对话续跑）；narrator/monitor 角色；sidecar swarm_board 只读
- 与 zcode 蜂群对等，大型项目多代理并行（定案 34）

### T3 Code = 顶层指挥官（定案 33/37）
- 现有 ~/.t3/userdata 五个 providerInstance（antigravity/pi/opencode/glm_agent/codebuddy_code）+ claude/codex 走 15721 现状（v2/07 号全文实证，含 cc-switch.db 17 表、15721 四行 proxy_config）
- **API 链接一律不动**；delegate_task 派活、执行图、统一线程管理；T3 无按 agent 分额度功能，额度以主人亲授数据为准

## 4. 清理方案（一次授权分批，高危单独请批；批批 git 快照；删除走回收站/归档，禁直接删——G-08 红线）

| 批 | 内容 | 依据 |
| --- | --- | --- |
| 1 无风险 | 8 份 .bak 备份（v2/17 号 diff 实证均为旧代际：20261115-fe 缺第 13 节、20260815 仅 42 行）→ 先归档后删；default.rules 失效 2 条（otakuroom 路径不存在+PID 46360 无进程，其余 7 条有效保留）；~$ 锁文件、Temp *.tmp | v2/17 |
| 2 自写脚本（单独请批） | ~/.zcode/hooks/ 4 个（含 2 个 .bak）、fe-design-rules.mjs、restore_global_skills.py、skillcompass-status.js、zcode-patch/ 6 个 py（v2 修正：非 7 个，且存在硬编码符号/fail-open 风险）、Harness-repo max-effort-gate.mjs + 3 ps1 | v2/15/16 |
| 3 trellis 残留 | 旧技能/命令、85 个 .trellis 中确认收敛的、.claude.json trellis 键 | v2/18 |
| 4 规则落位 | 19 号草稿落盘 Harness-repo → spec+mem recall 发放（主通道，23 号实测修正）→ 各 harness 派生 | 本设计 |

本仓 trellis-card 保持完整 Trellis 形态（迁移测试样本）；官方框架脚本（Trellis py、CCG、impeccable）不删。

## 5. 裁决结果（主人已拍板，2026-11-21）

1. **模型冲突**：✅ 铁令覆盖全机——Dark-viewer（sonnet）、ALL-SUB-HUB（gemini-3-flash-preview）仓内规则修正为 hy4，全机唯一口径
2. **Tavern generic**：✅ 直接并入——generic 40 条并入 L0 真源统一编号，机制保留 rules_sync 管线、真源唯一指向 Harness-repo
3. **iron-rules.md**：✅ 补齐——走 spec+mem recall 发放层（2026-11-22 二轮修正：research/23 实测 mini-trellis 托管块内容固定不可定制、无法承载发放；真源在 Harness-repo，iron-rules 是发放层；与 prd.md:125/真源 :299/:300 口径一致）
4. **分发副本互斥**：✅ 已落地（2026-11-22）——探子实测 `research/22-agy-context-clamp.md`：**路径校正**，本裁决原括号所指 agent-host-config/settings 两 JSON 均无钳制键；实测裁决=组B「512K已改」生效（sha256 逐字节+manifest+shim 三重铁证），antigrivity 源为 11-14 时点时间线失同步；分发副本已修正（antigrivity/AGENTS.md:34 + antigrity SKILL.md:41,43 + 组B三份 SKILL.md:43 目标二进制与 needsRestart 补记，7 处读回校验）；distribute-agy-config.ps1 重新分发待请批。【终局确认 2026-11-22】"已落地"状态经 `research/30-batch2-deploy-final.md` §一/§六复核确认；残余 agy `.github/instructions` 派生因路径冲突（真源 §4.3:310 vs 本机 settings.json:33-35 实际读取键）待主人裁定，归收尾蜂群处理，非本裁决缺陷。
5. **Bocchi**：批次 2.5.3 呈报细目后处理
6. **GithubRegister**：不采纳（已定，无需处理）

## 6. 验收清单（清单制逐项）

- [x] L0 真源落盘 Harness-repo（19 号草稿正文）且 git 提交（local e66ac93+587ab89；tavern-harness 远端已推✓ c3ae30f→6401ad4；Harness-repo 远端已建、推送受阻=GitHub 100MB 大文件上限（历史 2 大文件），待主人裁决剥离方案——handoff-20261122.md §六）
- [x] 同步验证：改真源→蜂群逐仓写 spec+index→≥3 仓 L0 摘要文件内容哈希更新 + mem recall 精确 query 命中（--limit 保底）。M-02 冲突已闭环——主人 2026-11-22 裁定=蜂群逐仓 Edit，16 仓写入零失败、哈希与 mem recall 命中逐仓吻合（30 号报告 §一/§四/§五）
- [x] 隔离验证：各仓项目自有 spec 与 L0 摘要分文件存放，蜂群 Edit 只写 L0 摘要文件不碰项目自有 spec，仓内自有规则零覆盖（实施位置=批次 2.2，已执行：显式 pathspec、`git show` 仅新增行、主人遗留改动零卷入，见 30 号报告 §二.5/§四/§五）
- [x] 6 GUI 必读在场验证（人格+铁律+M-01~M-05）：6 类 harness 全局文件全部落地且带真源指针段（zcode/claude/codex/opencode/workbuddy/gemini，30 号报告 §四.6）；注：agy `.github/instructions` 派生因路径冲突待主人裁定，归收尾蜂群
- [x] tavern rules --verify 零漂移（G-32~40 重渲染后）→ 收尾蜂群已执行 render→dry-run→apply→verify：**13/14 zero drift**（FAIL 仅 ST-Switcher 目录既有缺失，targets.json create_missing=false，apply 前既有状态非本次回归），12 注入仓+tavern-harness 6401ad4 全部提交推送（32 号报告 §一）
- [ ] 残留清单归零（白名单外）→ 归批次 3，待主人逐批请批
- [ ] 自写脚本处理完毕（每项有主人批示）→ 归批次 3
- [x] 4 个 SavedWorkflow global 可跑（探查波实测）→ 四模板全部固化 global：recon-wave/deep-dive-wave 实跑✓（v2 重扫+第二波）、red-team-wave 两轮实跑✓、cleanup-wave 已固化待首跑；本行原「0.1-0.5 未完成」与 implement.md 批次 0 全勾矛盾就此修正（2026-11-22 主代理核验）
- [ ] 矩阵 11 维终稿归档 → 归批次 5
- [ ] T3 delegate_task 实测 ≥1 agent；agy native swarm 实测 ≥2 worker → 归批次 4

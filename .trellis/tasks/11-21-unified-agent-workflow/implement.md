# 跨harness统一agent工作流体系 · 执行计划 v2

> 前置：主人批准方案与 4 项裁决（design.md §5）→ `task.py start`。全程 CreateWorkflow 蜂群、子代理钉死 hy4、单命令≤10秒、禁自写脚本、API 链接不动、删除走回收站/归档（G-08）。

## 批次 0：模板库固化（无风险，先行）

- [x] 0.1 v2 重扫脚本提炼为探查波模板 → SaveWorkflow `探查波`（global）
- [x] 0.2 深挖波模板 → SaveWorkflow `深挖波`（global）
- [x] 0.3 红队波模板 → SaveWorkflow `红队波`（global）
- [x] 0.4 清理波模板（清单请批→git 快照→回收站删除→读回校验）→ SaveWorkflow `清理波`（global）
- [x] 0.5 每模板最小样例实测可跑（v2 重扫工作流 21/21 实跑验证模板库可跑，见 prd.md:122）

## 批次 1：L0 真源落盘（Harness-repo）

- [x] 1.1 19 号终稿草稿正文写入 `D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`
  - 注：19 号草稿 :267/:273/:275/:364 仍写旧托管块发放口径（已被 23 号实测证伪），重跑 1.1 时严禁照抄，以真源 :6/:299 当前口径为准（防回灌，2026-11-22 红队修正）
- [x] 1.2 裁决点①②③④结果写入真源（模型口径/融合方式/iron-rules/互斥陈述）
- [x] 1.3 zcode 全局 AGENTS.md 与真源对齐（含 iron-rules.md 缺位修复，路径=spec+mem recall 发放层，与 prd.md:125/design.md:81 二轮修正后口径一致）——已落地：头部第3行真源声明 + §12.5 派生副本口径改写两处良性变更，改前备份 `.bak-20261122` 在场（30 号报告 §五.5a）
- [x] 1.4 git 提交 Harness-repo（本地提交 e66ac93+587ab89；tavern-harness 远端已推✓；Harness-repo 远端已建、推送受阻=GitHub 100MB 大文件上限待主人裁决剥离方案，handoff-20261122.md §六）

## 批次 2：逐仓 spec+mem recall 发放与派生落位

- [x] 2.1 试点（MNPDB-website）：蜂群写手写 .trellis/spec L0 摘要文件+索引层更新→内容哈希对比→mem recall 精确 query 命中验证（--limit 保底）——机制实测完成（research/23）；M-02 已由主人裁定=蜂群逐仓 Edit，实发随批次 2 全量发放完成（30 号报告 §五批次三）
- [x] 2.2 隔离验证：L0 摘要为独立文件与项目自有 spec 互不覆盖，蜂群 Edit 仅写 L0 摘要文件——已执行：显式 pathspec 暂存、`git show` 仅新增行、主人遗留改动零卷入（MNPDB 124 项/PixivALL 71 项原样保留，30 号报告 §二.5/§五）
- [x] 2.3 B 组 8 仓 + C 组 8 仓批量发放（清理波/探查波模板编排，分片≤10秒）——M-02 冲突已闭环（主人 2026-11-22 裁定=蜂群逐仓 Edit）；16 仓写入零失败、11 个有远程仓提交同步，逐仓明细见 30 号报告 §五五批
- [x] 2.4 workbuddy SOUL/IDENTITY 从人格真源派生（~/.workbuddy/）——已完成：SOUL.md 69 行中文猫猫人格版、IDENTITY.md 24 行四字段填实，均从 persona-source.md 派生，改前备份在场（30 号报告 §五.5c）
- [ ] 2.5 agy rules 派生（AppData/Roaming/Antigravity/User/）→ 见收尾蜂群：30 号报告 §四.2.1 明确"未落地·主人点名"——Pubilc 全仓 `.github/instructions` 计数=0，真源 §4.3:310 落位路径与本机 settings.json:33-35 实际读取键冲突，须主人裁定；`distribute-agy-config.ps1` 不写该目录，须另设机制。非本批次缺陷，不虚勾
- [x] 2.6 gemini CLI GEMINI.md 托管块对齐——已完成：末尾第 41-43 行追加 L0-POINTER v1 指针段，两个原生块不变、未仿造 TRELLIS 块，改前备份在场（30 号报告 §五.5d）
- [ ] 2.7 6 GUI 各开会话验证必读在场（人格+铁律+M-01~M-05）→ 未实跑运行时 GUI：30 号报告 §四.2.5 明确"未启动任何 harness GUI、未跑 rules_sync/distribute 本体"，本轮为文档/配置层确证（6 类全局文件落盘且带真源指针段，见 §四.6），GUI 会话级验证待主人安排
- 回滚：各仓 git 快照 + 回收站归档（L0 摘要文件删除可逆；SHA-256 manifest 只护 CLI 自家资产与 L0 无关）

## 批次 2.5：Tavern 漂移修复与融合（裁决②后）

- [ ] 2.5.1 tavern-harness rules 重渲染：`rules_sync.py` render→dry-run→apply→verify，G-32~G-40/D-13~14 进入 generated 与注入块
- [ ] 2.5.2 口径对照表：G-30 免费模型 vs M-01 钉死hy4 等条目一一对应（存 Harness-repo docs/harness/）
- [ ] 2.5.3 Bocchi 修复（裁决⑤后）：critical_gates vs C-01/C-02 矛盾呈报；5 个 0 字节 spec 回填或声明悬空
- [ ] 2.5.4 `rules --verify` 纳入巡检清单

## 批次 3：清理（每子批先请批、先 git 快照、删除走回收站/归档）【待主人逐批请批，未启动】

> 状态（2026-11-22）：本批次全部保持未勾。30 号报告 §四.2 明确残留清理、自写脚本处理属"须主人裁定的未闭环项"，需主人逐批批准后执行，清理前 git 快照。

- [ ] 3.1 批 1 无风险项请批 → 执行（8 份 .bak 先归档、default.rules 失效 2 条、~$ 锁文件、Temp tmp）
- [ ] 3.2 批 2 自写脚本清单呈报 → 逐项批示 → 执行（hooks 4 个、fe-design-rules.mjs、restore 脚本、skillcompass-status、zcode-patch 6 py、Harness-repo max-effort-gate + 3 ps1）
- [ ] 3.3 批 3 trellis 残留分仓清单呈报 → 分批删（85 个 .trellis 核对、旧技能/命令、.claude.json trellis 键）
- [ ] 3.4 每子批读回校验 + 汇报
- 回滚：各批 git 快照 + 回收站可恢复

## 批次 4：T3 指挥官与 agy swarm 实测（不改任何 API 链接）【待主人安排，未启动】

> 状态（2026-11-22）：本批次全部保持未勾。30 号报告 §四.2.5 明确本轮未启动任何 harness GUI、未跑 T3 delegate_task / agy native swarm 运行时实测，属文档/配置层确证之外的运行时验证项。

- [ ] 4.1 T3 现有五 instance 确认（~/.t3/userdata/settings.json 只读）
- [ ] 4.2 T3 delegate_task 实测派活 ≥1 agent
- [ ] 4.3 agy native swarm 实测 ≥2 worker（builtin/skills/native_swarm/，read_board 验证）
- [ ] 4.4 结论回写 design.md §6 勾选

## 批次 5：矩阵终稿与经验沉淀【待主人，未启动】

> 状态（2026-11-22）：本批次全部保持未勾。prd.md 验收清单已将"功能矩阵归档"指向批次 5，30 号报告未覆盖矩阵终稿归档与 v2 报告经验落位，待主人安排。

- [ ] 5.1 11+12 号矩阵合并修订为 11 维终稿（含生态兼容度、剧变品牌剔除）
- [ ] 5.2 矩阵归档 Harness-repo（能力地图档案）
- [ ] 5.3 v2 21 份报告核心结论提炼进各 harness memory（分层经验落位）
- [ ] 5.4 Trellis 收尾：spec 更新、提交推送、任务树归档

## 验证命令

- 发放核验：逐仓 L0 摘要文件存在性 + 内容哈希 + mem recall 命中（--limit 保底）
- Tavern：`rules_sync.py --verify`（零漂移断言）
- 残留：清单逐项 ls 探测为空
- 模板：`CreateWorkflow saved` 最小样例

## 红队门禁

- 批次 2 / 2.5 / 3 完成后各派一轮红队波；批次 0/4 抽查

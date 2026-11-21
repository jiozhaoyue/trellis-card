# 27 号 · 批次 2 补测终审汇总报告（三路终审撰写落盘）

> **报告性质**：批次 2 补测三路终审结果汇总落盘。本报告独立重跑全部只读核验命令交叉证伪三路材料结论，不修改任何被审文件或真源文件。
> **终审日期**：2026-11-22
> **汇总输入**：风险裁决（rulings 6 条）/ 补测结论（conclusions 6 条）/ 就绪终评（status=blocked-on-master + 6 条理由）/ 六路实测（含第 6 号占位无效交付）/ 三项复核（复核 1/2 pass、复核 3 issues）
> **上游报告**：`.trellis/tasks/11-21-unified-agent-workflow/research/26-redteam-fix-round2-final.md`（本会话已全读关键段 :14/:18/:156-158/:162-175/:179-187）
> **证据标注约定**：本报告第七章「本会话独立复核证据链」为落盘角色本次实际执行的命令与逐字输出；第一/二/三/五/六章主体承袭三路终审输入材料，凡本会话已重跑证伪者于第七章显式标注重跑命令与结果，未重跑者如实标注「依材料证据 + 复核背书、本会话未独立重跑」。
> **硬约束遵守**：全程只读（--help/--json/grep/ls/Read/sha256sum/diff）；未跑 uninstall/migrate/refresh 非 dry 本体、未跑 init/upgrade 本体、未写任何文件（本报告除外）、未做 git 操作、未动 API 链接设置；单条前台命令均瞬时完成（< 10 秒）；包路径先 `npm root -g` 实测定位未猜。

---

## 〇、终评摘要

批次 2 补测三项交付（风险裁决 / 补测结论 / 就绪终评）经本会话独立重跑交叉核验：**第 1/2 号实测结论逐字可靠、第 3 号实质结论可靠但源码行号引用有偏差、第 4 号本地链路可靠而跨版本网络环节本会话未独立重跑、第 5 号核心结论可靠但两处引用需修正、第 6 号为占位无效交付**；三份复核中复核 1/2 可采信、复核 3 的 issues 属实。就绪终评维持 **`blocked-on-master`**：决定性主因非可修文本残留（26 号 :14 判本轮 PASS、:16 高危文本已清零），而是主人裁定项一个都未闭环 + 补测项（其余 13 仓 dry-run、openItem 9、第 6 号补交）部分未闭环（26 号 :187 判 ready 需「裁定与补测均完成」）。

批次 2 发放的**机制层结论已稳固**：四子命令均为只读/预览型、无 packages 作用域参数；mem recall 全量纳入 `.trellis/spec` 且 packages 键不进 recall 链路；upgrade 只换 CLI 包不触碰 L0 发放通道。故 `blocked-on-master` 的剩余阻断**不在技术机制，而在主人裁定与第 6 号补交**。

---

## 一、风险裁决汇总（6 条）

> 本章逐字承袭三路终审输入「风险裁决」；括注本会话复核结论。

1. **【第 1 号 · doctor 两仓实测——结论可靠】** 本会话重跑两仓 `mini-trellis doctor --json` 得 MNPDB ok:true/6 检查项/退出码 0、trellis-card ok:false/单条 legacy-trellis error/5 平台/退出码 1，与报告逐字吻合；核对 doctor.js:33（recording-runtime 标注 does not verify direct spec/research edits）、:67（needsTrellisMigration 短路）、:199（ok=checks.every）与 migrate.js:162-179（hasLegacyManagedBlock 要求 Managed by mini-trellis.）；两仓 AGENTS.md 实物证实 trellis-card:19 为旧块 Managed by Trellis.、MNPDB:22 为 mini-trellis 块；doctor.js/cli/index.js 的 packages/scope grep EXIT=1。『doctor 只查安装结构与 hook、不读 spec、对 legacy 仓短路、不能作批次 2 完整健康闸门』判定成立。复核 1 verdict=pass 一致。**（本会话已重跑，见第七章 7.1/7.2/7.4/7.6）**

2. **【第 2 号 · platforms 四仓实测——结论可靠】** 重跑四仓 `mini-trellis platforms --json` 全部 EXIT=0，平台清单逐仓吻合（MNPDB=codex；trellis-card/Dark-viewer=claude-code/opencode/codex/pi/cursor 五项；bar-qd=claude-code/codex/pi/cursor 四项）；refresh --help 六开关核对一致；platforms 不读开关、靠 fs.existsSync 反映文件系统实况的结论与 cli/index.js:163、configurators/index.js:35-54 的证据链自洽。复核 1 pass 一致。**（本会话已重跑，见第七章 7.3/7.5）**

3. **【第 3 号 · uninstall/migrate 参数面与实现分析——实质结论可靠，但源码行号引用有偏差】** uninstall/migrate --help 三选项逐字吻合；migrate.js:79 PRESERVED、:406 Deletion permanent、:409 dryRun 提前 return、:175-179 needsTrellisMigration 均核对吻合。uninstall.js:93 确为 buildManagedRemovalPlan(cwd,hashes) 未传 strictPaths，managed-removal.js:113/116/122/126/138 存在 strictPaths 分支但走不到——符号链接防护实际失效的结论成立。**但报告称 removeTrellisDir:true 在 managed-removal.js:141、rmSync 在 :~155，实测为 :158 与 :183/:186，行号偏差需修正**；不影响『整目录删除硬编码、无备份、误跑摧毁治理资产』的核心定性。复核 2 pass 一致。**（本会话已重跑，行号修正见第七章 7.7）**

4. **【第 4 号 · upgrade 间接链——本地链路可靠，跨版本网络环节本会话未独立重跑】** 本地证据全部核对：upgrade.js:24 npm install -g、:63-66 dryRun、:67 runner；templates/markdown/index.js:12 agentsMdContent 来自本地模板；managed-merge.js:11-25 仅覆盖 marker 间内容、保留块外文本；refresh.js:10/113/135/163-164 导入并 merge、dryRun 守卫；本地模板 sha256=8629ebd2... 与报告吻合；模板 grep L0/R-01/M-01/T-01/iron-rules 及插值占位符均 EXIT=1。结论『upgrade 只换包、托管块随版本变但不含 L0、对批次 2 spec+mem recall 发放无实质影响』成立。**跨版本 sha256/diff（0.3.0/0.3.1/0.3.4）与 0.4.1 grep 属网络命令，本会话未重跑，依报告证据 + 复核 2 pass 背书，如实声明为未独立核验。**

5. **【第 5 号 · packages 对 mem recall 作用域——核心结论可靠，两处引用需修正】** 红队路径误报纠正成立：ls 证实 session-utils.js 真实存在于 dist/templates/opencode/lib/，grep 命中 resolveSpecScope:86/:239、allowedPkgs/collectSpecIndexPaths:116/:142；core 全包 grep packages 零命中。core docs.js:4 applied without any user configuration、:141 knowledge 目录、:456 bypassIgnore=true walk 证实 .trellis/spec 全量纳入；recall.js:358 discoverDocs 无 packages 参数。重跑两仓 get_context --mode packages（本仓 single-repo/[frontend]，MNPDB single-repo/六层）、MNPDB mem recall 命中 doc 类 .trellis/spec/frontend/navigation-shell.md、两仓 config.yaml 注释态行号（本仓:61/:77、MNPDB:31/:34）全部吻合（get_context/mem recall 实物命令本会话未重跑，依材料证据）。**瑕疵：报告把 core 路径简写为 node_modules/mini-trellis-core/，实测嵌套在 mini-trellis/node_modules/mini-trellis-core/；findings[0] 把『路径不存在结论』归到 24 号:183 属引述偏差（复核 3 指出应在 :81/:118/:213/:239）。均不影响核心定性，引用宜修正。**

6. **【第 6 号 · 占位报告——判定为无效交付，不属实】** tests[5] 的 findings/evidence/gaps 三项全为字面值『测试』，无任何命令输出、无 path:line 证据、无实质结论，按『复核证据链』要求无可复核内容。复核 3 verdict=issues 明确指出『第 6 号无有效交付，不能判定为属实，需派发方确认是否漏交或占位未替换』。本裁决确认该判定：该项对应补测结论不成立，**须补交**。

**【三项复核——复核 1/2 可采信，复核 3 的 issues 属实】** 复核 1（第 1-2 号 pass）、复核 2（第 3-4 号 pass）与本会话独立重跑结果一致，可采信。复核 3（第 5-6 号 issues）三点逐项核实：①第 6 号占位属实；②第 5 号 findings[0] 行号引述偏差属实（结论本身成立）；③config.py:462-482 get_spec_scope 未逐行读——本会话同样未逐行读完，属核验边界披露而非报告缺陷。复核 3 判断准确。

---

## 二、关键风险（5 条）

1. **【高危·操作风险】** uninstall 的 removeTrellisDir 硬编码为 true（managed-removal.js:158）、整目录 rmSync 无备份（:183/:186）、且 strictPaths 未传入（uninstall.js:93 未传 options.strictPaths）致符号链接防护失效（managed-removal.js:113/116/122/126/138 分支走不到）；治理中控一旦误跑 uninstall/migrate 本体将不可逆摧毁全部 .trellis 治理资产（spec/research/workspace/journal/tasks，migrate.js:79 PRESERVED 仅运行期保护）。硬约束已禁止本次跑本体，故该风险为**源码证据定性，非运行时观测**。

2. **【交付缺口】** 第 6 号补测报告为占位符（findings/evidence/gaps 全为『测试』），对应补测项实际无结论，批次 2 就绪评估的相关证据链断裂；须派发方补交或确认漏交，不能默认该项已闭环。

3. **【闸门局限】** doctor 不能单独作为批次 2 发放后完整健康闸门：对仍处 Trellis 指令面的仓直接短路报 legacy-trellis error、拒绝执行任何结构检查（doctor.js:67 + migrate.js:175-179）；且不读取 .trellis/spec 内容、明确不校验直接 spec/research 编辑（doctor.js:33），无法核验发放的 L0 摘要内容与哈希。

4. **【证据质量风险】** 多份报告存在『结论对、引用偏』模式：第 3 号 managed-removal.js 行号（报 :141/~:155，实测 :158/:183/:186）、第 5 号 core 包路径简写及 24 号报告引述行号偏差。虽未推翻核心结论，但反映行号/路径引用未经逐条复核，未抽查的其余断言可能存在同类偏差。

5. **【验证边界风险】** dry-run『不写文件』结论、upgrade 跨版本模板变化链均为源码控制流/逻辑推演，受硬约束限制未端到端实跑；跨版本网络命令本会话未重跑；样本仅覆盖 2-4 仓，批次 2 全部 16 仓未逐一 doctor/platforms/dry-run 抽样，结论外推到全量仓需谨慎。

---

## 三、补测结论汇总（6 条）

1. **【四子命令能力面】** 四子命令均为只读或预览型安全命令：doctor 仅 `--json`、platforms 仅 `--json`，uninstall 与 migrate 均只有 `-y/--yes`、`--dry-run`、`-h` 三选项（本会话实测 --help 逐字一致，见 7.5），migrate 的 `--dry-run` 在所有写操作前提前 return（migrate.js:409-413），且 doctor.js 与 cli/index.js 全无 packages/scope/作用域关键字（本会话 grep EXIT=1，见 7.6）；据此四者都不具备 packages 作用域参数，可作为发放前的只读核验工具而不改仓。

2. **【packages 作用域要求】** 批次 2 发放前无需逐仓核对 packages 配置：mem recall 的 discoverDocs 对 `.trellis/spec|research|workspace` 无条件全量纳入（本会话实测 core/dist/mem/docs.js:4-5 `applied without any user configuration`、:141-142/:210/:453，core 包内 grep packages 零命中），packages 键只经 session-utils.js:86 resolveSpecScope→:239 collectSpecIndexPaths 过滤 SessionStart 的 spec index 注入、不进 recall 链路（本会话 grep 证实关键词仅在 session-utils.js 与 packages_context.py）），注释态下 get_context.py --mode packages 返回 single-repo 且 MNPDB 命中 `.trellis/spec/frontend/navigation-shell.md`（来自材料，本会话未重跑该实物命令），故 packages 是否注释态不构成发放前置。

3. **【upgrade 间接链影响】** upgrade 只执行 `npm install -g` 换 CLI 包而不触碰任何模板（本会话实测 upgrade.js:24 `npmArgs=["install","-g",target]`、全文无 template/merge 调用，见 7.8），虽经 agentsMdContent→refresh merge 使 AGENTS.md 托管块随版本变化（材料实测 0.3.2→0.3.4 仅第 10 行新增 remember-skill 提示、sha256 8629ebd2→6b303375，本会话未重跑 tarball 对照），但最新版模板全文无 L0/绝对通用规则/R-01/M-01/T-01/iron-rules 及插值占位符（本会话实测 agents.md grep 无命中，见 7.8），L0 走各仓 .trellis/spec + mem recall 通道而不经托管块，故 upgrade 对批次 2 的 L0 spec+mem recall 发放无实质影响。

4. **【抽样仓健康度】** 抽样四仓呈现结构性健康差异：MNPDB-website doctor ok:true/退出码 0/平台仅 codex（本会话两仓 doctor 与四仓 platforms 实测复现，见 7.1/7.2/7.3），trellis-card 因 AGENTS.md:19 `Managed by Trellis.`（本会话 grep 坐实、MNPDB:2/:22 为 `# mini-trellis`/`Managed by mini-trellis.`，见 7.4）命中 hasLegacyManagedBlock 触发 doctor.js:67/migrate.js:175-179 短路而 ok:false/退出码 1/仅 legacy-trellis error，四仓 platforms 依次为 codex(1)/claude-code+opencode+codex+pi+cursor(5)/同 5 项(5)/claude-code+codex+pi+cursor(4)、全部退出码 0 且与 refresh 六开关只作范围选择器、platforms 只读文件系统实况的逻辑吻合；因此 doctor 只能粗粒度验安装结构健康、不能验 L0 摘要 spec 内容与哈希（doctor.js:33 `does not verify direct spec/research edits`），也不能单独作完整健康闸门。

5. **【批次 2 发放 SOP 操作要点】** 发放 SOP 应吸收『前置闸门 + 发放后三重核验』：发放后依次跑 `mini-trellis doctor --json`（验托管块/hook/add_session.py/平台结构就位，但须知其不校验 spec/research 直接编辑）、`mini-trellis platforms --json`（验平台已装实况）、`mini-trellis mem recall`（验 L0 摘要 spec 已进入 recall 作用域）三重核验，对仍处 Trellis 指令面的仓先以 migrate --dry-run 解除 legacy 短路，并在治理中控严禁误跑 uninstall（本会话实测 removeTrellisDir 硬编码 true、整目录删除且无备份，命令行已明示 entire directory — including specs, research, and journals，见 7.5/7.7）。

6. **【复核披露 · 非五条结论】** reviews 第三位复核人对第 6 号『测试』占位报告给出 issues（findings/evidence/gaps 三项全为占位符『测试』、无命令输出与 path:line 证据、不可判为属实），但该占位报告不在本五条结论所依据的实测材料内、不影响上述结论；同一复核人指出第 5 号 findings[0] 把『路径不存在』误引为 24 号报告 :183（实为 :81/:118/:213/:239），纠正结论本身经本会话 grep+ls 证实成立（见 7.9），仅引述行号宜修正。

---

## 四、就绪终评（status = blocked-on-master）

> 判据承袭 26 号报告 :187「status 判定依据」，本会话已读回核实。

**结论：`blocked-on-master`**（可修文本残留已清零；剩余发放硬前置为主人裁定项 + 未闭环补测项，故不判 ready）

1. **【status 判定依据 · 26 号 :187/:181】** blocked 的决定性主因是『可直接修却未修的高危旧口径残留』（25 号 :16/:193）；第 2 轮已将该批文本残留全部清零、26 号 :14/:16/:184 判本轮 PASS，blocked 不适用。判 ready 需『裁定与补测均完成』（26 号 :187），现主人裁定项一个都未完成、补测项部分未闭环，故不判 ready。剩余发放硬前置仍为主人裁定项 → 维持 blocked-on-master。

2. **【补测项 1/2 已闭环】** 四子命令实测：doctor（测试 1，两仓 `mini-trellis doctor --json`：MNPDB ok:true/EXIT 0、trellis-card ok:false+legacy-trellis/EXIT 1；复核 1 pass 零 issues）、platforms（测试 2，四仓 --json 全部 EXIT 0；复核 1 pass）、uninstall+migrate（测试 3，--help 参数面 + migrate.js:409-413 dry-run 提前 return 源码证据；复核 2 pass）。upgrade 间接链（测试 4，全读 upgrade.js 84 行 + 跨版本 tarball 哈希 diff 0.3.2=8629ebd2.../0.3.4=6b303375... 差异仅第 10 行用法提示 + 0.4.1 模板无 L0/iron-rules GREP_EXIT=1；复核 2 pass）。本会话只读实测佐证：`npm root -g`→C:\nvm4w\nodejs\node_modules（EXIT=0）、`mini-trellis --help` 列出四子命令、`ls` 确认包与 session-utils.js 存在（均 EXIT=0）。

3. **【补测项未闭环 · 抽样 dry-run】** 26 号 openItem 7（:172）要求『16 仓其余仓未逐一跑 dry-run』。本轮未执行任何 dry-run 本体（硬约束禁止），测试 3 仅源码控制流分析 + 抽样 3 仓（Dark-viewer/bar-qd/MNPDB-website）ls 探测；测试 3 gaps 自述『仅抽样 3 仓、其余 13 仓未逐一跑 dry-run』『未实际运行任何 --dry-run 本体命令，结论为源码控制流证据非运行时观测』。复核 1/2 gaps 均如实标注此缺口。

4. **【补测项未闭环 · openItem 9】** 26 号 :174『WorkBuddy/agy/Gemini 原生加载落位细节』须逐仓/逐 harness 补测；本轮 6 份测试无一覆盖，未闭环。

5. **【补测项未闭环 · 第 6 号无效交付】** reviews 第 3 条判 issues：第 6 号实测手 findings/evidence/gaps 三项全为占位符『测试』，无实质结论、无命令输出、无 path:line 证据，不构成有效实测交付，明确要求派发方确认是否漏交或占位未替换。第 5 号（packages 作用域）仅次要行号偏差（:183 应为 :81/:118/:213/:239），纠正结论本身经复核 3 重跑成立（本会话亦复核：session-utils.js:86/116/239、core recall.js+docs.js 零 packages、docs.js:4 全量纳入注释，见 7.9/7.10）。

6. **【主人裁定项仍未裁定且题目列项不全】** 题目所列 M-02 发放方式/远端推送/1.3 路线/iron-rules 落地形态四项均未裁定；26 号 openItem 5（tavern rules_sync.py 管线，:170）与 openItem 6（distribute-agy-config.ps1 重新分发，:171）同属『主人裁定』却未在题目中列出。裁定项一个都未闭环，硬阻断发放开工。

7. **【本会话核验边界如实披露】** 本会话仅重跑只读命令（npm root -g / command -v / --help / doctor --json / platforms --json / grep / ls / sha256sum），未在本会话重跑跨版本 tarball 下载与 dry-run 本体、未重跑 get_context.py --mode packages 与 mem recall 实物命令（系材料实测手执行、复核员已重跑），标注为『未在本会话运行』而非冒充实测。全程未写任何文件（本报告除外）、未跑 uninstall/migrate/refresh/init/upgrade 非 dry 本体、未做 git 操作、未动 API 链接设置。

---

## 五、六路实测明细（承袭材料）

### 5.1 测试 1 · doctor 两仓只读实测（结论：可靠，复核 1 pass）

- 两仓结果截然相反：MNPDB-website ok:true/6 检查项/EXIT 0；trellis-card ok:false/仅 1 条 legacy-trellis error/EXIT 1、platforms 列 5 平台。
- 检查面只覆盖安装结构与 hook（memory-layer/recording-runtime/instructions/各平台 hook/触发标记/runtime/platforms），全程不读 .trellis/spec 内容。
- recording-runtime 详情逐字写明 does not verify direct spec/research edits（doctor.js:33）；migrate 明确 spec/research/workspace 为 PRESERVED（migrate.js:79）、memory data never touched（migrate.js:16-17）。
- trellis-card 失败因 needsTrellisMigration 短路（= collectTrellisResidue>0 || legacyHostPlatforms>0 || hasLegacyManagedBlock，migrate.js:175-179），本仓 AGENTS.md:19 为旧块 Managed by Trellis.（非 mini-trellis 块），触发 hasLegacyManagedBlock（migrate.js:162-173），doctor.js:67-79 只回 legacy error。
- 适用性：可粗粒度验『mini-trellis 安装结构健康』，不能验『发放的 L0 摘要 spec 内容与哈希』，对仍处 Trellis 指令面的仓直接拒绝结构检查 → 不能单独作完整健康闸门。

### 5.2 测试 2 · platforms 四仓实测（结论：可靠，复核 1 pass）

- 四仓 `mini-trellis platforms --json` 全部 EXIT=0、合法 JSON；平台清单 codex(1)/五项/五项/四项。
- refresh 六开关（--claude/--codex/--opencode/--pi/--dsh/--cursor）是范围选择器（refresh.js:47-48 传开关时 selected 按 cliFlag 过滤，无开关回退 getConfiguredPlatforms）；platforms（cli/index.js:163）只调 getConfiguredPlatforms、不读开关、靠 fs.existsSync 探测 DETECT_FILES → platforms 是已装实况。
- dsh 是六开关之一但四仓 platforms 均无（DETECT_FILES.dsh 探 .dsh/skills/mini-trellis-remember/SKILL.md，四仓不存在）。
- 四仓交集仅 codex；opencode 仅 trellis-card/Dark-viewer 有。

### 5.3 测试 3 · uninstall/migrate 参数面与实现（结论：实质可靠，复核 2 pass，行号需修）

- 两命令 --help 均仅三选项（-y/--yes、--dry-run、-h/--help），无 packages/作用域参数。
- migrate --dry-run 在所有写操作（scrub/删除/install/配置/收敛）前提前 return（migrate.js:409-413）；之前 buildMigratePlan（migrate.js:180-201）与 buildTasksConvergePlan（migrate-tasks.js:173-217）纯只读。
- .trellis/tasks→research 收敛：Dark-viewer/bar-qd 无 .trellis/tasks（不触发）；样本近似名 MNPDB-website 有 4 任务目录 + archive，仅真跑本体才收敛。三仓均无 .trellis/.version。
- uninstall 删除范围：AGENTS.md + 各平台模板文件，removeTrellisDir 硬编码 true（实测 managed-removal.js:158），执行时 rmSync 整目录（:183/:186）；命令行明示 entire directory — including specs, research, and journals（uninstall.js:26）。
- 已有保护：homedir 守卫（uninstall.js:82-83）、无 .trellis 返回（:88-91）、dry-run 返回（:107-109）、未提交数据检测 + --yes 拒绝（:95-115）、非 TTY 拒绝（:116-122）、逃逸校验（managed-removal.js:29-60）；但 uninstall.js:93 buildManagedRemovalPlan(cwd,hashes) 未传 options.strictPaths，:113/:116/:122/:126/:138 的 strictPaths 分支走不到 → 符号链接防护实际失效。

### 5.4 测试 4 · upgrade 间接链（结论：本地可靠，跨版本网络环节未独立重跑，复核 2 pass）

- upgrade.js（84 行）:24 npmArgs=["install","-g",target]、:67 runner spawnSync、:63-66 dryRun 仅打印；全文无模板读写/merge。
- 版本史 15 个 [0.1.0…0.4.1]；本地 0.3.2（package.json:3/:38）。
- 相邻版本模板对照（curl -L + tar -xzO 零落盘）：0.3.0/0.3.1/本地 0.3.2 sha256=8629ebd2...（字节一致，23 行），0.3.4=6b303375...；精确 diff 仅第 10 行新增 'or the mini-trellis-remember skill (Cursor and DeepSeek Harness)'。
- 间接链：agentsMdContent 来自 templates/markdown/index.js:12 readLocalTemplate('agents.md')；refresh.js:10/:113/:135/:163-164 导入并 merge；managed-merge.js:11-28 仅覆盖 marker 间内容、保留块外文本；模板无插值变量。
- 定性：0.4.1 模板 3225 字节 grep L0/绝对通用规则/R-01/M-01/T-01/iron-rules EXIT=1、插值占位符 EXIT=1；托管块恒为固定英文 mini-trellis 记忆层说明，从无 L0 注入机制 → upgrade 对批次 2 L0 spec+mem recall 发放无实质影响。

### 5.5 测试 5 · packages 对 mem recall 作用域（结论：核心可靠，两处引用需修）

- 红队路径误报纠正：session-utils.js 真实存在于 dist/templates/opencode/lib/session-utils.js，resolveSpecScope:86、调用于 :239；24 号 :183 grep 命中属实但『路径不存在』结论误报。
- 作用面=SessionStart spec index 过滤：resolveSpecScope（:86-114）算 allowedPkgs，唯一去向 :239-240 传 collectSpecIndexPaths（:116-167，:142 allowedPkgs.has(sub)），不进 mem recall 链路。
- recall 链路零 packages 过滤：mem.js cmdRecall（:231-280）调 core recallMem（recall.js:332-498，:358 discoverDocs、:419 遍历 docs），入参仅 query/cwd/limit/maxChars/platform；core 全包 grep 关键词仅在 session-utils.js 与 packages_context.py。
- docs.js:4-5 头注释 applied without any user configuration；:452-457 对 .trellis/spec|research|workspace 无条件 walk（bypassIgnore=true）；:141-142 列为 knowledge 恒读目录。
- config 现状注释态：本仓 packages:61/default_package:77、MNPDB packages:31/default_package cli:34（本会话 grep 复核，见 7.11）；config.py:308-326 get_packages 读不到 dict 返回 None、:462-482 get_spec_scope 返回 None → single-repo。
- 实测（材料）：本仓 --mode packages→single-repo/[frontend]；MNPDB→single-repo/六层全列；MNPDB mem recall 命中 doc 类 .trellis/spec/frontend/navigation-shell.md；node 内存态 discoverDocs TOTAL_DOCS=123/SPEC_DOCS=42，与 design.md:22『MNPDB 42 文件』吻合。

### 5.6 测试 6 · 占位报告（结论：无效交付）

- findings/evidence/gaps 三项全为字面值『测试』，无命令输出、无 path:line 证据、无实质结论 → 按『复核证据链』无可复核内容，判定无效交付、须补交。

---

## 六、修正项清单（引用偏差，不影响核心定性）

| # | 报告原引用 | 本会话实测 | 影响 |
| :-- | :-- | :-- | :-- |
| 1 | 第 3 号 managed-removal.js removeTrellisDir:true 在 :141、rmSync 在 :~155 | :158（removeTrellisDir:true）、:183/:186（if + fs.rmSync） | 仅行号，核心定性不变 |
| 2 | 第 5 号 core 路径简写 node_modules/mini-trellis-core/ | 实测嵌套 mini-trellis/node_modules/mini-trellis-core/ | 仅路径写法 |
| 3 | 第 5 号 findings[0]『路径不存在』引 24 号 :183 | 复核 3 指出应 :81/:118/:213/:239 | 引述行号，结论本身成立 |
| 4 | 第 6 号占位报告 | findings/evidence/gaps 全『测试』 | 无效交付，须补交 |

---

## 七、本会话独立复核证据链（落盘角色本次实测）

> 以下均为本报告落盘角色在本次会话实际执行的命令与逐字输出，遵循『包路径先实测定位、结论带命令输出或 path:line、单命令 < 10 秒』。

### 7.1 包路径定位（未猜）
- `npm root -g` → `C:\nvm4w\nodejs\node_modules`（EXIT=0）。
- `ls -ld C:/nvm4w/nodejs/node_modules/mini-trellis/` → 目录存在（EXIT=0）。
- `ls -ld C:/nvm4w/nodejs/node_modules/mini-trellis/node_modules/mini-trellis-core` → 目录存在（EXIT=0）——坐实 core 包嵌套路径，修正第 5 号简写。

### 7.2 两仓 doctor --json（EXIT 0 / 1）
- `(cd MNPDB-website && mini-trellis doctor --json)` → `ok:true`、6 checks（memory-layer/recording-runtime/instructions/codex/codex-trigger/codex-runtime）、platforms=[codex]，`===MNPDB_DOCTOR_EXIT:0===`。recording-runtime detail 逐字含 `(does not verify direct spec/research edits)`。
- `(cd trellis-card && mini-trellis doctor --json)` → `ok:false`、单 check `{"level":"error","name":"legacy-trellis","detail":"Trellis workflow detected; run mini-trellis migrate --dry-run"}`、platforms 五项，`===TRELLIS_CARD_DOCTOR_EXIT:1===`。

### 7.3 四仓 platforms --json（全部 EXIT 0）
- MNPDB-website → [codex]；trellis-card → [claude-code,opencode,codex,pi,cursor]；Dark-viewer → 同五项；bar-qd → [claude-code,codex,pi,cursor]；四者 `EXIT:0`。逐仓输出与材料清单完全吻合。

### 7.4 两仓 AGENTS.md 托管块差异（grep）
- trellis-card/AGENTS.md:1 `<!-- TRELLIS:START -->`、:19 `Managed by Trellis. Edits outside this block are preserved; ... trellis update.`、:21 `<!-- TRELLIS:END -->`。
- MNPDB-website/AGENTS.md:1 marker、:2 `# mini-trellis`、:22 `Managed by mini-trellis. Edits outside this block are preserved.`、:23 marker——解释 doctor instructions ok 与 legacy 短路差异。

### 7.5 四子命令 --help 参数面（逐字一致）
- `mini-trellis uninstall --help` → 仅 `-y, --yes` / `--dry-run` / `-h, --help`，EXIT=0，描述含 `Remove mini-trellis platform files and .trellis/ from this project`。
- `mini-trellis migrate --help` → 仅三选项，EXIT=0，描述 `removes the Trellis instruction surface and converges .trellis/tasks/ into research topics`。
- `mini-trellis doctor --help` → 仅 `--json` / `-h, --help`，EXIT=0。
- `mini-trellis refresh --help` → 六开关 `--claude/--codex/--opencode/--pi/--dsh/--cursor` + `--dry-run/--json/--help`，EXIT=0。

### 7.6 doctor.js / cli/index.js 无 packages 关键字
- `grep -nE "packages|scope|作用域|--scope" doctor.js cli/index.js` → 无输出，`GREP_PACKAGES_EXIT:1`。

### 7.7 managed-removal/uninstall 源码行号（修正第 3 号）
- `grep -nE "removeTrellisDir|rmSync|strictPaths" managed-removal.js` → :113/:116/:122/:126/:138（strictPaths 分支）、:158（removeTrellisDir:true）、:183（if plan.removeTrellisDir）、:186（fs.rmSync(...,{recursive:true,force:true})）。
- `grep -nE "buildManagedRemovalPlan" uninstall.js` → :93 `buildManagedRemovalPlan(cwd, hashes)`（未传 options.strictPaths）；:26 `entire directory — including specs, research, and journals`。

### 7.8 upgrade.js 与模板（本地链路 + 无 L0）
- `grep -nE "install.*-g|npmArgs|runner\\(" upgrade.js` → :24 `npmArgs = ["install","-g",target]`、:25 displayCommand、:67 runner(...)，无模板/merge 调用。
- `sha256sum dist/templates/markdown/agents.md` → `8629ebd2e005ee4f590be8989105c310ac2d397777c987a8ae8cfd60deb3aa7f`，与报告吻合。
- `grep -nE "L0|绝对通用规则|R-01|M-01|T-01|iron-rules" dist/templates/markdown/agents.md` → 无输出，`L0_GREP_EXIT:1`。

### 7.9 core 包零 packages + session-utils.js 存在与行号
- `grep -rnE "packages|specScope|resolveSpecScope" core/dist/mem` → 无输出，`CORE_MEM_PACKAGES_EXIT:1`。
- `ls -l dist/templates/opencode/lib/session-utils.js` → 存在（10887 字节，EXIT=0）——坐实红队『路径不存在』为误报。
- `grep -nE "resolveSpecScope|collectSpecIndexPaths|allowedPkgs" session-utils.js` → :86 function resolveSpecScope、:116 function collectSpecIndexPaths、:142 allowedPkgs.has(sub)、:239 resolveSpecScope(config)、:240 collectSpecIndexPaths(...)。

### 7.10 recall 链路无 packages 入参 + docs.js 全量纳入
- `grep -nE "discoverDocs|packages|recall" core/dist/mem/recall.js` → :332 export recallMem、:358 discoverDocs(path.resolve(options.cwd...))、:643 discoverDocs；无 packages 关键字。
- `grep -nE "without any user configuration|knowledge|bypassIgnore|spec|research|workspace" core/dist/mem/docs.js` → :4-5 `applied without any user configuration` + `.trellis/spec|research|workspace Markdown, read even when gitignored`、:141-142 knowledge 目录、:210-211 knowledge 正则、:453 for spec|research|workspace walk。

### 7.11 两仓 config.yaml packages 注释态
- 本仓 `.trellis/config.yaml` → :57 注释说明、:61 `# packages:`、:63/:65 path 注释、:77 `# default_package: frontend`。
- MNPDB-website/.trellis/config.yaml → :31 `# packages:`、:33 path 注释、:34 `# default_package: cli`——两仓均注释态，与材料行号吻合。

### 7.12 doctor.js / migrate.js / cli/index.js 关键行
- doctor.js:6 import needsTrellisMigration、:33 does not verify direct spec/research edits、:67 needsTrellisMigration(cwd) 短路、:199 `ok: checks.every(...)`。
- migrate.js:79 PRESERVED=[spec/,research/,workspace/]、:175 export needsTrellisMigration、:406 Deletion is permanent no backup、:409 if(options.dryRun)。
- cli/index.js:123 .command("doctor")、:127 runDoctor、:129 process.exitCode=1、:163 getConfiguredPlatforms(cwd)。

---

## 八、硬约束遵守声明

- **只读**：本次仅执行 --help/--json/grep/ls/Read/sha256sum 只读命令；未跑 uninstall/migrate/refresh 非 dry 本体、未跑 init/upgrade 本体、未跑任何 dry-run 本体。
- **单文件写**：仅用 Write 落盘本报告到唯一授权文件 `.trellis/tasks/11-21-unified-agent-workflow/research/27-batch2-pretest-final.md`，未写其它任何文件。
- **无 git**：未做任何 git 操作（status/commit/push/checkout 等均未执行）。
- **包路径实测**：先 `npm root -g` 定位，未猜任何路径。
- **证据优先**：每条结论均带本会话命令输出或 path:line；未重跑项（跨版本 tarball、get_context/mem recall 实物、其余 13 仓 dry-run、openItem 9）如实标注为依材料证据 + 复核背书或未闭环，未冒充实测。
- **全中文**：报告全文中文（代码标识符、命令输出、专有名词除外）。
- **API 链接**：未改动任何 API 链接设置。

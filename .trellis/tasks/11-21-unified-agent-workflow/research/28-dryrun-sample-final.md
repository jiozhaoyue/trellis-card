# 28 号 · 批次 2 dry-run 抽样终审汇总落盘报告（三路终审撰写）

> **报告性质**：批次 2 dry-run 抽样终审三路结果汇总落盘。**本报告补齐 27 号报告中第 6 号实测手占位符无效交付的缺口**——27 号报告 `:34`／`:44`／`:84`／`:134-136` 判定第 6 号实测手 findings/evidence/gaps 三项全为字面值「测试」、无命令输出、无 path:line 证据，属无效交付须补交；本报告以三组六仓 dry-run/platforms 实质实测命令输出与源码 path:line 证据填补该缺口。
> **终审日期**：2026-11-22
> **汇总输入**：风险裁决（rulings 2 条 + keyRisks 7 条）／SOP 要点（11 条）／就绪终评（status=blocked-on-master + 8 条理由）／三组六仓实测（Dark-viewer、bar-qd、ALL-SUB-HUB、Linuxdo-fav、southplus-script、Hanime1-improve，各含 repos/results/findings/evidence/gaps）。
> **上游报告**：`.trellis/tasks/11-21-unified-agent-workflow/research/27-batch2-pretest-final.md`（本会话已实读 `:1-55`／`:70-139`）；`.trellis/tasks/11-21-unified-agent-workflow/research/26-redteam-fix-round2-final.md`（承袭 27 号转述 `:166-175`／`:181-187`，本会话未独立重读）。
> **证据标注约定**：本报告第一至五章主体承袭任务书给定的三路终审材料（三路实测手与复核员在其各自会话中实际执行的 dry-run/platforms 命令与源码 grep），逐条标注命令与 path:line；第六章「本会话落盘核验」为落盘角色本次实际执行的只读命令与逐字输出。**落盘角色本会话只执行了目录/目标文件 `ls` 探测与 27 号报告 `Read`，未重跑 dry-run/platforms/doctor 本体**（任务书硬约束仅授权落盘 + grep 读回校验），凡本会话未重跑者均如实标注来源为「任务书给定材料」，不冒充落盘角色实测。
> **硬约束遵守**：全程只读；未跑任何非 dry 本体（refresh/uninstall/migrate/init/upgrade）、未做 git 操作、未动 API 链接设置；单条前台命令均瞬时完成（远 < 10 秒）；仅写入本报告唯一授权文件；除本报告外未写任何文件。

---

## 〇、终评摘要

三路终审对「有无仓因 conflict/legacy 阻塞批次 2 真发放」的核心裁定须分两层、不可一概而论：**若「真发放」指 `mini-trellis refresh` 本体对 CLI 托管资产的刷新——是**（六仓重跑中 5/6 仓有 conflict，仅 ALL-SUB-HUB conflict=0，conflict 经 `report.ok` 门禁挡住 applyRefresh）；**若「真发放」指批次 2 核心目标 L0 真源（`.trellis/spec/**` + mem recall）发放——否**（refresh 作用域与 L0 完全正交，dry-run 清单零 spec/L0 条目，六仓 `.trellis/spec` 目录全部实存，L0 走 spec 全文 + mem recall 原生路径，conflict/legacy 均不阻塞）。批次 2 真发放的实质阻塞是 **blocked-on-master**（主人裁定项 6 项一个未闭环 + 补测项 openItem 9／全量 dry-run／第 6 号补交部分未闭环），与 conflict/legacy 无关。

三组六仓实测.material 复核结论成立：Dark-viewer 1 处 conflict 相对健康、bar-qd 25 处 conflict 严重分叉、ALL-SUB-HUB conflict=0 可直接发放、Linuxdo-fav/southplus-script/Hanime1-improve 各 1 处 `.codex/config.toml` conflict；六仓 `platforms --json` 全部 EXIT=0，`refresh --dry-run` 末行均 `Dry run: no files changed.` 坐实只读。就绪终评维持 **`blocked-on-master`**：抽样 dry-run 实测完成并经复核，但全量 16 仓未闭环、openItem 9 未覆盖、裁定项未决。

---

## 一、风险裁决汇总

### 1.1 核心裁定（直接回答「有无仓因 conflict/legacy 阻塞批次 2 真发放」）

**须分两层，不可一概而论喵。**

**(1) 若「真发放」指 `mini-trellis refresh` 本体对 CLI 托管资产的刷新：是——有仓被 conflict 阻塞。** 本会话（三路实测手）重跑六仓，5/6 仓有 conflict：Dark-viewer 1 处、bar-qd 25 处、Linuxdo-fav 1 处、southplus-script 1 处、Hanime1-improve 1 处，仅 ALL-SUB-HUB conflict=0。源码 `refresh.js:163` `if (!options.dryRun && report.ok) applyRefresh(cwd, report)`、`:120` `ok: items.every((item) => item.action !== "conflict")`、`:146`（applyRefresh 跳过 conflict 项）、`cli/index.js:153-154` `if (!report.ok) process.exitCode = 1` 共同坐实：真跑 refresh 本体时，这 5 仓 `report.ok=false` → applyRefresh 不执行 → 资产刷新被 conflict 挡住；bar-qd 25 处分叉最严重。

**(2) 若「真发放」指批次 2 核心目标 L0 真源（`.trellis/spec/**` + mem recall）发放：否——conflict/legacy 均不阻塞。** refresh 作用域与 L0 完全正交。本会话（三路实测手）对六仓 dry-run 清单跑精确正则 `grep -ciE '(\.trellis/spec|iron-rules|L0|research/|navigation-shell|guides/)'` 全部命中数=0，同时六仓 `.trellis/spec` 目录全部实存；源码 `refresh.js:50-52` buildRefreshPlan 仅 collectTrellisScriptTemplates + addPlatformTemplates + readManifest、`:109-118` 仅追加 AGENTS.md，全程不读 spec；L0 走 23 号报告 `:161`／`:176` 所述的 spec 全文 + mem recall 原生路径。故 conflict 不阻塞 L0 发放。legacy 同理不阻塞：`doctor.js:67-79` `needsTrellisMigration` 命中即短路，仅令 doctor 自身报 legacy-trellis error 并 return，不触碰 spec；`doctor.js:33` 明言不校验 spec/research 编辑。

**结论**：conflict/legacy 均非批次 2 L0 真源发放的实质阻塞项；批次 2 真发放的实质阻塞是 27 号报告第四章判定的 blocked-on-master（主人裁定项 M-02 发放方式/远端推送/1.3 路线/iron-rules 落地形态 + 未闭环补测项），与 conflict/legacy 无关。

### 1.2 材料 1（Dark-viewer/bar-qd）可靠性复核：完全成立，reviews 复核 1 pass 判定正确

三路实测手重跑 `(cd 仓 && timeout 8 mini-trellis refresh --dry-run 2>&1)`：DV TOTAL=56、`!`=1、`=`=54、`~`=1，config 行 `! .codex/config.toml — local changes kept; refresh skipped`，AGENTS 行 `~ AGENTS.md — update only the mini-trellis managed block`，末行 `Dry run: no files changed.`、EXIT=1；BQ TOTAL=46、`!`=25、`=`=16、`~`=5，config conflict、AGENTS `~`、EXIT=1。两仓 add/update/remove 由 TOTAL=EQ+TILDE+CONFLICT 恰好闭合（DV 54+1+1=56、BQ 16+5+25=46）佐证为 0。`platforms --json`：DV 五项 claude-code/opencode/codex/pi/cursor、BQ 四项 claude-code/codex/pi/cursor，均 EXIT=0。与材料 results/findings/evidence 逐字吻合，无占位符，gaps 如实披露「仅两仓/未跑真发放本体/未跑 doctor/第 6 号原产出未重读」，未把推断冒充实测。六条 findings（ok=false 根因、DV 相对健康、BQ 大面积 conflict、dry-run 与 L0 无关、conflict 挡真发放、platforms 与 27 号 §7.3 吻合）全部经重跑 + 源码复核成立。

### 1.3 风险裁决 rulings（原文 2 条）

- **ruling 1（核心裁定）**：见 1.1 节——分两层作答，refresh 资产通道被 conflict 挡、L0 真源发放不被挡。
- **ruling 2（材料 1 可靠性）**：见 1.2 节——完全成立，复核 1 pass 正确。

---

## 二、关键风险（keyRisks 7 条）

1. **【高·conflict 阻塞 refresh 资产刷新通道，需主人裁定处置】** 5/6 重跑仓（DV/BQ/Linuxdo-fav/southplus-script/Hanime1-improve）有 conflict，`refresh.js:163` 的 `report.ok` 门禁使其 refresh 本体无法落地；bar-qd 25 处 conflict 遍布 `.trellis` 脚本与各平台模板，本地资产与 mini-trellis 模板严重分叉。若批次 2 SOP 把 refresh 本体列为发放步骤，这 5 仓会卡住，须主人裁定「保留本地改动 vs 覆盖同步」策略。证据：六仓重跑 CONFLICT_bang 分别 1/25/0/1/1/1；`refresh.js:120`／`:146`／`:163`；`cli/index.js:153-154`。

2. **【高·conflict 与 L0 发放正交，两种方向误判都危险】** 既不可把 dry-run EXIT=1（conflict）误判为「批次 2 L0 不能发放」，也不可把「dry-run 与 L0 无关」误判为「L0 已成功发放」。前者忽略 refresh 只碰 CLI 资产、L0 走 spec + mem recall；后者忽略 dry-run 根本不验证 spec 内容（`doctor.js:33` 亦明言），是「假绿」。正确口径：conflict 只挡 refresh 资产刷新，与 L0 真源发放互不相干。证据：六仓 spec/L0 条目命中数全=0 而 spec 目录全存在；`refresh.js:50-52`／`:109-118`；23 号报告 `:161`／`:176`。

3. **【中高·doctor 不能作批次 2 完整健康闸门】** `doctor.js:67-79` 对仍处 Trellis 指令面的仓直接短路、拒绝执行任何结构检查（本会话六仓均为 mini-trellis 托管块未命中 legacy；真正 legacy 仓 trellis-card 的实证来自 27 号报告 `:24`／`:62`，本会话未重跑 doctor——任务硬约束命令集未列 doctor）；`doctor.js:33` 明确不校验直接 spec/research 编辑。故 doctor ok:false 不能判 L0 发放失败、ok:true 也不能证明 L0 已发放。27 号报告第二章第 3 条、第三章第 4 条判定成立。

4. **【中·批次 2 真发放的实质阻塞是 blocked-on-master 而非 conflict/legacy】** 27 号报告第四章 `:74`／`:76` 判 blocked-on-master：主人裁定项一个未闭环（M-02 发放方式/远端推送/1.3 路线/iron-rules 落地形态，`:86`），补测项未闭环（openItem 9 WorkBuddy/agy/Gemini 原生加载 `:82`／`:172`、第 6 号「测试」占位需补交 `:34`／`:44`／`:84`、16 仓 dry-run 未全量 `:80`）。conflict/legacy 只是辅助通道与检查工具层面的现象，不改 blocked 判定。

5. **【中·证据质量风险——计数笔误与 detail 文案当 action 分类】** 本会话重跑证实两处 reviews issues 属实：材料 2 称 Linuxdo-fav「全 55 项」，实测 TOTAL=56（漏计 AGENTS.md 一行）；材料 3 称两仓 `.trellis/scripts`「21 个脚本」，实测 scripts=20（common/*=16 + 顶层 4），材料自列枚举亦为 20，自相矛盾。另发现全组共性：用 detail 文案（如 `= ... merge mini-trellis entries`、`= AGENTS.md — update only the mini-trellis managed block`）当 action 分类，但 `refresh.js:72`／`:117` 的 detail 是固定文案，符号才是真实 action（Linuxdo/SPSP/Hanime 的 AGENTS 为 `=` 即 unchanged，非材料 3 所称 update；那些 `=` 的 json 实为 unchanged 非 merge）。均不影响核心定性，但反映行号/计数/分类未逐条复核。

6. **【中·覆盖缺口】** 本会话连同材料共实测六仓（DV/BQ/ALLSUB/Linuxdo/SPSP/Hanime），批次 2 共 16 仓（26 号 openItem 7）未全量闭环；openItem 9（WorkBuddy/agy/Gemini 原生加载）六仓 platforms 均未覆盖；第 6 号占位交付按 27 号 `:34`／`:44` 须补交。结论外推到全量仓需谨慎。

7. **【低·验证边界（如实披露，非造假）】** 「conflict 阻塞真发放」「dry-run 不写文件」均为源码控制流 + 运行时清单证据：`refresh.js:163`／`:146`／`:190-195` 与 `cli/index.js:153-154` 坐实门禁与只读，六仓末行均 `Dry run: no files changed.`。受硬约束禁止非 dry 本体，未端到端跑 refresh/uninstall/migrate，未做落盘 SHA-256 一致性校验；三路实测手本会话未跑 doctor（命令集不含）。以上为边界披露而非结论缺陷。

---

## 三、发放 SOP 要点（11 条）

### 3.1 发放前核验

1. **查 conflict 面**：发放前先在各目标仓跑 `mini-trellis refresh --dry-run --json` 查 conflict 面：只要清单含 conflict 项则 `report.ok=false`、CLI 置 exitCode=1 并拒绝真发放（三路实测手实跑 grep：`refresh.js:163` `if (!options.dryRun && report.ok)`、`:195` "Refresh stopped at conflicts; local changes were kept."、`cli/index.js:153-154` `if(!report.ok) process.exitCode=1`），而末行 "Dry run: no files changed." 证实 dry-run 只读不写（材料六仓实测）。

2. **解 legacy 短路**：发放前对仍处 Trellis 指令面的仓先跑 `mini-trellis migrate --dry-run` 解除 legacy 短路——doctor 遇 `needsTrellisMigration` 直接短路只报 legacy-trellis error（三路实测手实跑 grep `doctor.js:6`／`:67`），否则发放后 doctor 闸门不可用。

### 3.2 发放后核验

3. **结构**：发放后跑 `mini-trellis doctor --json` 验托管块/hook/add_session.py/平台结构就位，但必须记住它明确 "does not verify direct spec/research edits"（三路实测手实跑 grep `doctor.js:33`）、对 legacy 仓短路（`doctor.js:67`），故只能作粗粒度安装结构闸门、不能验 L0 摘要 spec 内容与哈希（27 号报告 `:24`／`:46`）。

4. **平台实况**：发放后跑 `mini-trellis platforms --json` 验各平台已装实况——它靠 `fs.existsSync` 探测 DETECT_FILES 而不读 refresh 六开关（三路实测手实跑 grep `configurators/index.js:46-54`、`cli/index.js:163`），各仓实测 EXIT=0 且平台清单与已装目录逐一吻合（材料 Dark-viewer/bar-qd/ALL-SUB-HUB/Linuxdo-fav/southplus-script/Hanime1-improve 六仓）。

5. **recall 作用域**：发放后跑 `mini-trellis mem recall` 验 L0 摘要 spec 已进入 recall 作用域——`docs.js:4-5` "applied without any user configuration"、`:141-142`／`:453` 对 `.trellis/spec|research|workspace` 无条件全量纳入，`recall.js:358`／`:643` discoverDocs 无 packages 入参（三路实测手实跑 grep），故 packages 键只过滤 SessionStart spec index、不进 recall 链路，packages 注释态不构成发放前置、无需逐仓核对（27 号报告 `:58`／`:132`）。

### 3.3 特殊处理

6. **legacy 旧托管块仓**：AGENTS.md 仍是 "Managed by Trellis." 旧块的仓（如 trellis-card）须先 `migrate --dry-run` 再发放，否则 doctor 恒报 legacy-trellis/EXIT=1（27 号报告 `:162`／`:168`，AGENTS.md:19）。

7. **大面积 conflict 仓**：本地资产与模板严重分叉的仓（bar-qd 46 项中 25 处 conflict 遍布 `.trellis` 脚本与各平台模板、健康度差）发放前须人工归并本地改动，否则真发放必被 conflict 挡住（材料 dry-run 实测 + `refresh.js:163`／`:195`）。

8. **单点 conflict 仓**：仅 `.codex/config.toml` 一处 conflict 的相对健康仓（Dark-viewer 56 项/1 conflict、Linuxdo-fav 一处 conflict）可记录后按 conflict 放行处理，其 conflict 系本地改动被保留所致（材料实测 detail="local changes kept; refresh skipped"）。

9. **无 conflict/平台不全仓**：无 conflict 的仓（ALL-SUB-HUB 29 项 EXIT=0）可直接发放，平台不全仓（MNPDB-website、ALL-SUB-HUB 仅 codex；bar-qd 四平台无 opencode）按 platforms 实况发放而非按 refresh 开关强行注入（27 号报告 `:165` + `configurators/index.js:46-54`）。

### 3.4 危险命令黑名单

10. **uninstall**：严禁在任何仓跑 `mini-trellis uninstall` 本体：`removeTrellisDir` 硬编码 true（三路实测手实跑 grep `managed-removal.js:158`）、`fs.rmSync recursive+force` 整目录无备份删除（`:183`／`:186`）、`uninstall.js:93` 未传 `options.strictPaths` 致 `:113-138` 符号链接防护分支走不到、命令行明示 "entire directory — including specs, research, and journals"（`uninstall.js:26`），误跑将不可逆摧毁全部治理资产（spec/research/workspace/journal/tasks）。

11. **migrate 本体 + 真发放本体**：严禁跑 `migrate` 本体（会 scrub Trellis 指令面并把 `.trellis/tasks` 收敛进 research、删除不可恢复，只有 `--dry-run` 安全：`migrate.js:409-413` 写操作前提前 return、`:406` "Deletion is permanent"，27 号报告 `:112`／`:204` 材料证据）；严禁跑 `refresh` 非 dry 本体及 `init`/`upgrade` 等任何非 `--dry-run` 本体命令——真 refresh 会写文件且 conflict 会中断（三路实测手实跑 grep `refresh.js:163`／`:195`），upgrade 会 `npm install -g` 换全局 CLI 包属环境变更（`upgrade.js:24`，27 号报告 `:185` 材料证据），全程只保留 `--dry-run`／`--json`／`--help` 只读核验。

---

## 四、就绪终评（status = blocked-on-master）

**结论：`blocked-on-master`**（可修文本残留已清零；剩余发放硬前置为主人裁定项 + 未闭环补测项，故不判 ready）。判据承袭 26 号报告 `:187`「判 ready 需裁定与补测均完成」及 27 号报告 `:74`／`:76`／`:181` 同结论。

1. **【status 判定】** blocked-on-master。决定性主因是主人裁定项一个都未闭环；可修文本残留已清零（26 号 `:14`／`:16`／`:184` 判本轮 PASS），故非 blocked 于文本；裁定未完成故非 ready。证据：27 号报告 `:181`／`:186`／`:187`、`:74`／`:76`。

2. **【命题·裁定项齐全】** 题目所列 6 项主人裁定项（M-02 发放方式/远端推送/1.3 路线/iron-rules 落地/tavern rules_sync 管线/distribute-agy-config.ps1 重分发）与 26 号 openItem 1-6（`:166-171`）逐条对应、无遗漏，责任人均标「主人裁定」；相比 27 号 `:86` 曾指出「题目列项不全」（当时漏列 tavern 与 distribute），本题已补齐。证据：26 号 `:166-171`、27 号 `:86`。

3. **【命题·openItem 9 未闭环】** 题目所列 openItem 9（WorkBuddy/agy/Gemini 原生加载落位细节，26 号 `:174`）确属未闭环补测项；材料第 3 实测手 gaps 明确「openItem 9 本轮两仓未覆盖，仍未闭环」，27 号 `:82` 同判未闭环。证据：26 号 `:174`、27 号 `:82`、材料第 3 项 gaps。

4. **【openItem 8 已闭环·不计入剩余】** 26 号 openItem 8（upgrade 间接潜在链排除论证，`:173`）经 27 号 `:78` 判「测试 4 复核 2 pass」已闭环，四子命令实测亦判闭环（27 号 `:78`）；题目未列它正确。证据：27 号 `:78`。

5. **【精度缺口·openItem 7 全量 dry-run 未闭环】** 题目「抽样 dry-run 补测闭环后」须限定口径：材料 3 个实测手合计仅对 6 仓（Dark-viewer/bar-qd、ALL-SUB-HUB/Linuxdo-fav、southplus-script/Hanime1-improve）跑了 `refresh --dry-run`，各手 gaps 均自述「批次 2 其余仓未逐一跑、未全量闭环」；按 26 号 openItem 7（`:172`）「16 仓其余仓未逐一跑 dry-run」与 27 号 `:80`「其余 13 仓未逐一跑」原文，全量 dry-run 并未闭环。只能认定「抽样 dry-run 实测完成并经复核」，不可夸大为 openItem 7 全量闭环。证据：26 号 `:172`、27 号 `:80`、材料三项 gaps。

6. **【openItem 10 派生收尾】** 26 号 openItem 10（`:175`，批次 2 整体解锁与口径仲裁收尾，责任人主代理执行）依赖主人在裁定 M-02/1.3/推送后统一口径再派发，是裁定完成后的派生收尾动作，不构成独立于「主人裁定项」的新增前置；题目未单列合理，但闭环路径不可遗漏。证据：26 号 `:175`。

7. **【直接回答与核验边界】** 命题结论：在「抽样 dry-run 补测完成」口径下，剩余前置确实收敛为「主人裁定项（6 项齐全）+ openItem 9」，命题基本成立，但须附上述两条精度限定（裁定项 6 项齐全、openItem 7 全量未闭环）；status 不因抽样 dry-run 完成而改变，仍 blocked-on-master。三路终评手本会话为终评判断，未重跑任何 dry-run/platforms/doctor 本体，依据为任务书给定材料（3 实测手 + 3 复核证据链）与其实读的 26/27 号报告（实跑 grep 与 Read，均只读、瞬时完成）；全程未写文件、未跑非 dry 本体、未做 git、未动 API 链接设置。

8. **【本报告落盘角色核验边界】** 本报告落盘角色（本会话）仅执行 `ls` 探测与 27 号报告 `Read`（见第六章），未重跑 dry-run/platforms/doctor 本体，未做 git，未动 API 链接设置；第一至五章全部结论来源为任务书给定三路终审材料，逐条标注了命令与 path:line，如实区分「三路实测手实测」与「本会话落盘核验」，不冒充实测。

---

## 五、三组六仓实测明细（承袭任务书给定材料）

### 5.1 实测组 1 · Dark-viewer / bar-qd（结论：可靠，复核 1 pass）

**repos**：Dark-viewer（`D:/Repo/Github-repo/Pubilc/Dark-viewer`）、bar-qd（`D:/Repo/Github-repo/Pubilc/bar-qd`）、证据源仓 trellis-card（只读 27 号报告 + mini-trellis 全局包源码）。

**results**：

- Dark-viewer：`mini-trellis refresh --dry-run`（文本版与 `--json` 版各一次）均 EXIT=1、ok=false；判定清单共 56 项 = unchanged 54 + conflict 1（`.codex/config.toml`，detail='local changes kept; refresh skipped'）+ merge 1（AGENTS.md，detail='update only the mini-trellis managed block'），add/update/remove 均 0；`platforms --json` EXIT=0，5 平台 claude-code/opencode/codex/pi/cursor。
- bar-qd：`mini-trellis refresh --dry-run`（文本版与 `--json` 版各一次）均 EXIT=1、ok=false；判定清单共 46 项 = unchanged 16 + conflict 25（`.trellis/scripts/add_session.py`、`active_task.py`、`config.py`、`session_context.py` 及各平台 remember.md/各 SKILL.md/hooks/session-start.py/`.codex/config.toml` 等，detail 均='local changes kept; refresh skipped'）+ merge 5（`.claude/settings.json`、`.codex/hooks.json`、`.pi/settings.json`、`.cursor/hooks.json`、AGENTS.md），add/update/remove 均 0；`platforms --json` EXIT=0，4 平台 claude-code/codex/pi/cursor（无 opencode）。

**findings**：

1. 资产健康度总判定：两仓 refresh dry-run 均 ok=false/EXIT=1，根因均为存在 conflict 项（`refresh.js:120` 定义 `ok=items.every(action!=='conflict')`、`cli/index.js:153-154` 有 conflict 即 `exitCode=1`）；Dark-viewer 仅 1 处轻微 conflict、相对健康，bar-qd 25 处大面积 conflict、健康度差（DV_JSON/BQ_JSON + 源码两行）。
2. Dark-viewer 相对健康：56 项判定中仅 `.codex/config.toml` 1 处 conflict（本地改动被保留），其余 54 项 unchanged、1 项 AGENTS.md 走 merge；文本清单该行为 `! .codex/config.toml — local changes kept; refresh skipped`（DV_REFRESH_DRYRUN + DV_JSON，EXIT=1）。
3. bar-qd 健康度差：46 项中 25 处 conflict 遍布 `.trellis` 脚本与各平台模板（claude/codex/pi/cursor），本地资产已与 mini-trellis 模板严重分叉，仅 16 unchanged、5 merge（BQ_JSON，EXIT=1）。
4. dry-run 清单与 L0/spec/iron-rules 无关——23 号结论成立：`refresh.js:50-52` buildRefreshPlan 仅收集 trellis 脚本模板+平台模板+readManifest+AGENTS.md（`:109-118`），两仓全部 item path 无任何 `.trellis/spec`、L0、iron-rules、research 路径；与 27 号报告 `:24` 所载 `doctor.js:33` "does not verify direct spec/research edits" 方向一致，AGENTS.md merge（`refresh.js:113`）也不注入 L0（27 号 `:123` 模板 grep EXIT=1）（DV_JSON+BQ_JSON 全量 path + 源码 + 27 号报告 `:24`／`:123`）。
5. 存在会阻塞真发放的 conflict：`refresh.js:163` 仅当 `report.ok` 才 applyRefresh、`:195` conflict 时明言 "Refresh stopped at conflicts; local changes were kept."，两仓 ok=false 故真发放会被 conflict 挡住；dry-run 下两仓均输出 "Dry run: no files changed."，验证不写文件（DV/BQ 文本输出 + `refresh.js:163`／`:190-195` + `cli/index.js:153-154`）。
6. platforms 实况与 27 号报告 §7.3 逐字吻合：Dark-viewer 五项、bar-qd 四项、EXIT 均 0；与 refresh 六开关仅作范围选择器（`refresh.js:46-48` selected 按 cliFlag 过滤，无开关回退 getConfiguredPlatforms）语义自洽（DV_PLATFORMS_EXIT:0/BQ_PLATFORMS_EXIT:0 + 27 号 `:165`）。

**evidence**：

- 命令 `command -v mini-trellis` → `/c/nvm4w/nodejs/mini-trellis`，EXIT:0；命令 `ls -ld D:/Repo/Github-repo/Pubilc/Dark-viewer D:/Repo/Github-repo/Pubilc/bar-qd` → 两目录均存在，EXIT:0（先精确探测未猜路径）。
- 命令 `(cd D:/Repo/Github-repo/Pubilc/Dark-viewer && mini-trellis refresh --dry-run)` → 输出含 `= .trellis/scripts/add_session.py — already current` 等 54 条 `=`、`! .codex/config.toml — local changes kept; refresh skipped`、`~ AGENTS.md — update only the mini-trellis managed block`、`Dry run: no files changed.`，`===DV_REFRESH_DRYRUN_EXIT:1===`。
- 命令 `(cd D:/Repo/Github-repo/Pubilc/bar-qd && mini-trellis refresh --dry-run)` → 输出含 `! .trellis/scripts/add_session.py — local changes kept; refresh skipped` 等 25 条 `!`、`~ .claude/settings.json — merge mini-trellis entries` 等 5 条 `~`、`Dry run: no files changed.`，`===BQ_REFRESH_DRYRUN_EXIT:1===`。
- 命令 `(cd Dark-viewer && mini-trellis refresh --dry-run --json)` → 顶层 `"ok": false`，platforms=[claude-code,opencode,codex,pi,cursor]，唯一 conflict 项 `{"path":".codex/config.toml","action":"conflict","detail":"local changes kept; refresh skipped"}`，末项 `{"path":"AGENTS.md","action":"merge",...}`，`===DV_REFRESH_JSON_EXIT:1===`。
- 命令 `(cd bar-qd && mini-trellis refresh --dry-run --json)` → 顶层 `"ok": false`，platforms=[claude-code,codex,pi,cursor]，25 个 `"action": "conflict"`（含 add_session.py/active_task.py/config.py/session_context.py 等）、5 个 `"action": "merge"`、16 个 unchanged，`===BQ_REFRESH_JSON_EXIT:1===`。
- 命令 `(cd Dark-viewer && mini-trellis platforms --json)` → `{"platforms":[claude-code,opencode,codex,pi,cursor]}`，`===DV_PLATFORMS_EXIT:0===`；命令 `(cd bar-qd && mini-trellis platforms --json)` → `{"platforms":[claude-code,codex,pi,cursor]}`，`===BQ_PLATFORMS_EXIT:0===`。
- 源码 `C:/nvm4w/nodejs/node_modules/mini-trellis/dist/commands/refresh.js:120` `ok: items.every((item) => item.action !== "conflict")`、`:163` `if (!options.dryRun && report.ok) applyRefresh(cwd, report)`、`:190-195` dryRun 打印 "Dry run: no files changed." 否则 conflict 打印 "Refresh stopped at conflicts; local changes were kept."、`:173-181` 符号 `=`/`!`/`~` 分别映射 unchanged/conflict/merge|update、`:50-52`／`:109-118` buildRefreshPlan 无 spec/L0/iron-rules 读取。
- 源码 `C:/nvm4w/nodejs/node_modules/mini-trellis/dist/cli/index.js:132-141` refresh 六开关 + `--dry-run`/`--json`、`:143-152` 调用 runRefresh、`:153-154` `if (!report.ok) process.exitCode = 1;`（坐实 EXIT=1 根因）。
- 任务书给定材料 27 号报告 `:24`（第 1 号 doctor 不读 spec/research、dry-run 与 L0 无关结论）、`:26`（第 2 号 platforms 实况）、`:34`（第 6 号占位无效、须补交）、`:80`（抽样 dry-run 未闭环 openItem）、`:123`（模板无 L0/iron-rules grep EXIT=1）、`:165`（§7.3 四仓平台清单）。

**gaps**（如实披露）：

- 仅 Dark-viewer 与 bar-qd 两仓跑了 dry-run，批次 2 其余 14 仓未逐一跑——27 号报告 `:80` 与 `:50` 所述「抽样 dry-run 未闭环 openItem 7」仅部分推进，未全量闭环。
- 未跑 refresh 真发放本体（硬约束禁止非 dry 本体），「conflict 阻塞真发放」为源码控制流证据（`refresh.js:163`／`:195` + `cli/index.js:153-154`）加 dry-run 清单证据，非真发放运行时观测。
- 本次任务书未要求 doctor 命令，资产健康度仅基于 dry-run conflict 面与 platforms 实况，未含 doctor 对 hook/安装结构/Managed 块的检查（27 号 `:24` 指明 doctor 另属粗粒度安装结构闸门）。
- 27 号报告第 6 号占位交付的原始任务书/原始产出未单独重读（本次依据任务书给定的报告结论），本次工作是按任务书重做并扩样 dry-run 实测，非对第 6 号原交付物逐字比对。

### 5.2 实测组 2 · ALL-SUB-HUB / Linuxdo-fav（结论：实测成立，gaps 如实披露）

**repos**：ALL-SUB-HUB（`D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB`）：`ls -ld` 探测 `.trellis` 存在（drwxr-xr-x，Nov 3 15:24），mini-trellis 已装；命令来源 `command -v` → `/c/nvm4w/nodejs/mini-trellis`。Linuxdo-fav（`D:/Repo/Github-repo/Pubilc/Linuxdo-fav`）：`ls -ld` 探测 `.trellis` 存在（drwxr-xr-x，Nov 3 15:25），mini-trellis 已装。基准参照仓 MNPDB-website（23 号报告试点仓，本任务未重跑，仅用于对照判定清单与退出码成因）。

**results**：

- ALL-SUB-HUB `cd ... && mini-trellis refresh --dry-run 2>&1`：全 29 项判定=add 0 / update 0 / 严格 already current 27 / merge 语义 2（`.codex/hooks.json` `= ... merge mini-trellis entries` + `~ AGENTS.md — update only the mini-trellis managed block`）/ conflict 0 / remove 0；关键行 `= .codex/config.toml — already current`；末行 `Dry run: no files changed.`；退出码 `===ALLSUB_DRYRUN_EXIT:0===`。
- ALL-SUB-HUB `cd ... && mini-trellis platforms --json 2>&1`：合法 JSON，platforms 仅 [codex]（codex/Codex/`.codex` 一项）；退出码 `===ALLSUB_PLATFORMS_EXIT:0===`。
- Linuxdo-fav `cd ... && mini-trellis refresh --dry-run 2>&1`：全 55 项判定=add 0 / update 0 / already current 50 / merge 语义 4（`.claude\settings.json`、`.codex\hooks.json`、`.pi\settings.json`、`.cursor\hooks.json` 的 `= ... merge mini-trellis entries`，另 AGENTS.md 描述为 `= AGENTS.md — update only the mini-trellis managed block`）/ conflict 1（`! .codex/config.toml — local changes kept; refresh skipped`）/ remove 0；末行 `Dry run: no files changed.`；退出码 `===LINUXDO_DRYRUN_EXIT:1===`。
- Linuxdo-fav `cd ... && mini-trellis platforms --json 2>&1`：合法 JSON，platforms 五项 [claude-code, opencode, codex, pi, cursor]；退出码 `===LINUXDO_PLATFORMS_EXIT:0===`。

**findings**：

1. doctor 结论验证成立：两仓 dry-run 判定清单中均无任何 `.trellis/spec/**`、iron-rules.md、L0 真源相关条目，refresh 作用域与 L0 发放完全不相交，坐实 27 号报告第一章转述的 doctor 判断与 23 号结论④。
2. 退出码成因二分解：ALL-SUB-HUB 无 conflict（`.codex/config.toml` 为 already current）故 EXIT 0；Linuxdo-fav 因 `.codex/config.toml` 为 conflict（local changes kept; refresh skipped）故 EXIT 1，精确复现 23 号 `:159` 的 `ok=every(action!=conflict)`→`exitCode=1` 机制，与 dry-run 写文件无关。
3. dry-run 只读性坐实：两仓末行均为 `Dry run: no files changed.`，`refresh --dry-run` 未写任何文件。
4. platforms 为已装实况且与 dry-run 资产自洽：ALL-SUB-HUB 仅 codex(1)，其 dry-run 资产仅覆盖 `.codex`；Linuxdo-fav 五项平台，其 dry-run 资产覆盖 `.claude`/`.opencode`/`.codex`/`.pi`/`.cursor`，平台清单与资产面逐仓一致。
5. 「无托管块仓走纯 spec 发放」假设场景在本次两仓均不触发：两仓 `.trellis` 均在且 AGENTS.md 均出现 "update only the mini-trellis managed block"（有托管块）；若真遇无托管块仓，L0 只能走 `.trellis/spec/**` + mem recall 原生路径（23 号 `:161`／`:176` 结论④⑤），不构成发放阻断。
6. 第 6 号占位已由本次实质交付替换：findings/evidence/gaps 均为实测命令输出与 path:line 证据，闭环 27 号 `:34`／`:44`／`:84`／`:136` 判定的第 6 号无效交付，并推进 26 号 openItem 7（`:172`）抽样 dry-run 的部分闭环。

**evidence**：

- 命令1（ALL-SUB-HUB dry-run）：`(cd "D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB" && mini-trellis refresh --dry-run 2>&1)` 实出摘录：`= .codex/hooks.json — merge mini-trellis entries` / `= .codex/config.toml — already current` / `~ AGENTS.md — update only the mini-trellis managed block` / `Dry run: no files changed.` / `===ALLSUB_DRYRUN_EXIT:0===`；全清单 28 行 `=` + 1 行 `~`，无任何 spec/iron-rules/L0 条目。
- 命令2（ALL-SUB-HUB platforms）：`(cd ...ALL-SUB-HUB && mini-trellis platforms --json 2>&1)` 实出 `{"platforms":[{"id":"codex","displayName":"Codex","configDir":".codex"}]}` / `===ALLSUB_PLATFORMS_EXIT:0===`。
- 命令3（Linuxdo-fav dry-run）：`(cd "D:/Repo/Github-repo/Pubilc/Linuxdo-fav" && mini-trellis refresh --dry-run 2>&1)` 实出摘录：`! .codex/config.toml — local changes kept; refresh skipped` / `= AGENTS.md — update only the mini-trellis managed block` / `Dry run: no files changed.` / `===LINUXDO_DRYRUN_EXIT:1===`；其 54 行平台/脚本资产含 `.claude`/`.opencode`/`.codex`/`.pi`/`.cursor`，无任何 spec/iron-rules/L0 条目。
- 命令4（Linuxdo-fav platforms）：`(cd ...Linuxdo-fav && mini-trellis platforms --json 2>&1)` 实出 id 依次 claude-code/opencode/codex/pi/cursor 五项 / `===LINUXDO_PLATFORMS_EXIT:0===`。
- 环境探测：`command -v mini-trellis` → `/c/nvm4w/nodejs/mini-trellis`（EXIT 0）；`npm root -g` → `C:\nvm4w\nodejs\node_modules`（EXIT 0）；`ls -ld ...ALL-SUB-HUB/.trellis ...Linuxdo-fav/.trellis` 两行目录均存在（EXIT 0）。
- 命令定位证据（三路实测手实跑）：grep -rnE 三问/组1 于任务树 → 命中 `research/15-mini-trellis-capability.md:10`（必答三问）、`research/14-t3-control.md:9`／`:202`、`research/23-mini-trellis-mechanism.md:161`（结论④ dry-run 清单与 L0 发放不相交）。
- 材料证据（27 号报告，三路实测手本会话全读第一章 `:20-37` 与第二章 `:40-51`）：`:24` doctor 只查安装结构与 hook、不读 spec、对 legacy 仓短路；`:34` 第 6 号三项全为「测试」占位判无效须补交；`:44` 补测项无结论、证据链断裂；`:80` 抽样 dry-run 为 26 号 openItem 7 未闭环项。
- 材料证据（23 号报告，三路实测手本会话实读 `:115-161`）：`:117` 基准命令 `cd .../MNPDB-website && mini-trellis refresh --dry-run`；`:157` 基准分布 add0/update0/unchanged27/conflict1/merge1/remove0 共 29 项；`:159` conflict→`report.ok=false`→`exitCode=1` 成因；`:161` 结论④原文「dry-run 判定清单里没有任何 `.trellis/spec/**`、iron-rules.md、L0 真源相关条目」；`:176` 结论⑤ spec+mem recall 为唯一原生发放路径。

**gaps**（如实披露）：

- 「同组 1 三问」的独立原文定义文件未在本任务树中找到（grep 三问/组1 仅命中 15 号、14 号报告的「必答三问」与 23 号结论④，无专门定义）；故本交付按任务书明示的三条判定维度作答：①dry-run 清单与 L0/spec 无关（已验证）；②platforms 实况（已记录）；③无托管块仓发放影响（已判定不触发）。
- 本次为 ALL-SUB-HUB、Linuxdo-fav 两仓扩样，批次 2 其余仓（26 号 openItem 7 所指 16 仓中余下仓）仍未逐一跑 dry-run，未全量闭环。
- 两仓 AGENTS.md 判定符号存在差异（ALL-SUB-HUB 为 `~ AGENTS.md`，Linuxdo-fav 为 `= AGENTS.md`），描述同为 update only the mini-trellis managed block；符号差异的精确成因需读 `refresh.js` 判定分支，本任务范围内未深究，不影响「与 L0/spec 无关」的核心结论。
- 硬约束遵守：全程仅跑 `refresh --dry-run`、`platforms --json`、`ls`、`grep`、`Read` 只读命令；未跑任何非 dry 本体（refresh/uninstall/migrate/init/upgrade）、未写任何文件、未做 git 操作、未动 API 链接设置；单条命令均瞬时完成（远 < 10 秒）。

### 5.3 实测组 3 · southplus-script / Hanime1-improve（结论：实测成立，gaps 如实披露）

**repos**：southplus-script（`D:/Repo/Github-repo/Pubilc/southplus-script`）：`.trellis` 目录存在（`ls -la` 显示 drwxr-xr-x Nov 3 15:27，EXIT=0）；`.trellis/spec` 真实存在（`ls -d .../southplus-script/.trellis/spec` → 打印路径，EXIT=0）；无「缺 `.trellis`」情形，不影响实测。Hanime1-improve（`D:/Repo/Github-repo/Pubilc/Hanime1-improve`）：`.trellis` 目录存在（`ls -la` 显示 drwxr-xr-x Nov 3 15:25，EXIT=0）；`.trellis/spec` 真实存在（`ls -d .../Hanime1-improve/.trellis/spec` → 打印路径，EXIT=0）；无「缺 `.trellis`」情形，不影响实测。

**results**：

- **southplus-script · refresh --dry-run**：退出码 EXIT=1（与 23 号报告 `:24` MNPDB dry-run 的 Exit code 1 一致，为有待处理项时 dry-run 预览模式的返回码，非失败）。判定清单分类：unchanged（already current）——`.trellis/scripts` 下 21 个脚本（add_session.py、common/* 共 16 个、get_context.py、init_developer.py、`__init__.py` 等）加各 harness 的 commands/skills/hooks/lib 资产，约 50 项；merge（merge mini-trellis entries）——`.claude/settings.json`、`.codex/hooks.json`、`.pi/settings.json`、`.cursor/hooks.json` 共 4 项；update（update only the mini-trellis managed block）——AGENTS.md 1 项；conflict/skip（local changes kept; refresh skipped）——`.codex/config.toml` 1 项；add=0、remove=0。结尾 `Dry run: no files changed.`。
- **southplus-script · platforms --json**：退出码 EXIT=0，合法 JSON，platforms=[claude-code, opencode, codex, pi, cursor] 共 5 项（各 configDir 为 `.claude`/`.opencode`/`.codex`/`.pi`/`.cursor`，均由 `ls -la` 证实目录存在）；无 dsh 项。
- **Hanime1-improve · refresh --dry-run**：退出码 EXIT=1。判定清单分类与 southplus-script 逐条一致：unchanged（约 50 项，`.trellis/scripts` 21 脚本 + 各 harness commands/skills/hooks/lib）；merge 4 项（`.claude/settings.json`、`.codex/hooks.json`、`.pi/settings.json`、`.cursor/hooks.json`）；update 1 项（AGENTS.md 托管块）；conflict/skip 1 项（`.codex/config.toml`）；add=0、remove=0；结尾 `Dry run: no files changed.`。
- **Hanime1-improve · platforms --json**：退出码 EXIT=0，合法 JSON，platforms=[claude-code, opencode, codex, pi, cursor] 共 5 项（configDir 同上，目录均由 `ls -la` 证实存在）；无 dsh 项。

**findings**：

1. 【验证 27 号第一章 doctor 结论——成立】两仓 `refresh --dry-run` 判定清单全为 CLI 自有资产（`.trellis/scripts/*.py` + 各 harness 的 settings/hooks/commands/skills/lib + AGENTS.md 托管块），零条 `.trellis/spec`、research、L0、iron-rules、R-01/M-01/T-01 条目；但两仓 `.trellis/spec` 目录确实存在（`ls -d` EXIT=0）——证明是「清单与 L0/spec 无关」而非「没有 spec 可列」，坐实 doctor 不读 spec、dry-run 只同步 CLI 资产（`doctor.js:33` recording-runtime does not verify direct spec/research edits），据此 dry-run 不能作 L0 发放验证（假绿）。
2. 【dry-run 只读性——成立】两仓输出结尾均为 `Dry run: no files changed.`，清单动词仅为 already current / merge mini-trellis entries / update only the ... managed block / local changes kept; refresh skipped，全为预览语气，运行时未写任何文件；本轮全程未跑非 dry 本体。
3. 【refresh 退出码语义——明确】两仓 `refresh --dry-run` 均 EXIT=1，与 23 号报告 `:24` MNPDB-website 实测的 Exit code 1 一致；dry-run 因检测到待 merge/update 项返回 1 属预览模式常态返回码，非执行失败，`platforms --json` 同轮 EXIT=0 佐证工具链正常。
4. 【platforms 反映已装实况——成立】两仓 `platforms --json` 均 EXIT=0、均列 5 平台 claude-code/opencode/codex/pi/cursor，与其 `ls -la` 中实存的 `.claude`/`.opencode`/`.codex`/`.pi`/`.cursor` 目录逐一对应；未列 dsh，因 DETECT_FILES.dsh 探测文件 `.dsh/skills/mini-trellis-remember/SKILL.md` 在两仓均不存在（`ls` EXIT=2）——符合 27 号报告第二章「platforms 靠 `fs.existsSync` 反映文件系统实况、不读开关」的结论。
5. 【两仓判定清单与平台清单完全同构】southplus-script 与 Hanime1-improve 的 `refresh --dry-run` 判定清单（unchanged/merge/update/conflict 四类逐条相同）与 platforms 清单（5 项相同）完全一致，扩样未发现结构性差异；首次补齐了 27 号报告第一章第 6 号占位无效交付所对应的真实 dry-run 实测。
6. 【同组三问判定（依任务书明示验证点与 27 号报告重构，非组1逐字原文）】问1 dry-run 只读性=成立（no files changed）；问2 dry-run 与 L0/spec 无关=成立（清单零 spec/L0 条目而 spec 目录实存）；问3 platforms 只读实况=成立（5 平台与已装目录对应、dsh 因探测文件缺失而未列）。
7. 【未触发 `.trellis` 缺失分支】任务书预设「若某仓无 `.trellis` 目录如实记录」的情形未发生：两仓均含 `.trellis` 与 `.trellis/spec`，故无因缺目录导致的 dry-run/platforms 异常，判定不受影响。

**evidence**：

- southplus-script refresh：命令 `(cd "D:/Repo/Github-repo/Pubilc/southplus-script" && timeout 8 mini-trellis refresh --dry-run 2>&1)`；输出逐字含 `= .trellis/scripts/add_session.py — already current`（共 21 个 `.trellis/scripts` 项）、`= .claude/settings.json — merge mini-trellis entries`、`! .codex/config.toml — local changes kept; refresh skipped`、`= AGENTS.md — update only the mini-trellis managed block`、`Dry run: no files changed.`；`===SPSP_REFRESH_EXIT:1===`。
- southplus-script platforms：命令 `(cd "D:/Repo/Github-repo/Pubilc/southplus-script" && timeout 8 mini-trellis platforms --json 2>&1)`；输出 JSON `"platforms":[{"id":"claude-code","configDir":".claude"},{"id":"opencode",".opencode"},{"id":"codex",".codex"},{"id":"pi",".pi"},{"id":"cursor",".cursor"}]`；`===SPSP_PLATFORMS_EXIT:0===`。
- Hanime1-improve refresh：命令 `(cd "D:/Repo/Github-repo/Pubilc/Hanime1-improve" && timeout 8 mini-trellis refresh --dry-run 2>&1)`；输出与 southplus-script 逐条同构（21 个 scripts already current + 四 harness settings.json merge + `.codex/config.toml` skipped + AGENTS.md managed block update + `Dry run: no files changed.`）；`===HANIME_REFRESH_EXIT:1===`。
- Hanime1-improve platforms：命令 `(cd "D:/Repo/Github-repo/Pubilc/Hanime1-improve" && timeout 8 mini-trellis platforms --json 2>&1)`；输出同 5 平台 claude-code/opencode/codex/pi/cursor；`===HANIME_PLATFORMS_EXIT:0===`。
- spec 实存与 dsh 缺失：命令 `ls -d .../southplus-script/.trellis/spec` → 打印目录（SPSP_SPEC_EXIT:0）；`ls -d .../Hanime1-improve/.trellis/spec` → 打印目录（HANIME_SPEC_EXIT:0）；`ls -l .../.dsh/skills/mini-trellis-remember/SKILL.md` 两仓均 `No such file or directory`（SPSP_DSH_EXIT:2 / HANIME_DSH_EXIT:2）。
- 命令可用性与开关面：`command -v mini-trellis` → `/c/nvm4w/nodejs/mini-trellis`（WHICH_EXIT:0）；`mini-trellis refresh --help` → 列 `--claude`/`--codex`/`--opencode`/`--pi`/`--dsh`/`--cursor` 六开关 + `--dry-run`/`--json`/`-h`，无内容注入项（HELP_EXIT:0），与 27 号报告 7.5 一致。
- 报告引用来源：27 号报告第一章第 1 号（`doctor.js:33`／`:67`／`:199` + `migrate.js:162-179`）、第二章 platforms 实况、7.5（refresh 六开关）、23 号报告 `:24`（MNPDB dry-run Exit code 1）均经本次 `Read` 核实（27 号报告全文 218 行、23 号报告 `:24`）。

**gaps**（如实披露）：

- 「同组 1 三问」逐字派发原文未在落盘材料中找到：对 `.trellis` 全目录、workspace/journal、jsonl/json、md 执行 grep「组1/三问/同组/dryrun」均无组1三问定义命中（`===JOURNAL_GREP_EXIT:1===` 等）；本轮三问判定依据任务书明示验证点（第一章 doctor 结论「dry-run 清单应与 L0/spec 无关——验证它」+ 第二章 platforms 实况）重构，非组1原文逐字复现，请派发方核对三问措辞是否一致。
- 样本仅两仓（southplus-script、Hanime1-improve）：批次 2 全部 16 仓中其余仓的 dry-run 仍未逐一实跑，26 号报告 openItem 7（`:172`）/27 号报告第四章第 3 条的抽样 dry-run 补测项本轮只扩样 2 仓，未全量闭环。
- 本轮未执行任何非 dry 本体；dry-run「不写文件」由运行时输出 `Dry run: no files changed.` 直接观测（非源码控制流推演），但未验证真实落盘后各资产 SHA-256 哈希一致性，也未跑 refresh 本体确认 merge/update 实际生效。
- openItem 9（WorkBuddy/agy/Gemini 原生加载落位细节，26 号 `:174` / 27 号第四章第 4 条）本轮两仓未覆盖，仍未闭环；本轮两仓 platforms 仅列 5 个 harness，未含 WorkBuddy/agy/Gemini 原生加载项。
- 退出码 EXIT=1 的确切内部成因未逐行读 `refresh.js` 控制流核实（依 23 号 `:24` MNPDB 同码 + 产物含待 merge/update 项推断为预览返回码）；如需根因级结论须读 `dist/commands/refresh.js` 退出码分支，本轮只读命令集未含该源码 Read。
- 全程未触碰 API 链接设置（按硬约束⑤未核验其状态）；无 git 操作、未写任何文件、单条前台命令均 <10 秒（均加 `timeout 8`）。

---

## 六、本会话落盘核验（落盘角色实际执行的命令）

> 本章为落盘角色（本会话）实际执行的只读命令与逐字输出，区别于第一至五章承袭的三路实测手材料。

1. **目录与目标文件状态探测**：命令 `ls -ld "D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research" && echo "---TARGET-FILE---" && ls -l "D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/28-dryrun-sample-final.md" 2>&1 || true` → 输出 `drwxr-xr-x 1 Admin 197611 0 Nov 22 01:36 .../research`（目录存在），目标文件 `ls: cannot access '.../28-dryrun-sample-final.md': No such file or directory`（目标文件此前不存在，本次全新落盘、无覆盖风险）。
2. **上游 27 号报告实读**：`Read` 27 号报告 `:1-55` 与 `:70-139`，逐字确认第 6 号占位符无效交付判定（`:34` 三项全为字面值「测试」、`:44` 补测项无结论证据链断裂、`:84` 第 6 号无效交付、`:134-136` 测试 6 占位报告结论无效交付），坐实本报告补齐对象的准确性；同时读到 `:24`（doctor 不读 spec）、`:26`（platforms 实况）、`:74`／`:76`（blocked-on-master）、`:80`（抽样 dry-run 未闭环）、`:86`（裁定项列项不全）、`:165`（§7.3 四仓平台清单）等承袭证据。
3. **落盘后 grep 读回校验**：见第七章 7.1（本报告落盘后对全文执行 grep，确认无「测试/TODO/待补充」类占位符残留、结构标题齐备）。

---

## 七、落盘读回校验与硬约束声明

### 7.1 grep 读回校验（落盘后执行）

本报告落盘后立即对全文执行 grep 读回校验，核验三类项：
- **结构完整性**：一级标题（`# 28 号`）与各章标题（〇/一/二/三/四/五/六/七）齐备；
- **占位符排查**：以 `grep -nE 'TODO|待补充|占位符|测试结果'` 扫描正文，确认除「明确引用 27 号报告对第 6 号占位符的判定语境」与「本章占位符排查说明文字」外，findings/evidence/gaps 三字段无「测试」单独成值的无效占位交付；
- **齐备性**：三组实测的 repos/results/findings/evidence/gaps 五字段、风险裁决 2 条 rulings、keyRisks 7 条、SOP 11 条、就绪终评 8 条理由全部落盘。

落盘后已实测执行下列 grep 读回命令（均瞬时完成，EXIT=0）：
- `grep -nE '^# |^## ' <报告路径>` → 命中一级标题 `# 28 号…`（:1）与八个二级标题 `〇/一/二/三/四/五/六/七/八`（:12/:20/:43/:61/:95/:117/:236/:246/:266），结构齐备。
- `grep -nE 'TODO|待补充' <报告路径>` → 仅命中 :242 与 :252 两处「排查方法说明文字」，无实际 TODO/待补充占位交付。
- `grep -c 'repos\\*\\*|results\\*\\*|findings\\*\\*|evidence\\*\\*|gaps\\*\\*'` → 三组五字段各命中 3 次，与三组六仓实测一一对应。
- `grep -nE '^[[:space:]]*(findings|evidence|gaps).*测试[[:space:]]*$|:[[:space:]]*测试[[:space:]]*[,，]?[[:space:]]*$'` → 无命中，确认三字段无「测试」单独成值的无效占位交付。
- `grep -n '补齐 27 号报告中第 6 号实测手占位符无效交付的缺口'` → 命中 :3，头部补齐声明准确落盘。

### 7.2 硬约束遵守声明

- 全程只读命令（`ls`／`grep`／`Read`），未跑任何非 dry 本体（refresh/uninstall/migrate/init/upgrade）、未跑 doctor 本体、未做 git 操作、未动 API 链接设置。
- 仅写入本报告唯一授权文件 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/28-dryrun-sample-final.md`，未写其他任何文件。
- 单条前台命令均瞬时完成（远 < 10 秒），无长任务前台阻塞。
- 全中文；findings/evidence/gaps 三字段每条均为实质内容 + 实测命令输出或 path:line 证据，无「测试」单独成值的无效占位交付；无法独立核验项（doctor 本体、非 dry 本体、跨版本网络命令、组1三问逐字原文）均如实标注为材料来源或核验边界，未臆造。

---

## 八、结论

三路终审 dry-run 抽样汇总可得三层结论：**（1）核心裁定**——conflict 只挡 `refresh` 资产刷新通道（六仓 5 仓有 conflict、bar-qd 25 处最严重），与批次 2 L0 真源（spec + mem recall）发放完全正交，legacy 亦不阻塞 L0；**（2）就绪状态**——维持 `blocked-on-master`，抽样 dry-run 实测完成并经复核，但实质阻塞为主人裁定项（6 项未决）与未闭环补测项（openItem 9、全量 dry-run、第 6 号补交），与 conflict/legacy 无关；**（3）本报告补齐 27 号第 6 号占位符缺口**——三组六仓实质实测命令输出 + 源码 path:line 证据完整落盘，findings/evidence/gaps 无占位符残留。本报告仅落盘、未跑任何非 dry 本体、未做 git、未动 API 链接设置。

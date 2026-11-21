# 24 号 · 23 号 mini-trellis 机制报告终审报告（红队三路终审汇总）

> **终审对象**：`research/23-mini-trellis-mechanism.md`（下一简称「23 号报告」）
> **终审日期**：2026-11-22
> **三路终审输入**：风险裁决（rulings）/ 处置建议（advices）/ 批次 2 影响（impacts）
> **阶段二独立复核**：4 条，全部 `confirmed`（详见第三章，含逐条实测证据）
> **本文件性质**：终审汇总落盘，只读复核三路结论，不修改任何被审报告或真源文件
> **证据标注约定**：本报告全部发现与证据逐字承袭三路终审输入及阶段二复核实测记录；凡标「本轮实测」者为三路终审/复核阶段的命令输出，凡标「材料所载实测」者为输入材料明确记载的实测结论。本报告自身落盘后所跑的校验见第七章。

---

## 〇、终审结论摘要

三路终审共形成 **26 条风险裁决**（其中 `confirmed` 25 条、`unconfirmed` 1 条）、**26 条处置建议**、**14 条批次 2 影响**，并由阶段二独立复核 **4 条全部 `confirmed`**。终审裁决如下：

1. **核心结论不予推翻**。五视角反向证伪未发现任何把用户自定义内容写进托管块或必读文件的通道，23 号报告核心结论「mini-trellis 0.3.2 无用户自定义必读内容注入通道」成立（信息性、非缺陷）。
2. **但批次 2 执行链存在 4 项高危阻断**，须在发放前闭环：①真源 §4.2 第 299/300 行自相矛盾；②批量发放方式（脚本 vs 蜂群逐仓 Edit）在 M-02 铁令下尚未裁决却被写成已闭环；③`implement.md` 批次 2 的方法前提（改真源→refresh→哈希对比 / 改托管块→refresh→冲突跳过）已被 23 号报告自身实测证伪；④验证与回滚手段（manifest 冲突跳过保护 + refresh --dry-run）会产生「验证通过但没发放」的假绿。
3. **中危集中在论证完整性与口径一致性**：漏测 doctor/platforms/uninstall/migrate、漏答 upgrade/migrate 与 packages recall 作用域、六色标志作用面被曲解为平台覆盖面、「唯一可行路径」强判断只测 MNPDB 单仓、`design.md`/`prd.md`/19 号草稿残留旧发放口径。
4. **低危为数据精度与措辞**：`--help` 命令数 11 vs 9、判定分布 unchanged 28 vs 27、`dry-run Exit code=1` 的「未查明」标注不准、`agents.md`/`managed-manifest.js` 措辞溢出、21 号报告出处误植与零交叉引用、packages→stdout 链路未披露、mem recall 前置初始化未答。

---

## 一、三路终审输入与复核方法

- **风险裁决路**：对 23 号报告及其引用的真源、源码、相邻报告做逐条反向证伪，输出 26 条裁决，逐条给出 `confirmed`/`unconfirmed` 与证据。
- **处置建议路**：对每条裁决给出可执行修法，标注严重度（high/medium/low）与核验状态（confirmed/unconfirmed），并附实测证据命令。
- **批次 2 影响路**：把裁决映射为批次 2 发放作业的具体阻断项、必补项与无实质影响项。
- **阶段二独立复核路**：对 4 条高风险/易混淆裁决做第二人独立实测复核，4 条全部 `confirmed`。

复核遵循「零臆测铁律」：每条问题均带 `path:line` 或实测命令输出证据；`unconfirmed` 项不据以下结论；无问题不凑数。

---

## 二、全部发现与风险裁决（26 条）

### 2.1 confirmed 项（25 条）

**裁决 1｜`managed-manifest.js`「自家资产」定性 → confirmed（低危，不推翻核心结论）**
全读 48 行确认 `updateManifestForTemplates(:37-45)` 仅按 hash 相等记录归属、无资产判别逻辑；「自家」来自 `refresh.js` 调用传参。报告 :100 措辞溢出。证据：`managed-manifest.js:37-45` 仅遍历传入 templates 比对 hash；`grep -Fi 'absolute-general/harness-repo/L0/真源/spec/http/.md'` 无任何匹配。

**裁决 2｜`agents.md` 占位符措辞 → confirmed（低危）**
全读 23 行内有 4 处尖括号示例记号（`:7`/`:10`/`:16`）；插值变量 `grep {{/${/<%` 无命中（EXIT=1）。报告 :89「没有任何模板变量占位符」绝对措辞宜限定。证据：`grep -noE '<[^>]+>'` 命中 `<topic>`/`<topic or path>`/`<ref>`/`<actual-topic-path>` 4 记号 + 2 marker。

**裁决 3｜§0 命令数 11 → confirmed（低危）**
实测 `mini-trellis --help` 命令区仅 9 个，报告 :17 自列 9 名却写 11。证据：`mini-trellis --help 2>&1 | grep -cE '^  [a-z][a-z-]* +'` → `9`；同任务 `prd.md:134` 亦记「CLI 仅 9 命令」。

**裁决 4｜§2.5 判定分布 unchanged 28 → confirmed（低危）**
实测 `sed -n '119,147p' | grep -cE '^= '` = 27、`grep -cE '^[=!~] '` = 29，报告 :152 写 28；且 `.codex/hooks.json`（符号 `=`）双计入 merge，合计 31≠29。证据：上述两条计数命令输出。

**裁决 5｜packages 进 stdout / 「唯一」措辞 → confirmed（中危）**
实测 `packages_context.py:107/131` → `session_context.py:707-709` → `get_context.py` 输出含 `## PACKAGES (single-repo mode)`，报告 :169「唯一」过强；链路仅到 stdout 不写文件，不推翻核心结论。证据：`python get_context.py | grep -A4 PACKAGES` 输出含 `## PACKAGES` / `Spec layers: frontend`。

**裁决 6｜附加反向证伪 → confirmed（信息性、非缺陷）**
upgrade/migrate 等 help 无内容注入选项、`process.env` 仅行为开关、包内无 docs；核心结论「0.3.2 无用户自定义注入通道」未被推翻。证据：`refresh.js:113/:163` 恒用固定 `agentsMdContent`、`cli/index.js` exitCode 逻辑、npm 包 `files=[dist,bin,README.md,LICENSE,COPYRIGHT]`（材料所载实测）。

**裁决 7｜dry-run Exit code=1 → confirmed（低危）**
`refresh.js:120 ok=every(action!=conflict)`、`:163 !dryRun 守卫`、`cli/index.js:128-129` 与 `:153-154 process.exitCode=1`；conflict（`.codex/config.toml`）→ `ok=false` → exit1 可从代码确证，报告 :154/:224「未查明」标注不准。证据：上述源码行 + 实测 `===EXITCODE=1===`。

**裁决 8｜21 号报告差异来源 → confirmed（中危）**
实测 21 号 grep manifest 计数 = 0、`:223` 为 `content_hash=sha256([:24])` startup 去重、23 号对 21 号引用 grep 计数 = 0；出处误植（实出真源 `:6`）+ 跨报告零交叉标注属实。证据：`grep -c "manifest" 21-tavern-system-final.md` → `0`；`grep -cE "21号|v2/|推翻" 23号` → `0`。

**裁决 9｜判定分布重复计数 → confirmed（低危）**
同裁决 4：`.codex/hooks.json` 符号为 `=` 却被 unchanged 与 merge 双计，`=` 实为 27 非 28。证据：`grep -cE '^= '` → 27、`grep -cE '^[=!~] '` → 29。

**裁决 10｜命令数量错误 → confirmed（低危）**
同裁决 3，实测 9。证据：`mini-trellis --help` 顶层 9 命令（init/migrate/upgrade/uninstall/mem/doctor/refresh/platforms/help）。

**裁决 11｜§4.2 修正做一半 → confirmed（中危）**
真源 `:299` 写「走 spec+mem recall 路径」、紧邻 `:300` 仍写「按裁决③以托管块发放补齐处置」，同节互斥；且 23 号 `:185` 实测「托管块机制并不能补齐它」。证据：`absolute-general-rules.md:299/:300` 紧邻互斥；`23号:185` 实测否定。

**裁决 12｜`:6`/`:299` 流程未闭环写成已闭环 → confirmed（中危）**
真源 `:6`/`:299` 写「批量发放由子代理蜂群逐仓 Edit 完成（非脚本，合 M-02 字面）」，报告 :216/:229 明确列为未裁决、需主人裁定、不臆断，全库 grep 未找到另行裁决。证据：真源 `:6`/`:299` 与 `23号:216/:229` 对照；全库 grep 无裁决④。

**裁决 13｜§0 命令数自相矛盾 → confirmed（低危）**
同裁决 3/10，实测 9 且与同任务 `prd.md:134`「CLI 仅 9 命令」一致。证据：同上。

**裁决 14｜漏答 upgrade/migrate → confirmed（中危，不改核心结论）**
实测 migrate 仅 `:17` 列名、upgrade 仅 `:20` 一句「与内容发放无关」；`migrate --help`（converge `.trellis/tasks/`）、`upgrade --help`（换包→更新 CLI 自带模板→refresh 发放潜在链）均未测未排除，论证缺口成立。证据：`23号:17/:20`；`refresh.js:113` 固定用 `agentsMdContent`。

**裁决 15｜漏答 packages 作用域 → unconfirmed（无法核验）**
核心机制「resolveSpecScope 依 packages 决定 recall 的 spec 作用域」所引源文件 `dist/templates/opencode/lib/session-utils.js` 在给定路径及全包 find/grep 均不存在，无法核验；仅「packages 值进 stdout」部分由裁决 5 佐证。证据：全包 find/grep 无该文件。**本条判 unconfirmed，不据以下结论。**

**裁决 16｜六色标志作用面 → confirmed（中危）**
实测 `refresh.js:48 selected` 仅选范围、`configurators/index.js:20-29 PLATFORM_FUNCTIONS` 仅 6 平台、`platforms --json` 在本仓仅 codex；报告 :217 未跑 platforms 核实真实装配即泛称覆盖 6 平台并据此判无能力，论证不严谨。证据：上述源码行 + 实测 `platforms --json` 仅 codex。

**裁决 17｜有该测未测 → confirmed（中危）**
实测关键词计数 doctor=1/platforms=2/uninstall=1/migrate=1，均仅命令清单出现无 `--help` 或实测；报告 §4 缺口 :226 只写「非 MNPDB refresh 未测」，doctor（检查托管指令与 host hooks）与核心强相关却漏测。证据：上述四词 grep 计数各仅见于 `:17` 一行。

**裁决 18｜spec/index.md 多数仓不存在 → confirmed（中危）**
实测 B 组 8 仓（Dark-viewer/Display-preset/EAappEmulater/Hanime1-improve/Linuxdo-fav/southplus-script/bar-qd/ALL-SUB-HUB）全部无 `.trellis/spec/index.md` 但都有 `guides/index.md`，仅 MNPDB-website 有 `spec/index.md`；报告 :201/:216「各仓 spec/index.md 加一行」以单仓结构当通则，指令落空。证据：8 仓 spec/index.md 全 NO、guides/index.md 全 YES 实测。

**裁决 19｜机制唯一性≠实施可操作性 → confirmed（中危）**
报告 :7/:169/:199 强判「唯一真实可行的原生路径」却只测 MNPDB 一仓（`:226` 自认）且自认三落地缺口（`:211`/`:216`/`:229`），未给 16 仓清单/各仓 spec 现状/内容模板，措辞误导成立。证据：`23号:7/:169/:199/:211/:216/:226/:229`；`v2/20-repo-group-rules-final.md:120` 记 spec 密度梯度极大。

**裁决 20｜mem recall 索引初始化未答 → confirmed（低危）**
grep 报告全文「索引/初始化/index/FTS/sqlite」仅命中 `spec/index.md` 索引表与 refresh manifest，无 recall 前置初始化答案；实测 `recall.js:358` 与 `docs.js:438/456/475` 每次 `discoverDocs` 实时 walk 证明无需初始化，报告 :161-165 的 3-hit 上限与 search incomplete 警告在 :169 结论未评估。证据：上述源码行 + 报告 :161/:169。

**裁决 21｜§4.2 真源自相矛盾（阶段二 high）→ confirmed**
同裁决 11，真源 `:299`/`:300` 互斥，因唯一真源且直接误导后续执行与裁决引用，严重度按高计。证据：阶段二复核独立复现 `absolute-general-rules.md:299/:300`。

**裁决 22｜implement 批次 2 方法前提被证伪 → confirmed（高危）**
实测 `implement.md:20/22/23/24` 仍按「改真源→refresh→哈希对比」与「仓内改托管块→refresh→冲突跳过」设计，23 号报告 `:93` 结论①/`:156` 结论④/`:193-194` 路径 A✗ 已证伪，照此执行发放失败或发错位置。证据：`implement.md:20-24` 与 `23号:93/:156/:193-194` 对照。

**裁决 23｜implement 回滚验证假绿 → confirmed（高危）**
实测 `implement.md:29`「manifest 冲突跳过天然保护」、`:62`「托管块 mini-trellis refresh --dry-run」，23 号 `:100` 结论②（manifest 与 L0 无关）/`:156` 结论④（dry-run 清单无 L0/spec 条目）证其无法验证 L0 发放，会产生「验证通过但没发放」假绿。证据：`implement.md:29/:62` 与 `23号:100/:156` 对照。

**裁决 24｜裁决③旧口径未同步 → confirmed（高危）**
实测 `prd.md:125`「③iron-rules.md=补齐(托管块发放层)」、`design.md:81`「由托管块机制发放补齐」、`implement.md:17`「1.3…iron-rules.md 缺位修复，路径裁决③定」仍为旧口径，与真源 `:299` 已改口径冲突，批次 1.3 走错路径。证据：三处 grep 命中 + 真源 `:299`。

**裁决 25｜design.md 口径分裂 → confirmed（中危）**
实测 `design.md:31` 已写「原必读文本放托管块+refresh 发放不可行」，但 `:73`「19 号草稿落盘→托管块发放→各 harness 派生」、`:89`「改真源→refresh→≥3 harness 必读文件哈希更新」、`:90`「托管块改动+refresh→冲突跳过」仍为旧判据，同文档自相矛盾。证据：`design.md:31/:73/:89/:90`。

**裁决 26｜19 号报告旧口径写回 → confirmed（中危）**
实测 `implement.md:15` 指定 19 号终稿为写入真源的落盘正文来源，19 号报告 `:267`/`:273`/`:275`/`:364` 仍写「经 mini-trellis 托管块机制发放/改本文件→refresh 发放」，照抄将回滚真源修正。证据：`19-general-rules-final.md:267/:273/:275/:364` + `implement.md:15`。

### 2.2 unconfirmed 项（1 条）

- **裁决 15（漏答 packages 作用域）**：见 2.1，所引 `session-utils.js` 源文件在给定路径及全包搜索均不存在，无法核验，判 `unconfirmed`，不据以下结论。

---

## 三、阶段二独立复核记录（4 条全部 confirmed）

### 复核 1｜packages 自定义值→stdout 链路真实存在（confirmed）

**结论**：问题属实，且诚实标注成立、不推翻报告核心结论。全部为复核会话内实际读取/运行所得，全程只读。

- **静态双证**：`packages_context.py:107` `pkg_path = pkg_config.get("path", pkg_name)`；`:148` f-string 把 `{pkg['name']}` 与 `{pkg['path']}` 拼进 `## PACKAGES` 行。`session_context.py:27` `from .packages_context import get_packages_section`；`:707-709` `packages_text = get_packages_section(repo_root)` 并入 SESSION CONTEXT（`:592` 标题）。`git_context.py:102` 默认模式 `output_text()` → `session_context.py:880-892` `print(get_context_text(repo_root))`，坐实调用链。
- **实测命令**：`cd "D:/Repo/Github-repo/Pubilc/trellis-card" && python ./.trellis/scripts/get_context.py 2>&1 | grep -A 4 "PACKAGES"` → 输出 `## PACKAGES` / `(single-repo mode)` / `Spec layers: frontend` / 空行 / `## PATHS`。
- **报告措辞**：`23号:104` 归为「注释态 packages」并称无注入配置项；`:169` 断言「唯一…原生路径」；`:199` 路径 C 又称「唯一真实可行」——链路完全未处理/未披露，「唯一」过强成立。
- **不推翻核心结论**：链路只经 `session_context.py:892` 的 `print` 输出到 stdout，不写任何文件；各 harness SessionStart 用自实现 `_build_compact_current_state`（如 `.zcode/hooks/session-start.py:697-754`，仅输出 `Spec indexes: ...`，`:752`），不含 packages.path 值，不满足「写进托管块或必读文件」。
- **行号修正**：原始证据行号普遍偏移（session_context.py 实为 707-709 非 527-529、git_context.py 默认输出在 :102、session-start.py 的 `_build_compact_current_state` 实为 697-752），但链路实体、报告措辞与诚实标注三项均核验成立。

### 复核 2｜21 号出处误植 + 真实流程缺口（confirmed）

**结论**：红队所指「出处误植 + 真实流程缺口」经实测全部成立。

- **三条原始证据逐字复现**：
  1. `grep -c "manifest" .../research/v2/21-tavern-system-final.md` → `0`
  2. `grep -nE "同步但隔离|冲突跳过" <21号报告>` → 无输出，EXIT=1
  3. `grep -cE "21号|21 号|v2/|tavern-system|差异来源|推翻|对照.*21" .../research/23-mini-trellis-mechanism.md` → `0`
- **出处误植属实**：21 号报告 `:223` 唯一哈希表述为 `content_hash=sha256(...)[:24]` 用于 startup source+hash 去重，出处列 `session-start.py:690,700-719`；`grep -n "sha16" <21号报告>` → EXIT=1（原始证据正文写 sha16 是笔误）。而「SHA-256 manifest，冲突跳过即隔离」表述见 23 号报告 `:41` 引用的 `absolute-general-rules.md:6` 原文——出处张冠李戴属实。
- **明示推翻属实、不应指控**：`23号:41`「待实测证伪/证实」、`:95`「纠正真源表述」、`:207`「需修正」——三处均明示纠正真源，非默默推翻。
- **流程缺口属实**：23 号报告 §0 读取清单（`:13-34`）共 20 项逐项核对确无 21 号报告；而 21 号 `:192`、`:215-231` 有整节 §4.2 对照表，`:223` 把 mini-trellis 哈希描述为 startup 去重，23 号 `:95-100` 实测结论为「保护自家模板资产、与 L0 真源校验无关」，两份报告对同一机制给出不同侧面描述却无任何交叉标注。
- **补充观察**：真源 `:6` 当前已被改写为 spec+mem recall 口径，`grep -nE "冲突跳过即隔离|SHA-256 manifest|manifest" <真源>` → EXIT=1；23 号 `:41` 引用的是真源旧版本文本，不影响上述结论。

### 复核 3｜§4.2 修正做一半（confirmed）

**结论**：问题属实，构成新引入的自相矛盾。

- **证据命令 1**：`grep -n "托管块发放补齐\|无法承载 iron-rules\|spec + mem recall\|批量发放由子代理蜂群" "D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md"` → 命中 `:6`（治理方式已改 spec+mem recall）、`:299`（补齐机制走 spec+mem recall，批量发放由子代理蜂群逐仓 Edit）、`:300`（按裁决③以「托管块发放补齐」处置）。
- **证据命令 2**：`grep -n "托管块机制并不能补齐" ".../23-mini-trellis-mechanism.md"` → `185:...本次实测证明**托管块机制并不能补齐它**...既无文件、也无可生成它的 mini-trellis 原生能力。`
- **矛盾判定**：§4.2 内 `:299` 否定托管块补齐、`:300` 肯定托管块补齐，二者不可同真；`:300` 与 `23号:185` 实测直接冲突；真源文首 `:6` 也已改用 spec+mem recall 口径，凸显 `:300` 是漏改残留。

### 复核 4｜批量发放未裁决写成已闭环（confirmed）

**结论**：独立复现成立，从「按 23 号报告修正的表述须与实测严格一致、无过度引申」看不成立，属结论超出证据、流程未闭环被写成已闭环。

- **被审断言置于报告实测语境**：`grep -n "批量发放由子代理蜂群" <真源>` → `:6`「（23 号报告…实测：…）；…禁自写脚本（M-02），批量发放由子代理蜂群逐仓 Edit 完成（非脚本）」、`:299`「（23 号报告实测修正）：…批量发放由子代理蜂群逐仓 Edit 完成（非脚本，合 M-02 字面）」。
- **报告明确把该冲突列为未裁决**：`grep -n "冲突未裁决\|需主人裁定\|本报告不臆断" <23号>` → `:216`「是否用脚本批量（受 M-02 禁自写脚本约束）需主人裁定——本报告不擅自决定」、`:229`「M-02 禁自写脚本与『逐仓写入 spec』的冲突未裁决…需主人决策，本报告不臆断」。
- **消解条件不成立**：`grep -n "裁决④\|裁决 4\|M-02\|蜂群逐仓..." <真源>` 仅命中 `:6`/`:196`/`:299`，无针对该冲突的裁决条目；真源 `:316` 反而规定「其余冲突须停下报告主人裁定，不得静默选宽松解释」。全库 `grep -rn "批量发放由子代理蜂群\|逐仓 Edit 完成"` 仅命中 23 号报告 `:229` 自身，无裁决记录。

---

## 四、处置建议（26 条）

> 严重度与核验状态承袭处置建议路；confirmed 项为三路已复现，unconfirmed 项为建议另派验证/修正但本轮未独立核验。

1. **【managed-manifest.js 口径溢出·low】** 修 23 号报告结论②（`:97`/`:100`）：「SHA-256 manifest+冲突跳过即隔离是 mini-trellis 保护自家模板资产的机制」→「`updateManifestForTemplates` 是通用哈希归属记录器，『自家资产』边界来自 `refresh.js:51-52` 的调用传参」；核心判断（manifest 不承载 L0 发放通道）保留。证据：`managed-manifest.js:37-45`；`grep -Fi 'absolute-general/harness-repo/L0/真源/spec/http/.md'` 无匹配。
2. **【agents.md 未提及例外·low】** 修 `:89`/`:194`：「没有任何模板变量占位符」→「无任何插值变量占位符（{{/${/<% 均无匹配），仅有 `<topic>`/`<topic or path>`/`<ref>`/`<actual-topic-path>` 4 处人看的命令参数示例记号（`:7`/`:10`/`:16`）」。证据：`grep -noE '<[^>]+>'` 命中 4 记号 + 2 marker。
3. **【命令数 11 vs 9·low】** 修 `:17`「11 个命令」→「9 个命令」。证据：本轮实测 `mini-trellis --help 2>&1 | grep -cE '^  [a-z][a-z-]* +'` → 9；同任务 `prd.md:134` 佐证。
4. **【判定分布 unchanged 28·low】** 修 `:152` 为 unchanged 27、merge 2、合计 29，并说明 `:145` `.codex/hooks.json` 符号为 `=` 却被重复计入 merge。证据：`sed -n '119,147p' 23号 | grep -cE '^= '` → 27、`grep -cE '^[=!~] '` → 29。
5. **【packages 键唯一措辞·medium·confirmed】** 修 `:104`/`:169`/`:199`：把「唯一」限定为「在写进托管块或必读文件意义上的唯一原生路径」，补披露 packages name/path/type 经 `packages_context.py:148`→`session_context.py:707-709`→stdout 链路（仅 stdout 不写文件，不推翻核心结论）。证据：`python get_context.py | grep -A4 PACKAGES` 含 `## PACKAGES`/`Spec layers: frontend`。
6. **【附加反向证伪·low·信息性】** 接受现状不修改——五视角反向证伪未找到任何用户自定义内容写入托管块/必读文件的通道。证据：`refresh.js:113`/`:163` 恒用固定 `agentsMdContent`、`cli/index.js` exitCode 逻辑、npm 包 `files=[dist,bin,README.md,LICENSE,COPYRIGHT]`。
7. **【dry-run exit code·low】** 修 `:154`/`:224`/`:24`：删除「dry-run 退出码设计」猜测，写明确切原因「conflict 项 `.codex/config.toml`→`report.ok=false`→CLI `exitCode=1`，属正常冲突提示非缺陷」，并把 `:24`「见§3注」更正为「见§2.5:154」。证据：`refresh.js:120`/`:163`、`cli/index.js:153-154`、实测 `===EXITCODE=1===`。
8. **【与 21 号差异来源·medium·confirmed】** 修 §0 读取清单（`:13-34`）加入 `21-tavern-system-final.md` 并新增「差异来源说明」：标注 manifest 表述实际出自真源 `absolute-general-rules.md:6`、21 号 `:223` 仅为 startup source+hash 去重（sha256），`:41`/`:95`/`:207` 明示纠正表述保留不动。证据：`grep -c "manifest" 21号` → 0、`grep -cE "21号|v2/|推翻" 23号` → 0。
9. **【判定分布重复计数·low·与第 4 条合并】** 修 `:152` 去掉对 `:145` `.codex/hooks.json` 的重复计数（符号 `=` 却计入 merge 2），unchanged 应为 27。证据：`grep -cE '^= '` → 27、`grep -cE '^[=!~] '` → 29。
10. **【--help 命令数·low·与第 3 条合并】** 修 `:17`「11」→「9」；本轮已实测顶层 9 命令、`prd.md:134` 佐证，无需另派验证。
11. **【§4.2 自相矛盾·medium·confirmed】** 修 `absolute-general-rules.md:300`：删除或改写「按裁决③以『托管块发放补齐』处置」为「补齐走 spec+mem recall 路径（同 :299）」，消除与 `:299` 互斥。证据：`:299`/`:300` 对照；`23号:185` 实测。
12. **【批量发放未裁决写成已闭环·medium·confirmed】** 修 `absolute-general-rules.md:6` 与 `:299`：把「批量发放由子代理蜂群逐仓 Edit 完成（非脚本，合 M-02 字面）」改为「批量发放方式（脚本 vs 蜂群逐仓 Edit）M-02 冲突待主人裁定，报告不擅自决定」，勿挂在报告实测语境下。证据：两句均紧接「23 号报告实测」；`23号:216`/`:229` 明确需裁定；真源无裁决④。
13. **【命令清单 11 个·unconfirmed·low·与第 3 条合并】** 无需另派验证，本轮已实测 9，直接修 `23号:17`「11」→「9」。
14. **【upgrade/migrate 漏答·medium·unconfirmed】** 另派验证：补跑 `mini-trellis migrate --help`/`upgrade --help` 并评估「升级 CLI 包→更新自带 `agentsMdContent` 模板→refresh 发放」潜在链，结论写入 §0/:20 与 §3。证据：`migrate --help` 描述跨仓收敛、`prd.md:134` 本仓即迁移样本、`refresh.js:113` 固定用 `agentsMdContent`。
15. **【packages recall 作用域漏答·medium·unconfirmed】** 另派验证：补分析 `packages/default_package` 经 `session-utils.js:86-114 resolveSpecScope` 决定 recall 范围，把 packages 与「唯一路径」挂钩写入 `:104`/`:199`。证据：grep 命中 `resolveSpecScope`，MNPDB `config.yaml:31-34` 为注释态。
16. **【六色标志曲解·medium·unconfirmed】** 另派验证：补跑 `mini-trellis platforms --json`，把 refresh 6 开关定性为「资产刷新范围选择器」而非平台覆盖面/发放能力，修正 `:217` 泛称。证据：`refresh.js:48` 选范围、`configurators/index.js:46-55` 探测已装、实测 MNPDB platforms 仅 codex。
17. **【有该测未测子命令·medium·unconfirmed】** 另派验证：补测 doctor/platforms/uninstall/migrate（均可只读/--dry-run），并在 §4 缺口 `:226` 补列 4 项漏测。证据：报告四词各仅见于 `:17` 一行；`doctor.js`/`migrate.js`/`uninstall.js` 实存。
18. **【index.md 目标层不统一·medium·unconfirmed】** 修 `:201`/`:216`：「各仓 `.trellis/spec/index.md` 加一行」→「按仓实际索引层：多数 B 组仓改 `.trellis/spec/guides/index.md` 或新建 `spec/index.md`」并说明 guides 英文三列表语义差异。证据：实测 B 组 8 仓 spec/index.md 全 NO、guides/index.md 全 YES，MNPDB 两者皆有。
19. **【机制唯一性≠可操作性·medium·unconfirmed】** 修结论章（`:7`/`:169`/`:199`）给「唯一可行」加「机制层」限定，补 16 仓清单/各仓 spec 现状/摘要条目格式，明示批次 2 须先解决 `:211`/`:216`/`:229` 三缺口。证据：`:226` 自认仅测 MNPDB、`v2/20-repo-group-rules-final.md:120` 记 spec 密度梯度极大。
20. **【mem recall 前置初始化未答·low·unconfirmed】** 修 §2.6：补「mem recall 无需前置建索引（每次 `recallMem` 调 `discoverDocs` 实时 walk `.trellis/spec|research|workspace`）」并在 `:169` 补「用 `--limit` 或精确 query 确保新写入 L0 摘要命中」提示。证据：`recall.js:358`、`docs.js:438-485`；报告 `:161`「3 hit(s) of 18」+search incomplete 警告。
21. **【§4.2 残留旧表述·high·unconfirmed·与第 11 条合并】** 无需另派复核，本轮已 grep 确认 `:299`（spec+mem recall）与 `:300`（托管块发放补齐）紧邻互斥，直接修 `:300` 对齐 `:299`。
22. **【implement 批次 2 方法前提被证伪·high·unconfirmed】** 改 `implement.md:20-24`：废弃「改真源→refresh→哈希对比」（`:22`）与「仓内改托管块→refresh→冲突跳过」（`:23`），改为「L0 摘要+真源入口逐仓写入 `.trellis/spec/` 并更新索引」。证据：`23号:93`/`:156`/`:193-194` 实测否定该两路径。
23. **【implement 批次 2 回滚验证·high·unconfirmed】** 改 `implement.md:29`/`:62`：删除「manifest 冲突跳过天然保护」与「托管块 `refresh --dry-run`」作为 L0 验证手段，改为 git 快照+直接核验各仓 spec 文件内容，避免假绿。证据：`23号:100` manifest 与 L0 无关、`:156` dry-run 清单无 L0/spec/iron-rules 条目。
24. **【prd/design 裁决③+implement1.3·high·unconfirmed】** 同步旧口径：改 `prd.md:125`「③iron-rules.md=补齐（托管块发放层）」、`design.md:81`「由托管块机制发放补齐」、`implement.md:17`「路径裁决③定」为 spec+mem recall 路径。证据：本轮 grep 确认三处旧措辞仍在，仅真源 `:299` 已改。
25. **【design 验收清单与清理表·medium·unconfirmed】** 改 `design.md:89`「改真源→refresh→≥3 harness 必读文件哈希更新」与 `:73`「19 号草稿落盘→托管块发放→各 harness 派生」为 spec+mem recall 口径，消除与 `:31`「原机制不可行」的内部矛盾。证据：grep 命中 `:73`/`:81`/`:89`。
26. **【19 号草稿旧发放口径回灌·medium·unconfirmed】** 改 `19-general-rules-final.md:267`/`:273`/`:275`/`:364` 的「托管块机制发放/refresh 发放」措辞，或在 `implement.md:15` 加「落盘以真源 :6/:299 为准、草稿旧口径不照抄」覆盖说明。证据：本轮 grep 确认四处旧措辞，`implement.md:15` 指定其为落盘正文来源。

---

## 五、批次 2 影响（14 条）

1. **【必须闭环·真源自相矛盾】** L0 真源 §4.2 第 299 行已改为「托管块不可承载、走 spec+mem recall」却紧邻第 300 行仍写「按裁决③以托管块发放补齐处置」，批次 2 发放内容直接依赖真源口径，发放前须先删改第 300 行残留旧表述（`absolute-general-rules.md:299-300`；confirmed 复核已复现）。
2. **【必须闭环·发放方式未裁决】** 真源第 6/299 行把「批量发放由子代理蜂群逐仓 Edit 完成（非脚本，合 M-02）」写成确定结论，但 23 号报告 `:216`/`:229` 明确 M-02 禁自写脚本与逐仓写入的冲突尚未裁决、需主人裁定，批次 2 究竟用脚本还是子代理逐仓写入必须先请主人拍板（`absolute-general-rules.md:6,299`；confirmed）。
3. **【必须重写·方法前提被证伪】** `implement.md` 批次 2 的 2.1/2.2/2.3（`:22-24`）仍按「改真源→refresh→哈希对比」和「仓内改托管块→refresh→冲突跳过」设计，而这两条恰被 23 号报告实测否定（结论①`:93`、结论④`:156`、路径 A✗`:193-194`），须整体改为逐仓 spec+index 发放。
4. **【必须重写·验证与回滚假绿】** 批次 2 回滚「manifest 冲突跳过天然保护」（`implement.md:29`）与验证「`refresh --dry-run`」（`:62`）均无法验证 L0 发放——SHA-256 manifest 只保护 CLI 自家资产、dry-run 清单无任何 spec/iron-rules/L0 条目，须改用逐仓 spec 文件存在性+内容哈希+mem recall 命中作验收。
5. **【发放内容必须调整·index 落点不统一】** 报告 `:201`/`:216` 要求「各仓 `.trellis/spec/index.md` 索引表加一行」，但实测 B 组 8 仓（Dark-viewer/Display-preset/EAappEmulater/Hanime1-improve/Linuxdo-fav/southplus-script/bar-qd/ALL-SUB-HUB）全部无 `spec/index.md`、只有 `guides/index.md`，唯 MNPDB-website 有 `spec/index.md`，故 index 目标层须按仓改为 `guides/index.md` 或新建 `spec/index.md`。
6. **【发放前先补·索引作用域实测】** packages 键决定 mem recall 返回的 spec 作用域与索引路径（`session-utils.js:86-114 resolveSpecScope`，材料证据），而报告把 spec+mem recall 定为唯一路径却未把 packages 约束与该路径挂钩，批次 2 发放前须逐仓核验 packages/specScope 配置，否则写入的 L0 摘要可能不在 recall 作用域内。
7. **【发放前先补·召回命中与操作提示】** 23 号报告实测 mem recall 默认 3-hit 上限并伴 search incomplete/results limited 警告（`:161-165`），未评估其对刚写入 L0 摘要的召回影响，批次 2 须补「用 `--limit` 或精确 query 确保命中」提示；另实测 mem recall 实时扫描（`discoverDocs`）无需前置建索引，不可误做初始化。
8. **【发放前先补·平台装配实况】** 报告 `:217` 把 refresh 六色开关当作平台覆盖面、泛称覆盖 6 平台，实测 `platforms --json` 该试点仓只装 codex；批次 2 确定 6 harness 落位前须先跑 platforms 核实各仓真实装配状态，不能据开关列表推断发放范围。
9. **【上游文档未同步·会走错路径】** `prd.md:125` 与 `design.md:81` 裁决③仍是「托管块发放」旧口径，`implement.md:17` 批次 1.3「iron-rules 缺位修复，路径裁决③定」会因此走错路径；`design.md:73` 清理表、`:89` 验收清单（改真源→refresh→≥3 harness 哈希更新）同属被证伪判据，须一并同步为 spec+mem recall 口径。
10. **【落盘来源污染·须先清理】** `implement.md:15` 指定把 19 号草稿正文写入真源作落盘来源，但实测 `19-general-rules-final.md:267`/`:273`/`:275`/`:364` 仍写「经 mini-trellis 托管块机制发放/改本文件→refresh 发放」，照抄会把已修正的旧发放口径写回真源、回滚本次修正，批次 1.1 落盘前须先清理这些表述。
11. **【机制结论≠实施可操作】** 报告「spec+mem recall 唯一可行」仅是机制层结论，只测 MNPDB 单仓且自认无批量发放命令、脚本冲突未裁决、16 仓其余未跑 dry-run（`:211`/`:216`/`:226`/`:229`），未给 16 仓清单、各仓 spec 现状与短摘要内容模板，批次 2 不能直接照搬执行。
12. **【报告漏测项·按同法补测】** 报告对与托管块机制强相关的 doctor、platforms、uninstall、migrate 及 upgrade/migrate 发放能力未测未论证，§4 只披露 refresh 未测其它仓；批次 2 前须补测这些子命令并对 16 仓其余仓按同法抽样 dry-run。
13. **【无实质影响项】** 其余红队发现（`--help` 命令数 11 vs 9、判定分布 28 vs 27、dry-run Exit code=1 实为 conflict→`report.ok=false`、manifest/agents.md 口径溢出、21 号报告出处误植与零引用、packages→stdout 链路）均属报告精度或流程问题，不改变 23 号核心结论「mini-trellis 无用户自定义必读内容注入通道」，对批次 2 发放形态无实质影响。
14. **【未核验项不下结论】** 风险裁决第 15 条「packages 决定 mem recall 的 spec 作用域」所引 `session-utils.js` 源文件在给定路径及全包搜索均不存在，判 `unconfirmed`，批次 2 涉及该机制时须另行取得源码核验，不据本条下结论。

---

## 六、核心结论裁决（终审）

1. **核心结论稳固，不予推翻**：23 号报告「mini-trellis 0.3.2 无用户自定义必读内容注入通道」经五视角反向证伪成立；packages→stdout 链路只到 stdout 不写文件，不构成对核心结论的推翻。
2. **主阻断为执行链而非结论**：批次 2 的 4 项高危全部落在「真源口径自洽 + 发放方式裁决 + implement 方法/验证前提」上，须在发放前闭环，否则会出现发不出去、发错位置或假绿。
3. **两项须主人裁定**：①真源 `:300` 旧表述的删除/改写（技术修正，可直接执行）；②M-02 禁自写脚本与逐仓写入的冲突（需主人拍板，报告与真源均不得单方面写成已闭环）。
4. **精度与流程项按严重度分批修**：low 项随报告再版一并修（命令数、判定分布、措辞标注）；medium 项补测补披露（doctor/platforms/uninstall/migrate、packages 作用域、六色标志、index 落点、跨报告差异来源）；`unconfirmed` 项先取证再定论。

---

## 七、落盘校验（本报告自身执行）

> 本报告写盘后由撰写子代理执行只读校验，命令与输出如下；校验不改变任何被审文件。

**校验 1｜文件存在与章节结构**
命令：`F=".../research/24-redteam-23-final.md"; ls -l "$F"; grep -nE "^## |^### 复核|^### 2\.[12]" "$F"`
输出：文件存在（35202 字节，2026-11-22 00:50 写入）；章节标题 12 个齐备——〇摘要(:12)、一输入与方法(:23)、二风险裁决(:34，含 2.1 confirmed 25 条 :36 / 2.2 unconfirmed 1 条 :116)、三阶段二复核(:122，含复核 1-4 :124/:134/:147/:155)、四处置建议(:165)、五批次 2 影响(:198)、六核心结论(:217)、七落盘校验(:226)。

**校验 2｜条目计数（按行范围精确校验）**
- `grep -cE "^\*\*裁决 [0-9]+｜" "$F"` → `26`（风险裁决 26 条 ✓）
- `sed -n '165,197p' "$F" | grep -cE "^[0-9]+\. \*\*【"` → `26`（处置建议 26 条 ✓）
- `sed -n '198,216p' "$F" | grep -cE "^[0-9]+\. \*\*【"` → `14`（批次 2 影响 14 条 ✓）
- `grep -cE "^### 复核 [0-9]" "$F"` → `4`（阶段二复核 4 条 ✓）
- unconfirmed 项：裁决 15（packages recall 作用域，源文件 `session-utils.js` 不存在）✓ 单列于 2.2。

**校验结论**：报告已完整落盘至唯一授权产出文件，章节结构与条目计数与三路终审输入一致；全程只读，未修改任何被审报告或真源文件，未执行任何 git 操作。

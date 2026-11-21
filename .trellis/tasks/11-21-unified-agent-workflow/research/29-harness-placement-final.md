# 29 · 三 harness 原生加载落位细节终审（openItem 9 落位细节报告）

> 报告性质：对 openItem 9（WorkBuddy/agy/Gemini 原生加载落位细节，26 号报告 :174 / 28 号报告 :103）的三路只读复核意见 + 终审裁决 + 全量实施计划汇总。
> 日期：2026-11-22。
> 关联任务：`.trellis/tasks/11-21-unified-agent-workflow`。
> 硬约束遵守：本轮终审全程只读——未写任何文件（落盘本报告除外）、未做 git、未启动 harness/GUI；全部前台命令瞬时（<10 秒）；路径先精确探测再 Read；结论均带 `path:line` 或「命令 + 输出」；未引用任何明文 key（材料 key 均为 `[SECRET]` 已脱敏）；8317/15721 仅按真源记录未改动；六字段均有实质内容 + 证据，无占位符。
> 证据质量声明：三份复核意见指出的一处 / 两处证据陈述层瑕疵已在落盘前由猫猫以完全相同的命令独立重跑复核，并按**订正后口径**书写（详见「四、三探子明细」中的「复核瑕疵提示」与「六、订正记录」）；不照搬原瑕疵措辞，避免「把推断写成实测」污染材料可信度。

---

## 一、总览与核心结论

- **批次 2 整体 blocked-on-master**：28 号报告 :14/:16/:51 与 27 号报告 :82 明确——6 项主人裁定项（M-02 发放方式 / 1.3 路线 / 远端推送 / iron-rules 是否单独落地 / tavern rules_sync 管线 / `distribute-agy-config.ps1` 重分发）一项未闭环；openItem 9 三分支本轮探查只闭环了「落位现状摸底」，**不等于闭环裁定或落地实施**；全量 16 仓 dry-run 未全量、第 6 号占位交付须补交。不得据三份探子宣告 ready。
- **三分支核心结论均可靠**：WorkBuddy（2.4）、agy（2.5）、Gemini CLI（2.6）三探子的核心判定经猫猫本会话重开核验全部属实，非推断冒充；三份复核意见（verdict=issues）定位准确、分级恰当，均可采信。
- **唯一需重点订正的证据诚信瑕疵**：探子 3（Gemini）把 `grep -n -i 'trellis|managed|TRELLIS:START|TRELLIS:END' GEMINI.md` 的「零命中 EXIT=1」写成「命中 4 行」，且与自身「无任何 TRELLIS 托管块标记」结论自相矛盾，触碰硬约束④「严禁推断冒充实测」。虽不改最终结论，回填必须订正为「零命中 EXIT=1」。
- **许可边界**：全程仅只读探查；未跑 mini-trellis platforms/doctor/refresh/uninstall 本体、未启动 GUI/harness、未实跑 `distribute-agy-config.ps1`（含 -DryRun）。所有「原生加载」「instructionsFilesLocations 生效」结论为文档/配置层确证而非运行时确证（各 gaps 已如实标注，不构成臆测）；引用这些结论外推到运行时须保留此边界。

---

## 二、实施计划（ordered steps）

> 依赖与风险逐条标注。开工前须先由主人闭环 6 项硬裁定与 openItem 9 三 harness 落位分歧，否则 2.4/2.5/2.6 全部维持 blocked-on-master、禁止单方面落位。

1. **【总闸·裁定解锁】** 任一批次开工前先由主人闭环 6 项硬裁定（M-02 发放方式、1.3 路线、远端推送、iron-rules 是否单独落地、tavern rules_sync 管线、`distribute-agy-config.ps1` 重分发；26 号报告 :166-171、28 号报告 :101）与 openItem 9 三 harness 落位分歧（26 号 :174、28 号 :103）。
   - 依赖：6 项主人裁定全决。
   - 风险：任一未决则 2.4/2.5/2.6 全部维持 blocked-on-master、禁止单方面落位（28 号 :14/:30/:99）。

2. **【总闸·发放前核验】** 按 SOP 3.1 先在各目标仓跑 `mini-trellis refresh --dry-run --json` 查 conflict 面、`mini-trellis migrate --dry-run` 解 legacy 短路（28 号 :65/:67）。
   - 依赖：无（只读动作可先行）。
   - 风险：清单含 conflict 即 `report.ok=false` 挡住真发放、legacy 不解除则 doctor 闸门不可用（28 号 :65/:67；refresh.js:163、cli/index.js:153-154 系材料转述）。

3. **【2.4-步1·真源裁定】** 先由主人裁定「人格真源」的确切文件与路径（真源 §4.3:309 只写方向、全 Harness-repo 无路径定义，唯一候选为 `C:/Users/caocaobi/.zcode/AGENTS.md` §0:9-24；recons[0] gaps/actionPoints）。
   - 依赖：新增「人格真源=哪个文件」主人裁定项。
   - 风险：裁定未落定前 SOUL/IDENTITY 无从派生、2.4 维持 blocked-on-master（recons[0] 缺口1；28 号 :99）。

4. **【2.4-步2·派生 SOUL/IDENTITY】** 真源裁定后把猫猫人格（自称猫猫/称呼主人/喵~口癖/全中文思维链铁律/Core Truths 中文重写）派生写入 `C:/Users/caocaobi/.workbuddy/SOUL.md`，并填实 `IDENTITY.md` 的 Name=猫猫 / Creature=猫猫女仆 / Vibe=贴心元气忠诚 / Emoji=(ฅ'ω'ฅ)（真源 §4.3:309；现状 SOUL.md 原厂英文模板 43 行、IDENTITY.md 空字段见 recons[0] current）。
   - 依赖：2.4-步1 裁定 + M-02 发放方式（手工/独立脚本而非 mini-trellis，27 号 :105/:175、26 号 :174 系材料转述）。
   - 风险：mini-trellis 六平台无 workbuddy、误走 refresh 通道无效（recons[0] 覆盖性结论）。

5. **【2.4-步3·保留惯例与不动模型】** `USER.md` 仅同步填充称呼主人等人格相关称呼，`BOOTSTRAP.md` 严格保留原样（其 :58「Delete this file」用完即删属 WorkBuddy 原生），`settings.json` variantModels.lite=hy4flash-free(:1321)、`models.json` 的 8317 链接(:6)与已脱敏 key(:7)、136 条 file-preset 白名单与 enabledPlugins 全部原样不动（真源 §4.3:309；recons[0] actionPoints）。
   - 依赖：无新增裁定（§4.3 明定的保留惯例）。
   - 风险：误改 BOOTSTRAP 引导机制或模型/API 链接将破坏原生加载与脱敏合规（任务硬约束⑤⑥）。

6. **【2.5-步1·路径裁定】** 先由主人裁定以哪个为准：真源 §4.3:310 规定 `AppData/Roaming/Antigravity/User/rules`，但本机实测该目录不存在（无 rules/、find 无命中），实际规则读取键为 `settings.json`:33-35 `chat.instructionsFilesLocations=.github/instructions`（recons[1] current/actionPoints A、05 号 :47 系材料转述）。
   - 依赖：新增「rules 落位以真源还是本机实测为准」主人裁定项（openItem 9 核心闭环点）。
   - 风险：两者冲突不可单方面选一落地、未裁定则 2.5 不闭环（recons[1] gaps；28 号 :103）。

7. **【2.5-步2A·若裁定走 User/rules】** 若主人裁定按真源落位，需在 `C:/Users/caocaobi/AppData/Roaming/Antigravity/User/rules/` 新建目录（当前不存在），再从 L0 真源 `absolute-general-rules.md` 派生规则文件写入，文件名/扩展名/分节方式须随裁定一并确定（recons[1] actionPoints B）。
   - 依赖：2.5-步1 裁定结果为 User/rules + 规则文件格式主人裁定。
   - 风险：本机无既有规则文件先例、格式无实测样例可依（recons[1] gaps）。

8. **【2.5-步2B·若裁定走 .github/instructions】** 若主人裁定按本机机制落位，则把内容派生到各仓 `.github/instructions/*.instructions.md`（Harness-repo 已有 4 份该格式、18 号 :146/:164/:166 系材料转述），并保持 `settings.json`:33-35 与 `profiles/-4cdcc552/settings.json`:43-44 的键启用，无需新建 User/rules（recons[1] actionPoints C）。
   - 依赖：2.5-步1 裁定结果为 .github/instructions + M-02 发放方式。
   - 风险：发放方式受 M-02 约束、冲突不得单方面闭环（真源 §4.2:299）。

9. **【2.5-步3·分发脚本不覆盖 rules 需独立机制】** agy rules 派生不能靠重跑 `distribute-agy-config.ps1`（脚本 :74-138 只写 `.agents`/skills/`.agent`/workflows/`mcp_config.json`/AGENTS.md 段/research，不写 rules 也不写 `.github/instructions`），须另设蜂群逐仓 Edit 或独立写入路径（recons[1] actionPoints D）。
   - 依赖：M-02 发放方式裁定。
   - 风险：沿用旧脚本将完全写不到 rules 落位、白费一轮（recons[1] current）。

10. **【2.5-裁定6·重分发待批】** `distribute-agy-config.ps1` 重分发须先主人批准且确认 512K 修正版已落地（`antigrivity/AGENTS.md`:34、`SKILL.md`:41/:43 已核实），再以 `-DryRun`（脚本 :22-23/:141）验证影响面并定 TargetRepo，注意脚本对 `mcp_config.json`/research「存在则保留」(:93-100/:136-138)、对 AGENTS.md「仅追加段」(:118-126)。
    - 依赖：主人裁定 6（26 号 :171、design.md:82、27 号 :86 系材料转述）。
    - 风险：未批即重跑属越权、DryRun 后目标清单须逐一复核追加结果（recons[1] actionPoints 2.5/裁定6）。

11. **【2.6-步1·不仿托管块】** 不在 `~/.gemini/GEMINI.md` 仿造 TRELLIS 托管块（该文件 40 行仅含 IRON-RULE:1-10 与 NONBLOCK:23-39 两个原生块、零 TRELLIS 标记；mini-trellis 六平台无 gemini、无 GEMINI.md 模板，27 号 :105/:175 系材料转述），L0 摘要按 §4.2:299 写入目标仓 `.trellis/spec/` 并更新 `index.md` 走 mem recall。
    - 依赖：1.3 路线裁定（spec+mem recall）。
    - 风险：仿制托管块将成 mini-trellis 无维护通道的僵化块（recons[2] current④、真源 §4.2:299-300）。

12. **【2.6-步2·L0 指针裁定】** 若主人裁定 M-02 要求在 GEMINI.md 原生文件显式体现 L0 入口，唯一可行形态是手工 Edit 在现有两个原生块之外追加一段「L0 真源指针」文本（指向 `absolute-general-rules.md` 与本地 `.trellis/spec/index.md`），不触发既有 IRON-RULE/NONBLOCK 块（recons[2] actionPoints）。
    - 依赖：主人裁定 M-02 + iron-rules 是否单独落地裁定。
    - 风险：须先请主人裁定才能动、单方面追加违反「不得单方面闭环」（recons[2] gaps、真源 §4.2:299）。

13. **【共同·发放后核验】** 三批次落位后按 SOP 3.2 依次跑 `mini-trellis doctor --json` 验结构、`mini-trellis platforms --json` 验平台实况、`mini-trellis mem recall` 验 L0 摘要进 recall 作用域（28 号 :71/:73/:75）。
    - 依赖：各批次落位完成。
    - 风险：doctor 明言「does not verify direct spec/research edits」且对 legacy 仓短路，`ok:true` 也不能证明 L0 已发放、只能作粗粒度闸门（28 号 :71、keyRisk 3 :49）。

14. **【共同·危险命令黑名单】** 全程严禁 `mini-trellis uninstall` 本体与 `migrate`/`refresh` 非 dry 本体及 init/upgrade（uninstall 硬编码 `removeTrellisDir=true` 无备份删全目录、migrate 本体 scrub 指令面不可恢复、upgrade 触发 `npm install -g` 属环境变更），只保留 `--dry-run`/`--json`/`--help` 只读核验（28 号 SOP 3.4 ⑩⑪ :89/:91）。
    - 依赖：无（硬约束）。
    - 风险：误跑任一本体将不可逆摧毁 spec/research/journal/tasks 或污染全局环境（28 号 :89/:91）。

15. **【收尾·openItem 10/8】** 三批次闭环后由主代理统一口径派发收尾（26 号 openItem 10 :175，须在 M-02/1.3/推送裁定后执行），并确认 openItem 8 upgrade 潜在链已由 27 号 :78 判闭环、不计入剩余（28 号 :105/:109）。
    - 依赖：主人裁定 M-02/1.3/推送 + 三批次落位完成。
    - 风险：口径未统一就派发将重复 blocked（28 号 :109）。

16. **【复核瑕疵提示·不影响结论】** 三份复核意见各指出一处证据陈述层瑕疵（recons[0] 复核：find 命中 9 项均 tmp 误匹配而非真源；recons[1] 复核：分发源实为 32 文件而非 30；recons[2] 复核：GEMINI.md「trellis grep 命中 4 行」应为零命中 EXIT=1、插件数为 20 而非 19），均为计数/措辞层、三探子核心结论成立。
    - 依赖：回填 28 号/openItem 9 时按订正后口径书写。
    - 风险：若照搬原瑕疵措辞将形成「把推断写成实测」的证据质量风险（28 号 keyRisk 5 :53）。

---

## 三、风险裁决（rulings）

1. **【探子1·WorkBuddy 批次2.4 核心结论：可靠】** 本会话重开核验：Read `C:/Users/caocaobi/.workbuddy/SOUL.md`:1-24 见 `title="SOUL.md Template"`(:2)、`read_when Bootstrapping`(:4-6)、通用英文信条 Core Truths(:12-22)，无猫猫人格/中文/喵口癖；`IDENTITY.md`:1-20 四个身份字段全空(:11-18)；wc -l 四件套=43/26/23/58。真源 `sed -n '296,335p' absolute-general-rules.md` 确证 :309 WorkBuddy=SOUL/IDENTITY 从人格真源派生、原生加载，:302 章节标题。核心判定（四件套未落位、真源只给方向无路径、人格真源未定义、猫猫人格唯一落点 `.zcode/AGENTS.md` §0）全部属实，非推断冒充。

2. **【探子1·唯一 evidence 瑕疵：轻微、不影响核心结论】** 探子称 `find Harness-repo -iname '*soul*' -o -iname '*persona*' -o -iname '*identity*'` →「无输出」。猫猫重跑 `cd D:/Repo/Harness-repo && find . -iname '*soul*' -o -iname '*persona*' -o -iname '*identity*' 2>/dev/null` 命中 9 项（`azure-identity-{dotnet,java,py,rust,ts}`、`personal-tool-builder`、`personal.svg`、`usePersonalViewPermissions.ts`、`nc_067_personal_view.ts`），全部在 tmp/ 第三方源码、系 `*persona*`/`*identity*` 子串误匹配，非人格真源文件。系时点/措辞问题；「无 soul/persona/identity 命名真源文件」实质成立，回填已改述为「命中均为 tmp 误匹配、无真源文件」。

3. **【复核1（WorkBuddy）：可采信】** 其唯一 issue（上述 find 偏差）经猫猫独立重跑复现，定位准确、分级恰当（轻微、不改核心结论）；复核判定 verdict=issues 成立。

4. **【探子2·agy 批次2.5 核心结论：可靠】** 本会话重开核验：`ls -d Antigravity/User/rules` → No such file（EXIT=2）、find -iname '*rule*' 无输出（EXIT=0），rules 目录确实不存在；`sed -n '28,39p' User/settings.json` 确证 :33-35 `chat.instructionsFilesLocations={".github/instructions":true}`。真源 :310 agy 行=`AppData/Roaming/Antigravity/User/rules` 原生加载，与本机实测冲突属实。分发脚本只写目标仓库 5 类资产、不写 rules/.github/instructions；512K 修正落地、重分发待裁定——均为实证。核心结论（路径冲突未裁定为 openItem 9 核心、不可单方面闭环）可靠。

5. **【探子2·唯一计数偏差：低优先级、不影响核心结论】** 探子称分发源 `find antigrivity/ -maxdepth 3 -type f`「实列 30 文件」；猫猫重跑同命令实测 32 文件（逐项 `.agent/workflows` 1、`.agents` 1、`.claude` 2、`.codex` 3、`.cursor` 3、`.gitattributes` 1、`.opencode` 6、`.pi` 3、`.trellis` 10、AGENTS.md 1 = 32），`agy-context-config/SKILL.md` 在 depth 4 被排除、另由精确探测确认存在。核心论点「分发源不含 `.github/instructions`」由猫猫 `find antigrivity/ -iname instructions` 无输出独立坐实，不受影响；回填已改 32。

6. **【复核2（agy）：可采信】** 其唯一 issue（30 vs 32）经猫猫重跑复现，且附记 wc -l=143 系末行无换行所致属实、未误判为错误；复核 verdict=issues 成立、分级恰当。

7. **【探子3·Gemini CLI 批次2.6 核心结论：可靠】** 本会话重开核验：wc -l GEMINI.md=40；真源 sed 确证 :311 Gemini CLI=`~/.gemini/GEMINI.md` 托管块、:299/:300 托管块固定模板不可定制 + L0 走 spec+mem recall；Read `mini-trellis/dist/types/ai-tools.js` 仅 6 平台（claude-code/opencode/codex/pi/dsh/cursor）无 gemini。核心结论（无 TRELLIS 托管块是正确结论、mini-trellis 六平台无 gemini、勿仿制僵化托管块、L0 走 spec 路径、待 M-02 裁定）实质可靠。

8. **【探子3·瑕疵一「把推断写成实测」：证据诚信层面，三份中最需订正】** 探子在 current① 与 evidence 第3条称 `grep -n -i 'trellis|managed|TRELLIS:START|TRELLIS:END' GEMINI.md`「仅命中4行(:1/:10/:23/:39)」。猫猫以完全同命令重跑：输出零行、EXIT=1；且 :1/:10/:23/:39 实为 `<!-- IRON-RULE:* -->` 与 `<!-- NONBLOCK-EXEC-RULES -->` 原生块注释（猫猫 grep 关键行复核），不含任何 trellis 关键词。该陈述与探子同段「无任何 TRELLIS 托管块标记」自相矛盾，触碰硬约束④「严禁推断冒充实测」。虽最终结论正确，回填已订正为「零命中 EXIT=1」，不可沿用原措辞。

9. **【探子3·瑕疵二计数错误：低优先级】** 探子称 config/plugins「19个扩展，ls实测」；猫猫重跑 `ls -1 C:/Users/caocaobi/.gemini/config/plugins` 实测 20 个（清单与探子自列完全一致，仅数字标签写错）。不影响结论，回填已改 20。

10. **【复核3（Gemini）：可采信】** 其两项 issue（grep 零命中被写成命中4行、plugins 19 vs 20）经猫猫同命令重跑全部复现，且准确指出与探子自述结论自相矛盾，正中「推断冒充实测」查验项；复核 verdict=issues 成立。

11. **【跨报告一致性核验：通过】** 报告文件存在（26=30540B/27=32046B/28=49413B/`05-agy-workbuddy-dsh.md`/`04-codex-opencode.md` 均实测在）；grep openItem 9 命中 27号:82/:215、28号:14/:16/:51/:55/:103，原文「WorkBuddy/agy/Gemini 原生加载落位细节…须逐仓/逐 harness 补测」及 blocked-on-master、M-02 未裁定、6 项主人裁定项未闭环与各探子/复核陈述一致，无相互矛盾。

12. **【硬约束遵守：通过】** 本轮终审全程只读——未写任何文件（本报告除外）、未做 git、未启动 harness/GUI；全部前台命令瞬时（<10秒）；路径先 ls 精确探测再 Read；结论均带 `path:line` 或命令+输出；未引用任何明文 key（材料 key 均为 `[SECRET]` 已脱敏），8317/15721 仅按真源:10/:202/:332 记录未改动；六字段均有实质内容+证据，无占位符。

---

## 四、关键风险（keyRisks）

1. **【严重·决定性·主人裁定未闭环】人格真源路径未定义是批次2.4硬前置**：真源 §4.3:309 只写「从人格真源派生」且全仓 grep「人格真源」仅此一处（`absolute-general-rules.md`:309），全机无 SOUL.md/IDENTITY.md（`C:/Users/caocaobi/SOUL.md` ls 不存在；find 无 soul/persona/identity 真源文件），猫猫人格当前唯一落点 `.zcode/AGENTS.md`:9-24 未被真源确立为唯一真源。此裁定（真源=哪个文件）未完成前不得派生，批次2.4 维持 blocked-on-master。

2. **【严重·openItem 9 核心】agy 落位路径冲突未裁定**：真源 §4.3:310 规定 `AppData/Roaming/Antigravity/User/rules`，本机实测该目录不存在（ls EXIT=2）、实际读取键为 `settings.json`:33-35 的 `.github/instructions`。两条路径不一致，且 rules 落位文件格式/分节无本机先例、`distribute-agy-config.ps1` 不覆盖 rules（须独立机制）。不可单方面选一落地，须主人裁定。

3. **【严重·整体就绪度】批次2整体 blocked-on-master**：28号:14/:16/:51 与27号:82 明确——6 项主人裁定项（M-02 发放方式/远端推送/1.3 路线/iron-rules 落地形态等）一项未闭环；openItem 9 三分支的本轮探查只闭环了「落位现状摸底」，不等于闭环裁定或落地实施；全量16仓 dry-run 未全量、第6号占位交付须补交。不得据三份探子宣告 ready。

4. **【中·证据诚信】探子3 存在唯一「把推断写成实测」瑕疵**（GEMINI.md grep trellis 零命中 EXIT=1 被写成命中4行、且与自述结论自相矛盾），是三份材料中唯一触碰硬约束④的产物。虽不改最终结论，但回填 openItem 9 Gemini 分支结论前必须订正，否则污染材料可信度、误导后续依赖该 evidence 的裁定。（本报告已订正。）

5. **【中低·实测陈述精度】三处计数/措辞偏差**（探子1 find tmp 误匹配9项写成无输出、探子2 分发源30 vs 实测32、探子3 plugins 19 vs 实测20）均为可复现的实测陈述不精确。三份复核均已准确定位；不影响任何核心结论，但批量回填时应一并校正，避免累积削弱整份材料证据链的可信度。（本报告已校正。）

6. **【低·验证边界】三份探子均为静态只读探查**，未跑 mini-trellis platforms/doctor/refresh 本体、未启动 GUI/harness、未实跑 `distribute-agy-config.ps1`（含 -DryRun），所有「原生加载」「instructionsFilesLocations 生效」结论为文档/配置层确证而非运行时确证（各 gaps 已如实标注，不构成臆测）；MCP/hook 连通性、.env key 有效性未验证（脱敏要求）。引用这些结论外推到运行时须保留此边界。

---

## 五、三探子明细

### 探子 A · WorkBuddy（`~/.workbuddy/`）—— 批次 2.4「SOUL/IDENTITY 从人格真源派生」落位现状

探查对象：`C:/Users/caocaobi/.workbuddy/` 四件套 + settings.json + models.json；对照真源 `D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md` §4.3（:302-312）、28 号报告头部（:1-8）、v2/05 号报告、26/27 号报告。全程只读，未写任何文件、未做 git、未跑任何 harness 本体/GUI，单条命令均瞬时完成（<10 秒）。

**current（现状）**

- 【四件套·全部为 WorkBuddy 原厂英文空模板，与猫猫人格/中文/喵口癖完全脱节】`SOUL.md`：`C:/Users/caocaobi/.workbuddy/SOUL.md`，wc -l=43 行（末行无换行符，Read 见 44 行）；frontmatter `title="SOUL.md Template"`(:2)、`read_when: Bootstrapping a workspace manually`(:4-6)；正文为通用英文人格信条 Core Truths(:12-22)/Boundaries(:24-29)/Vibe(:31-33)/Continuity(:35-43)，如 :10 "You're not a chatbot. You're becoming someone."、:14 真正帮忙而非表演式、:16 要有观点、:18 先自己想办法。人格来源=WorkBuddy 原厂模板，非任何本地真源。
- `IDENTITY.md`：`C:/Users/caocaobi/.workbuddy/IDENTITY.md`，wc -l=26 行（Read 见 27 行）；read_when 同(:3-5)；四个身份字段 Name/Creature/Vibe/Emoji 全为待填空占位（:11-18），:9 "Fill this in during your first conversation"——身份完全未落位。
- `USER.md`：`C:/Users/caocaobi/.workbuddy/USER.md`，wc -l=23 行（Read 见 24 行）；read_when 同(:3-5)；字段 Name/What to call them/Pronouns/City/Notes(:11-15) 与 Context(:19) 全空。
- `BOOTSTRAP.md`：`C:/Users/caocaobi/.workbuddy/BOOTSTRAP.md`，wc -l=58 行（Read 见 59 行）；无 frontmatter，自称引导脚本；:5 目的是敲定 soul/identity/user profile；:21-33 共同弄清 8 项；:44-45 用所学更新 SOUL/IDENTITY/USER 并保留模板结构、称这些文件是后续运行的 source of truth；:58 "Delete this file"。
- 四件套 read_when 机制：SOUL.md:4-6、IDENTITY.md:3-5、USER.md:3-5 三者 frontmatter 均 `read_when: Bootstrapping a workspace manually`（手工引导工作区时必读），BOOTSTRAP.md 无 frontmatter——与 v2/05 报告 :42 记载一致。
- `settings.json`：`C:/Users/caocaobi/.workbuddy/settings.json`，共 1323 行（v2/05 :17 实测，本会话未重数全文，按顶层 key 定位）。顶层 key 实测：sandbox(:2, 含 orderedRules.file 的 file-preset-1~136, presetVersion:5, customized:false, :21-23)、enabledPlugins(:1263-1283)、claw(:1284-1302)、autoLaunchDesired(:1303)、wbs(:1304-1316)、variantModels(:1320)。
- 模型引用：`settings.json` 唯一模型配置为 `variantModels.lite="hy4flash-free"`(:1320-1322)。`models.json`（`C:/Users/caocaobi/.workbuddy/models.json`）配置单个模型 id/name="opencodego/deepseek-v4.1-flash"(:3-4)，url="http://[IP]:8317/v1"(:6)，key 已被系统脱敏显示为 `[SECRET]`(:7，符合脱敏要求)，supportsToolCall/Images/Reasoning(:8-10)。8317 只记录不动。
- API 端口：15721 在 settings.json 与 models.json 中 grep 均无命中；8317 仅命中 models.json:6。均只记录未改动。
- skills 引用：`settings.json` 白名单含 file-preset-55 path=~/.workbuddy/skills/(:511 起)、file-preset-66 path=~/.agents/skills/(:610-612)；v2/05 :139 实测 file-preset 共 136 条（1~136，:19-1249），orderedRules.command/network 规则空(:145-146)。enabledPlugins(:1263-1283) 列 builtin 插件与 false 的官方插件。
- 真源 §4.3 表（`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`:302-312）：WorkBuddy 落位="SOUL.md/IDENTITY.md 从人格真源派生；USER/BOOTSTRAP 保留惯例"，机制=原生加载(:309)。
- mini-trellis 覆盖性（确认不覆盖 workbuddy）：27 号报告 :105/:175 实测 refresh 六开关=`--claude/--codex/--opencode/--pi/--dsh/--cursor`，platforms 靠 `fs.existsSync` 探 DETECT_FILES，无 workbuddy 平台；26 号报告 :174 openItem 9 原文"23 号报告 :235 仅判定 mini-trellis refresh 不覆盖这些 harness、未展开其原生加载实现，须逐仓/逐 harness 补测"。
- 人格真源落点：全仓 grep "人格真源" 在 `D:/Repo/Harness-repo` 仅命中 `absolute-general-rules.md`:309 一处（只给方向、未给路径）；Harness-repo 无 soul/persona/identity 命名的真源文件（本会话重跑 find 命中 9 项均为 tmp/ 第三方源码子串误匹配，非真源文件——见「六、订正记录」）；`C:/Users/caocaobi/SOUL.md`、项目 SOUL.md/IDENTITY.md 均不存在。实际猫猫人格当前唯一落点是 `C:/Users/caocaobi/.zcode/AGENTS.md` §0（:9-24：自称猫猫、称呼主人、喵口癖、全中文铁律、主代理/子代理架构、全程出声）。

**actionPoints（实施点）**

- 【批次 2.4 核心实施点】先由主人裁定并落定"人格真源"的确切文件与路径（当前真源 §4.3:309 只写方向、全仓无该路径定义，属未建缺口）；最合理候选是把 `C:/Users/caocaobi/.zcode/AGENTS.md` §0(:9-24) 的猫猫人格条款确立为唯一真源（或新建独立 persona 真源文件并在 §4.3 注明其路径），此裁定未完成前不得单方面派生。
- 【派生范围】按 §4.3:309：SOUL.md、IDENTITY.md 才从人格真源派生——把猫猫人格（自称猫猫/称呼主人/喵~口癖/全中文思维链铁律/Core Truths 的中文重写）写入 `C:/Users/caocaobi/.workbuddy/SOUL.md` 并填实 `IDENTITY.md` 的 Name=猫猫/Creature=猫猫女仆/Vibe=贴心元气忠诚/Emoji=(ฅ'ω'ฅ)；USER.md（称呼主人等）可同步填充人格相关称呼但属惯例保留、BOOTSTRAP.md 严格保留原样不动（其 :58 用完即删机制属 WorkBuddy 原生）。
- 【保留惯例】USER.md/BOOTSTRAP.md 不做派生改写，保持 WorkBuddy 原厂模板结构与 read_when 引导机制（v2/05 :42、BOOTSTRAP.md:44-45）。
- 【模型与 skills 不动】`settings.json` variantModels.lite=hy4flash-free(:1321) 与 `models.json` 的 8317 链接(:6)、已脱敏 key(:7) 仅记录不改动；15721 未出现无需处理；136 条 file-preset 白名单、enabledPlugins 均保持原样。
- 【覆盖性结论】mini-trellis refresh/platforms 不含 workbuddy（27号 :105/:175、26号 :174），批次 2.4 的 WorkBuddy 落位只能走用户手工/独立脚本写入，不走 mini-trellis 发放通道；openItem 9 的 workbuddy 分项由此探子报告补齐，agy/Gemini 两 harness 仍需另行逐项补测（不在本探子任务范围）。
- 【与 blocked-on-master 关系】persona 真源路径属主人裁定项，故批次 2.4 在主人定真源前维持 blocked-on-master，不可判 ready。

**evidence（证据）**

- 命令 `ls -la C:/Users/caocaobi/.workbuddy/` → 命中 SOUL.md(1792B)/IDENTITY.md(582B)/USER.md(561B)/BOOTSTRAP.md(1892B)/settings.json(38181B)/models.json(573B)/skills/ 等，EXIT=0。
- 命令 `wc -l C:/Users/caocaobi/.workbuddy/SOUL.md IDENTITY.md USER.md BOOTSTRAP.md` → 输出 43/26/23/58（末行无换行符，Read 工具显示 44/27/24/59 行）。
- Read `C:/Users/caocaobi/.workbuddy/SOUL.md`:1-44 → :2 `title="SOUL.md Template"`、:4-6 read_when、:10/:14/:16/:18/:20/:22 通用英文信条、:24-43 Boundaries/Vibe/Continuity；无猫猫人格/中文/喵口癖。
- Read `C:/Users/caocaobi/.workbuddy/IDENTITY.md`:1-27 → :11-18 四个空身份字段；Read USER.md:1-24 → :11-15/:19 空字段；Read BOOTSTRAP.md:1-59 → :5/:44-45/:58 引导与删文件机制。
- Read `D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`:296-335 → :302 §4.3 标题、:309 WorkBuddy 派生方向、:310 agy 落位 `AppData/Roaming/Antigravity/User/rules`、:311 Gemini CLI=`~/.gemini/GEMINI.md` 托管块。
- Read `28-dryrun-sample-final.md`:1-8 → 报告性质/日期 2026-11-22/硬约束遵守（全程只读、瞬时命令、未写文件）；:51 openItem 9 blocked-on-master 未闭环。
- Read `C:/Users/caocaobi/.workbuddy/settings.json`:1-30 → sandbox(:2)、presetVersion:5(:21)、file-preset-1(:25) read/write=ask(:29-30)；:1263-1283 enabledPlugins；:1320-1322 variantModels.lite=hy4flash-free。
- Read `C:/Users/caocaobi/.workbuddy/models.json`:1-24 → :3-4 deepseek-v4.1-flash、:6 url http://[IP]:8317/v1、:7 key=`[SECRET]`（系统脱敏）。
- 命令 `grep -n 15721 .../settings.json .../models.json` → 无输出（未命中）；`grep -n 8317 ...` → 仅 models.json:6 命中。
- 命令 `grep -n 'agents/skills|preset-66|preset-55' settings.json` → :511 file-preset-55、:610 file-preset-66、:612 path=~/.agents/skills/。
- Read `v2/05-workbuddy-full.md`:139 → orderedRules.file 136 条 file-preset-1~136（:19-1249, presetVersion:5, customized:false）；:42 四件套 read_when: Bootstrapping a workspace manually（SOUL.md:4-6/IDENTITY.md:3-5/USER.md:3-5）、BOOTSTRAP.md 无 frontmatter；:27-30 四件套行数 44/27/24/59。
- 命令 `grep -n -iE 'workbuddy|refresh.*不含|dsh|平台' 27-batch2-pretest-final.md` → :105 refresh 六开关 --claude/--codex/--opencode/--pi/--dsh/--cursor + :175 refresh --help 六开关，均无 workbuddy；:82 openItem 9 本轮两仓未覆盖。
- 命令 `grep -n 'openItem 9|WorkBuddy/agy/Gemini|174' 26-redteam-fix-round2-final.md` → :174 原文"9. WorkBuddy/agy/Gemini 原生加载落位细节：23 号报告 :235 仅判定 mini-trellis refresh 不覆盖这些 harness、未展开其原生加载实现，须逐仓/逐 harness 补测"。
- 命令 `grep -rn '人格真源' D:/Repo/Harness-repo` → 仅 `absolute-general-rules.md`:309 一处；`find Harness-repo -iname '*soul*' -o -iname '*persona*' -o -iname '*identity*'` → 见「六、订正记录」（重跑命中 9 项均 tmp 误匹配）；`ls C:/Users/caocaobi/SOUL.md 项目 SOUL.md/IDENTITY.md` → No such file or directory。
- 命令 `grep -n -iE '人格|猫猫|自称|真源' C:/Users/caocaobi/.zcode/AGENTS.md` → :9 §0 标题、:11-14 自称猫猫/称呼主人/喵口癖、:21-22 主代理/子代理、:24 全程出声；:201 规则三层同步。确认猫猫人格当前唯一落点。

**gaps（缺口）**

- 【缺口1·人格真源未定义路径（决定性）】真源 §4.3:309 只写"从人格真源派生"，全 Harness-repo 无该"人格真源"的路径定义或独立 persona 文件，`C:/Users/caocaobi` 与项目根均无 SOUL.md/IDENTITY.md。归属主人裁定项：必须先定"人格真源=哪个文件"（候选 `C:/Users/caocaobi/.zcode/AGENTS.md` §0:9-24），否则批次 2.4 无从派生，维持 blocked-on-master。
- 【缺口2·四件套未落位】SOUL.md 仍是原厂英文模板、IDENTITY.md/USER.md 身份字段全空，猫猫人格/称呼主人/喵口癖/全中文铁律尚未写进 WorkBuddy；需在缺口1裁定后派生 SOUL/IDENTITY。
- 【缺口3·探查范围边界】本探子仅覆盖 WorkBuddy；同 openItem 9 的 agy（`AppData/Roaming/Antigravity/User/rules`）与 Gemini CLI（`~/.gemini/GEMINI.md`）两 harness 原生加载落位未探查，需另行补测。
- 【缺口4·未重跑项】本会话未重跑 mini-trellis refresh/platforms/doctor 本体（硬约束禁止）、未端到端验证任何写入，覆盖性结论与行数依据来自 26/27/v2-05 报告的实测记载 + 本次对配置文件与四件套的直接 Read/grep，未冒充实测真发放本体。
- 【行数口径提示】四件套 wc -l 为 43/26/23/58（末行无换行符），Read 工具与 v2/05 报告记为 44/27/24/59；差异仅因末行换行统计口径，不影响内容判定。

### 探子 B · agy（Antigravity 经典版，用户 caocaobi，Windows）—— 批次 2.5「agy rules 派生」落位现状与实施点

关联 openItem 9（26 号报告:174）与 openItem 6（26 号报告:171，`distribute-agy-config.ps1` 重分发待请批）。

**current（现状）**

- 【Antigravity User 无 rules 目录】命令 `ls -la "C:/Users/caocaobi/AppData/Roaming/Antigravity/User/"` 实测输出仅含 History/、agent-sessions.code-workspace、chatLanguageModels.json、globalStorage/、keybindings.json、mcp/、mcp.json、profiles/、settings.json、settings.json.bak-*、snippets/、workspaceStorage/，无 rules/ 目录；命令 `find "C:/Users/caocaobi/AppData/Roaming/Antigravity/User/" -maxdepth 3 -iname "*rule*"` 无任何输出（EXIT=0）——即真源 §4.3 指定的 rules 落位目录在本机不存在、内容为空。
- 【settings.json 无 rule 键，实际指令位置键为 .github/instructions】命令 `grep -n -i "rule" .../settings.json` 无输出；`grep -n '^\s*"\|rules' .../settings.json` 命中关键项 `33: "chat.instructionsFilesLocations": {` / `34: ".github/instructions": true` / `35: },`——本机 agy 的指令/规则文件实际从 `.github/instructions` 读取。05 号报告:47 独立佐证。
- 【profiles 子配置同样配置】命令 `grep -rn -i "instructionsFilesLocations" .../profiles/-4cdcc552/settings.json .../profiles/-66f55c6/settings.json` 命中 `profiles/-4cdcc552/settings.json:43-44`，（-66f55c6 无此键）。
- 【真源 §4.3 的规定】`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`:302-311 表，agy 行=`| agy | AppData/Roaming/Antigravity/User/rules | 原生加载 |`（:310），机制=原生加载；与本机实测（无 rules 目录、实际键=.github/instructions）不一致——这是 openItem 9 未闭环的实质。
- 【分发源完整清单】命令 `find "D:/Repo/Harness-repo/antigrivity/" -maxdepth 3 -type f` 实列 **32** 文件（原文写 30，已订正——见「六、订正记录」）；关键：AGENTS.md、`.agent/workflows/remember-session.md`、`.agents/mcp_config.json`、`.agents/skills/agy-context-config/SKILL.md`、`.claude/.codex/.cursor/.opencode/.pi` 各平台配置、`.trellis/{config.yaml,scripts,research,workspace}`、`.trellis/.mini-trellis-manifest.json`；无 `.github/instructions` 目录（`find ... -iname instructions` 无命中）——分发源本身不含 agy rules 落位内容。
- 【分发脚本全读·分发面】`D:/Repo/Harness-repo/scripts/distribute-agy-config.ps1`（144 行）全读：`:40 $SourceRepo = Join-Path $HarnessRoot 'antigrivity'`；分发到 `-TargetRepo` 参数指定的目标仓库（非 Antigravity User 目录）——①`.agents/skills/`（:74-84，已存在则逐目录合并）；②`.agent/workflows/`（:86-90）；③`.agents/mcp_config.json`（:92-100，目标已有则保留不覆盖）；④AGENTS.md（:102-126，缺失则新建、存在则仅无标记时追加 'Antigravity 工作区配置' 段）；⑤`.trellis/research/20261114-antigravity-filebased-config.md`（:128-138，已存在则保留）。有 -DryRun（:22-23, :141 只模拟不写）。结论：脚本完全不写 `Antigravity/User/rules`，也不写 `.github/instructions`，与 agy rules 派生无交集。
- 【512K 陈述已修正落地】design.md:82 记「分发副本已修正（`antigrivity/AGENTS.md`:34 + antigrity SKILL.md:41,43 + 组B三份 SKILL.md:43 目标二进制与 needsRestart 补记，7 处读回校验）」；实测 `antigrivity/AGENTS.md`:34「本机引擎钳制已改 512K…language_server.agb-patched.exe…manifest patchedAt=2026-11-21」、`antigrivity/.agents/skills/agy-context-config/SKILL.md`:41「已应用（2026-11-21 重打）」/:43「补丁已应用…patchedAt=2026-11-21T09:04:38Z…variant=512K clamp」——「已修正过 512K 陈述」属实。
- 【重分发仍待裁定】design.md:82 结尾「`distribute-agy-config.ps1` 重新分发待请批」；26 号报告:171 openItem 6「`distribute-agy-config.ps1` 重新分发…design.md:82 裁决 4 记『分发副本已修正、重新分发待请批』，待主人批准（责任人：主人裁定）」；27 号报告:86 将 openItem 6 列为未裁定主人裁定项。
- 【gemini 落点旁证】命令 `ls -la "C:/Users/caocaobi/.gemini/config/AGENTS.md" "C:/Users/caocaobi/.gemini/GEMINI.md"` 实测两文件均存在（AGENTS.md 2698 字节 Nov 20、GEMINI.md 3927 字节 Nov 11）——供批次 2.6 gemini CLI 落位参照（本次未主探）；agy skill 自述全局规则落点为 `~/.gemini/config/AGENTS.md`（SKILL.md:34 Global Rules）。

**actionPoints（实施点）**

- 【2.5 实施点 A·路径裁定先行（硬前置）】批次 2.5 落位前必须由主人裁定以哪个为准：真源 §4.3（`absolute-general-rules.md`:310）规定 `AppData/Roaming/Antigravity/User/rules`，但本机实测该目录不存在（ls/find 实证）、实际规则读取键为 `settings.json`:33-35 `chat.instructionsFilesLocations=.github/instructions`（05 号报告:47 佐证）。两者不一致，不可单方面选一个落地——这是 openItem 9 的核心闭环点。
- 【2.5 实施点 B·若按真源 User/rules 落位】需在 `C:/Users/caocaobi/AppData/Roaming/Antigravity/User/rules/` 新建目录（当前不存在），再从 L0 真源（`docs/harness/absolute-general-rules.md`）派生规则文件写入；落位文件格式本机无先例可依（目录空/不存在），文件名与分节方式须随裁定一并确定。
- 【2.5 实施点 C·若按本机实测机制落位】内容应派生到各仓 `.github/instructions/*.instructions.md`（Harness-repo 已有 4 份该格式文件，18 号报告:146/:164/:166 实证），并保持 `settings.json`:33-35 / `profiles/-4cdcc552/settings.json`:43-44 的 `chat.instructionsFilesLocations` 键启用；此路径无需新建 User/rules 目录。
- 【2.5 实施点 D·分发脚本不覆盖 rules，需独立机制】`distribute-agy-config.ps1` 仅写目标仓库的 `.agents/skills`、`.agent/workflows`、`mcp_config.json`、AGENTS.md 段、research 文档（脚本:74-138），不写 agy rules 也不写 `.github/instructions`；故 agy rules 派生不能靠重跑该脚本完成，须另设落位步骤（蜂群逐仓 Edit 或独立写入路径，受 M-02 发放方式裁定约束）。
- 【2.5/裁定 6·distribute-agy-config.ps1 重跑前置】重跑前需：①主人批准（design.md:82、26 号:171 明确『重新分发待请批』，属主人裁定项）；②确认 512K 修正版已落地（已核实 `antigrivity/AGENTS.md`:34、SKILL.md:41,43 三处为修正后口径，7 处读回校验完成）；③先用 `-DryRun` 验证影响面（脚本:22-23/:141），再定 TargetRepo 清单；④注意脚本对 `.agents/mcp_config.json` 与 research 文档『存在则保留』（:93-100/:136-138）、对 AGENTS.md『存在则仅追加段』（:118-126），重跑不会覆盖目标自有内容——这是 openItem 6 判定『重跑安全性』的裁定依据。

**evidence（证据）**

- 命令 `ls -la "D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/"`：确认 26/27/28 号报告存在（26=30540B、27=32046B、28=49413B），可精读。
- 命令 `grep -n "4\.3\|§4.3" "D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md"`：命中 :302『## 4.3 各 harness 必读落位』；Read :295-337 全文确认 :310 agy 行与 :332 API 脱敏口径。
- 命令 `ls -la "C:/Users/caocaobi/AppData/Roaming/Antigravity/User/"`：无 rules/ 目录；`find ".../User/" -maxdepth 3 -iname "*rule*"` 无输出（EXIT=0）。
- 命令 `grep -n -i "rule" "C:/Users/caocaobi/AppData/Roaming/Antigravity/User/settings.json"`：无输出；Read :28-39 得 :33-35 `chat.instructionsFilesLocations=.github/instructions`。
- 命令 `grep -rn -i "instructionsFilesLocations" .../profiles/-4cdcc552/settings.json .../profiles/-66f55c6/settings.json`：命中 :43-44（-4cdcc552）。
- 命令 `find "D:/Repo/Harness-repo/antigrivity/" -maxdepth 3 -type f`：32 文件完整清单（原文写 30，已订正）；`find ... -iname instructions` 无命中（无 `.github/instructions`）。
- Read `D:/Repo/Harness-repo/scripts/distribute-agy-config.ps1` 全文（1-144 行）：确认 SourceRepo=antigrivity(:40)、5 类分发目标(:74-138)、DryRun(:141)、AGENTS.md 追加逻辑(:118-126)。
- Read `26-redteam-fix-round2-final.md` :160-199：openItem 6(:171)、openItem 9(:174) 原文与责任人均『主人裁定/后续蜂群补测』；Read `28-dryrun-sample-final.md` :1-8 头部：blocked-on-master、未重跑本体、只读声明。
- Read design.md :74-93：裁决4(:82) 512K 修正落地 + 重分发待请批；Read `antigrivity/AGENTS.md` 全文：:34 512K 已改口径、:35 脚本用法、:25-33 工作区配置段。
- Read `antigrivity/.agents/skills/agy-context-config/SKILL.md` 全文（75 行）：:28-39 配置面地图（Workspace Rules=<repo>/AGENTS.md，Global Rules=~/.gemini/config/AGENTS.md）、:41/:43 512K 已应用、:70-74 分发方法。
- 命令 `grep -rn "openItem 6\|512K" <任务目录> <antigrivity> <scripts>`：定位 design.md:82、27号:86、22号多处、`antigrivity/AGENTS.md`:34、SKILL.md:41,43；`grep -rn "chat.instructionsFilesLocations\|User/rules" research/`：命中 05号:47、18号、19号:367。
- 命令 `grep -n "8317\|15721" absolute-general-rules.md`：命中 :10/:202/:332，仅记录不动，未修改任何 API 链接设置（遵守硬约束⑥）。
- 命令 `ls -la "C:/Users/caocaobi/.gemini/config/AGENTS.md" "C:/Users/caocaobi/.gemini/GEMINI.md"`：两文件均存在（gemini 落位旁证）。

**gaps（缺口）**

- 【真源与本机实测冲突未裁定】真源 §4.3（`absolute-general-rules.md`:310）写 agy rules 落位=User/rules，本机实测该目录不存在、实际键=.github/instructions（`settings.json`:33-35）。哪个为批次 2.5 的权威落位须主人裁定，本次探查不能单方面闭环——这是 openItem 9 的关键缺口。
- 【2.4 WorkBuddy / 2.6 Gemini CLI 本次未主探】任务书授权范围仅 agy；WorkBuddy SOUL.md/IDENTITY.md 派生现状、Gemini CLI `~/.gemini/GEMINI.md` 托管块细节未逐一实测，仅得旁证（`.gemini/GEMINI.md` 与 `.gemini/config/AGENTS.md` 存在、SKILL.md:34 Global Rules 落点）。需另派对应探子补足。
- 【rules 落位文件格式/分节方式无本机先例】User/rules 目录不存在、无既有规则文件可参照，若裁定走该路径，文件名、扩展名、内容分节须另行确定；本次无法给出已被实测验证的格式样例。
- 【分发脚本影响面仅静态分析，未实跑】受只读约束未运行 `distribute-agy-config.ps1`（含 -DryRun），TargetRepo 实际清单、合并/追加后的逐文件结果未实测；影响面结论全部来自脚本源码:38-143 的静态控制流。
- 【运行时加载未验证】未启动任何 GUI/harness 本体，`settings.json` 的 `instructionsFilesLocations` 是否在实际会话中加载 `.github/instructions`、User/rules 是否被原生扫描，均属文档/配置层确证，非运行时确证。
- 【API 凭据未引入明文】05 号报告:50-61 的 apiKey 原已脱敏为 `$UCPSECRET:[SECRET]` 占位，本结果不引用任何明文密钥；8317/15721 链接仅记录位置（真源:10/:202/:332），未改动。

### 探子 C · Gemini CLI（`~/.gemini/GEMINI.md` 原生加载落位）

探查对象为本机 `C:/Users/caocaobi` 用户态 + mini-trellis 全局包 `C:/nvm4w/nodejs/node_modules/mini-trellis`；关联任务 `.trellis/tasks/11-21-unified-agent-workflow` 的 openItem 9（批次 2.6 派生落位）。

**current（现状）**

- 【① GEMINI.md 现状】`C:/Users/caocaobi/.gemini/GEMINI.md`，实测 wc -l = 40 行（命令 `wc -l "C:/Users/caocaobi/.gemini/GEMINI.md"` 输出 `40 C:/Users/caocaobi/.gemini/GEMINI.md`），与任务书/v2·04 号报告 :57/:59 所记『40 行』完全一致，现状未变；全文已 Read 至第 40 行，含两个原生规则块：`<!-- IRON-RULE:REPORT-ALL-WRITES v1 -->`（:1-10，铁律 0 全程出声）、`<!-- NONBLOCK-EXEC-RULES v1 -->`（:23-39，非阻塞/全并行/10 秒上限），中间为 Global Agent Guidelines（:12-21，ask_question 聚合提问 + replace_file_content 强制 diff）；`grep -n -i 'trellis\|managed\|TRELLIS:START\|TRELLIS:END'` 该文件**零命中、EXIT=1**（原文「仅命中 4 行 :1/:10/:23/:39」已订正——那些行实为上述两个块的 HTML 注释，不含任何 trellis 关键词；见「六、订正记录」），**无任何 TRELLIS/managed by trellis 托管块标记**。
- 【② settings.json 现状】`C:/Users/caocaobi/.gemini/settings.json`，Read 全文 63 行：`[SECRET]`（:2-6）；3 个 MCP（:7-35）：tavern-surfaces（command 走 `.mcpcell/bin/mcpcell-run.exe`，脚本 `D:/Repo/Tavern-repo/tavern-harness/mcp/tavern-surfaces.py`）、figma（mcpcell + figma-shim.mjs）、tinyfish（httpUrl=https://agent.tinyfish.ai/mcp?source=tinyfish_cli&client=gemini-cli，X-API-Key 取环境变量 `${TINYFISH_API_KEY}`，非明文 key）；2 个 impeccable hook（:36-62）：BeforeTool/run_shell_command 与 AfterAgent，均指向 `C:/Users/caocaobi/.gemini/skills/impeccable/scripts/impeccable.cmd`。API key 认证方式已记录，无任何明文 token 需脱敏（settings.json 未见明文 key；.env 值未读取，遵守脱敏要求）。
- 【② .gemini/ 其它配置与已装扩展】`ls -la C:/Users/caocaobi/.gemini/` 实测顶层文件：.env(152B)、GEMINI.md(3927B)、google_accounts.json(51B)、oauth_creds.json(1568B)、settings.json(1789B)、settings.json.bak-20261114-223207-figmafix、settings.json.bak-tinyfish-20261022-181150；子目录：antigravity/、antigravity-acp/、antigravity-backup/、antigravity-cli/、antigravity-ide/、autoagy/、bin/、config/、logs/、sandbox/、skills/。**无 extensions/ 目录**（`ls .../extensions` 输出 `No such file or directory`）。已装扩展落在 config/plugins/（**20 个**，原文写 19，已订正——见「六、订正记录」）：android-cli-plugin、canva、chemistry、chrome-devtools-plugin、cloudflare、context7、figma、firebase、flutter、gemini-api、genomics、google-antigravity-sdk、modern-web-guidance-plugin、notion、parallel、science-overview、scientific-literature、structural-biology、superpowers、tavily。config/skills/（30 个符号链接）与 skills/（21 个符号链接）多指向 `.cc-switch/skills` 与 `.agents/skills`（如 design->.agents/skills/design、impeccable->.cc-switch/skills/impeccable）；bin/ 含 agy.exe(231726744B) 与 agy.exe.1789205855118770300.old。
- 【③ mini-trellis 对 gemini CLI 支持面——确认无 gemini】全局包 `C:/nvm4w/nodejs/node_modules/mini-trellis/`（ls -ld 存在）；关键源码 `dist/configurators/index.js` 与 `dist/types/ai-tools.js` 均已 Read 全文：`ai-tools.js` 的 `export const AI_TOOLS`（:4-112）仅 6 键 = claude-code/opencode/codex/pi/dsh/cursor，无 gemini；`configurators/index.js` 的 `PLATFORM_FUNCTIONS`（:20-30）与 `DETECT_FILES`（:35-45）同为这 6 个，文件头注释 :2 明言『Platform Registry — mini-trellis v1: claude, codex, opencode, pi』。27 号报告 :105/:175 记六开关 `--claude/--codex/--opencode/--pi/--dsh/--cursor`，与源码闭合。全 dist `grep -rni gemini` 于 configurators/ 与 types/ 仅命中注释（shared.d.ts:42/51/106、shared.js:125/134/224/282，内容为 `.agents/skills` 别名与 hasHooks 平台列举提及 Gemini），**非平台注册**；`find dist -iname '*gemini*'` 零命中→**无 GEMINI.md 模板**。结论：坐实 27 号『六平台无 gemini』，mini-trellis 无路径刷新/注入 GEMINI.md。
- 【④ 批次 2.6 决定性依据】`D:/Repo/Harness-repo/docs/harness/absolute-general-rules.md`：§4.3 表 :311 定 Gemini CLI 落位 = `~/.gemini/GEMINI.md`（托管块）原生加载；但 §4.2 :299/:300 明示『mini-trellis 托管块内容为固定模板不可定制，无法承载 iron-rules 发放；L0 摘要与真源入口走 spec + mem recall 路径写入各仓 `.trellis/spec/` 并更新 `index.md`；批量发放方式受 M-02 约束、冲突不得单方面闭环』。模板佐证：`dist/templates/markdown/agents.md`（Read 全文 24 行）为固定英文模板，标记 `<!-- TRELLIS:START -->`/`<!-- TRELLIS:END -->`（:1/:23），`refresh.js`:113/:135 用 `mergeManagedBlock` 以固定 `agentsMdContent` 覆盖该块——即托管块内容不可定制。故 GEMINI.md 若仿制 TRELLIS 托管块，mini-trellis 既无 gemini 平台也无自定义内容通道去维护它，会成无维护僵化块。
- 【openItem 9 定位】`26-redteam-fix-round2-final.md`:174 第 9 条原文：『WorkBuddy/agy/Gemini 原生加载落位细节：23 号报告 :235 仅判定 mini-trellis refresh 不覆盖这些 harness、未展开其原生加载实现，须逐仓/逐 harness 补测。责任人：后续蜂群补测』——本次探子任务即对该条中 Gemini CLI 分支的闭环。

**actionPoints（实施点）**

- 批次 2.6（Gemini CLI）确切实施点：不要在 GEMINI.md 仿造 TRELLIS 托管块（mini-trellis 无 gemini 平台、无自定义内容注入与 refresh 维护通道，仿制必僵化），L0 摘要按真源 §4.2 :299 与其它 harness 一致写入目标仓 `.trellis/spec/` 并更新 `index.md`，由 Gemini CLI 经 mem recall 或原生加载读取。
- 若主人裁定 M-02 要求在 GEMINI.md 原生文件里显式体现 L0 入口，唯一可行形态是手工 Edit 在现有两个原生块之外追加一段「L0 真源指针」文本（指向 `absolute-general-rules.md` 与本地 `.trellis/spec/index.md`），且须受 M-02 批量发放方式裁定约束、不得单方面闭环；此点须先请主人裁定后再动。
- GEMINI.md 现有 IRON-RULE(:1-10) 与 NONBLOCK(:23-39) 两块是「原生规则块先例」，证明 Gemini CLI 原生加载 GEMINI.md 的路径有效，可作为 L0 指针落位的载体参考，但不应被误当 mini-trellis 托管块。
- 批次 2.4/2.5 派生落位关联点：真源 §4.3 :309/:310 已定 WorkBuddy=SOUL/IDENTITY 从人格真源派生、agy=`AppData/Roaming/Antigravity/User/rules`，二者同属 openItem 9、同样不受 mini-trellis refresh 覆盖，须另派探子闭环；本次仅覆盖 Gemini CLI 分支。
- 给主代理的收尾建议：把「GEMINI.md 无 TRELLIS 标记 + mini-trellis 六平台无 gemini + L0 走 spec+mem recall 而非托管块仿制」三点作为 openItem 9 的 Gemini 分支结论回填，并明确仍待主人裁定 M-02 才能最终闭环。

**evidence（证据）**

- `ls -la "C:/Users/caocaobi/.gemini/"`（EXIT=0）→ GEMINI.md 存在(3927B, Nov 11 20:00)，settings.json、.env、antigravity* 等如 current②所列。
- `wc -l "C:/Users/caocaobi/.gemini/GEMINI.md"` → `40 C:/Users/caocaobi/.gemini/GEMINI.md`；Read 全文 :1-40 与 v2/04 号报告 :57/:59 的 40 行一致。
- `grep -n -i "trellis\|managed\|TRELLIS:START\|TRELLIS:END" "C:/Users/caocaobi/.gemini/GEMINI.md"` → 零输出 EXIT=1（原文「命中4行」已订正）。
- Read `C:/Users/caocaobi/.gemini/settings.json` :1-63（gemini-api-key 认证 / 3 MCP / 2 hook / tinyfish key 用 `${TINYFISH_API_KEY}` 变量引用）。
- `ls -la "C:/Users/caocaobi/.gemini/config/plugins"` → 20 个扩展（原文写 19，已订正）；`ls .../extensions` → `No such file or directory`；`ls .../config/skills` 与 `ls .../skills` → 符号链接清单如 current②。
- Read `C:/nvm4w/nodejs/node_modules/mini-trellis/dist/types/ai-tools.js` :4-112（AI_TOOLS 六键无 gemini）与 `.../dist/configurators/index.js` :2/:20-30/:35-45（PLATFORM_FUNCTIONS/DETECT_FILES 六项无 gemini）。
- `grep -rniE "gemini" .../dist/configurators .../dist/types` → 仅 shared.js/d.ts 注释行(:42/:51/:106/:125/:134/:224/:282)，非平台注册；`find .../dist -iname '*gemini*'` → 零命中（无 GEMINI.md 模板）。
- `27-batch2-pretest-final.md`:105/:175（六开关 --claude/--codex/--opencode/--pi/--dsh/--cursor）；真源 `absolute-general-rules.md`:299/:300（spec+mem recall 路径、托管块不可定制）与 :311（Gemini CLI=`~/.gemini/GEMINI.md` 托管块）。
- Read `C:/nvm4w/nodejs/node_modules/mini-trellis/dist/templates/markdown/agents.md` :1/:23（TRELLIS:START/END 固定模板）；grep refresh.js（`C:/nvm4w/nodejs/node_modules/mini-trellis/dist/commands/refresh.js`）:113/:135 mergeManagedBlock 用固定 agentsMdContent 覆盖块。
- `26-redteam-fix-round2-final.md`:174（openItem 9 原文，sed -n '166,188p' 实读）。

**gaps（缺口）**

- 本探子按硬约束仅做只读探查：未运行 mini-trellis platforms/doctor/refresh/uninstall 等任何本体命令，未启动任何 GUI/harness 本体，未做 git 操作，未改 API 链接设置——上述命令结果均为源码/报告/文件系统实测，非运行时实测。
- 本次仅闭环 openItem 9 的 Gemini CLI 分支；WorkBuddy（SOUL/IDENTITY 人格真源派生）与 agy（`AppData/Roaming/Antigravity/User/rules`）两分支未探查，需另派探子。
- `settings.json` 的 MCP/hook 只记录配置结构，未验证其运行时是否可用（tinyfish 依赖外部环境变量 `TINYFISH_API_KEY`，本次未读取值、未验证连通性）。
- `.gemini/.env` 仅按 04 号报告 :105-108 记变量名（GEMINI_API_KEY/GEMINI_MODEL/GOOGLE_GEMINI_BASE_URL），本次未读取任何值（脱敏要求），无法核实是否配置有效 key。
- 批次 2.6 的 L0 摘要具体文本与落位方式受主人裁定项 M-02（发放方式）与 1.3 路线约束，本探子只给建议与依据，未生成/写入任何 L0 内容，闭环须待主人裁定。

---

## 六、订正记录（落盘前以同命令独立重跑复核）

> 三份复核意见指出的一处/两处证据陈述层瑕疵，猫猫在落盘本报告前以**完全相同的命令**独立重跑复核，四组结果全部复现，并按订正后口径书写。全部为计数/措辞层，三探子核心结论不变。

| # | 原瑕疵措辞 | 猫猫重跑命令 | 重跑实测输出 | 订正后口径 | 影响 |
|---|---|---|---|---|---|
| 1 | 探子1：`find Harness-repo -iname '*soul*' -o -iname '*persona*' -o -iname '*identity*'` →「无输出」 | `cd D:/Repo/Harness-repo && find . -iname '*soul*' -o -iname '*persona*' -o -iname '*identity*' 2>/dev/null` | 命中 9 项，全部在 tmp/：`azure-identity-{dotnet,java,py,rust,ts}`、`personal-tool-builder`、`personal.svg`、`usePersonalViewPermissions.ts`、`nc_067_personal_view.ts` | 「命中均为 tmp 第三方源码子串误匹配、无人格真源文件」 | 轻微；「无 soul/persona/identity 命名真源文件」实质成立，不改结论 |
| 2 | 探子2：分发源 `find antigrivity/ -maxdepth 3 -type f`「实列 30 文件」 | `cd D:/Repo/Harness-repo && find antigrivity/ -maxdepth 3 -type f \| wc -l` | `32`；`find antigrivity/ -iname instructions \| wc -l` → `0` | 「分发源实列 32 文件、无 .github/instructions」 | 低；核心论点「分发源不含 .github/instructions」由 0 命中独立坐实，不改结论 |
| 3 | 探子3：`grep -n -i 'trellis\|managed\|TRELLIS:START\|TRELLIS:END' GEMINI.md`「命中4行 :1/:10/:23/:39」 | `grep -n -i 'trellis\|managed\|TRELLIS:START\|TRELLIS:END' "C:/Users/caocaobi/.gemini/GEMINI.md"` | 零输出、EXIT=1；`wc -l` → `40` | 「零命中 EXIT=1、40 行；:1/:10/:23/:39 实为 IRON-RULE/NONBLOCK 原生块注释，不含 trellis 关键词」 | 中·证据诚信；触碰硬约束④，且与探子自述「无 TRELLIS 托管块标记」自相矛盾，必须订正 |
| 4 | 探子3：config/plugins「19 个扩展，ls 实测」 | `ls -1 "C:/Users/caocaobi/.gemini/config/plugins" \| wc -l` | `20` | 「config/plugins 实测 20 个扩展」 | 低；清单与探子自列一致，仅数字标签写错，不改结论 |

> 三份复核意见均判定 verdict=issues、分级恰当、可采信；探子3 的瑕疵一是三份材料中唯一触碰硬约束④「严禁推断冒充实测」的产物，为本报告最需订正项。本报告已全部按订正后口径书写，未照搬原瑕疵措辞。

---

## 七、收尾

- openItem 9 三分支本轮仅完成「落位现状摸底」，裁定与落地实施均待主人闭环 6 项硬裁定后推进；不得据本报告宣告 ready。
- 回填 28 号报告 / openItem 9 时须采用本报告订正后口径（32 文件、20 扩展、GEMINI.md 零命中 EXIT=1、find 命中均 tmp 误匹配），避免污染材料可信度。
- 全部新增裁定项与风险已并入「二、实施计划」与「四、关键风险」，供主代理统一口径派发收尾（openItem 10）使用。

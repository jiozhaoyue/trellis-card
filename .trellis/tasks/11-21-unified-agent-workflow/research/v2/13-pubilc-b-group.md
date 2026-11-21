# Pubilc B 组全量注入仓规则文件全读报告（v2）

> 探查时间：2026-11-21　探查范围：`D:/Repo/Github-repo/Pubilc/` 下 8 仓（Dark-viewer、Display-preset、EAappEmulater、Hanime1-improve、Linuxdo-fav、southplus-script、bar-qd、ALL-SUB-HUB）。
> 方法：所有 `AGENTS.md` / `CLAUDE.md` / `SKILL.md` / `.trellis/spec/**/*.md` / 说明类规则文件均以 Read 工具读全文（长文件分段读完，如 `Dark-viewer/.trellis/spec/frontend/quality-guidelines.md` 1086 行分 3 段 1–380 / 380–760 / 760–1086 读完）；跨仓重复内容以 SHA-256 分组后对**每个唯一内容**全文精读（159 份 spec → 86 个唯一内容），空壳模板亦逐一读全文确认。
> 硬约束遵循：只读探查，未修改/删除任何被盘点文件；唯一写入为本报告文件；单条前台命令均 <10 秒（超长统计用 `python -c` 一次性内存处理，SKILL/Spec 哈希统计用 `timeout` 参数上限 15–30 秒后台等价的快速内存操作，未使用前台死等）；路径全部实测；未发现明文 API key/token（见第六节脱敏声明）。
> 探查性质：**只读全读**。本报告每条规则均给出实文出处（绝对路径 + 行号）。

---

## 一、盘点范围与总体结论

8 个目标仓全部实测存在（`ls -la D:/Repo/Github-repo/Pubilc/` 实测）。核心规则文件规模（命令 `wc -l` 逐仓实测，spec 文件数用 `find ... -name "*.md" | wc -l` 实测）：

| 仓库 | AGENTS.md 行数 | 顶层 CLAUDE.md | .trellis/spec 文件数 / 总行数 | SKILL.md 数（排除 node_modules/.history/.archive） |
|---|---|---|---|---|
| Dark-viewer | 259 | 无 | 22 / 3125 | 162 |
| Display-preset | 61 | 无 | 21 / 1315 | 162 |
| EAappEmulater | 23 | 无 | 17 / 1344 | 162 |
| Hanime1-improve | 23 | 无（node_modules/nodemailer 内有 1 份第三方） | 30 / 2612 | 162 |
| Linuxdo-fav | 23 | 无 | 18 / 1401 | 162 |
| southplus-script | 23 | 无 | 17 / 1331 | 162 |
| bar-qd | 23 | 无 | 18 / 1368 | 62 |
| ALL-SUB-HUB | 96 | 有（1 行 `@AGENTS.md`） | 17 / 1489 | 3 |

**总体结论（出处见后文各节）**：

1. 8 仓均已从 Trellis 迁移为 **mini-trellis 记忆层**形态：`AGENTS.md` 开头统一为 `<!-- TRELLIS:START --> ... # mini-trellis ... <!-- TRELLIS:END -->` 托管块（23 行标准块，出处如 `D:/Repo/Github-repo/Pubilc/EAappEmulater/AGENTS.md:1-23`）。这是全量迁移的结果，真源在 `D:/Repo/Github-repo/Pubilc/trellis-card/trellis-card-flutter/HANDOFF.md:11`（"41 个非镜像 Trellis 项目全部迁移并 verify 通过"）、`:124`（"trellis-card 本仓未迁移，保留 Trellis 作为测试样本"）。
2. **5 仓 AGENTS.md 仅 23 行纯托管块、无任何项目自有规则**：EAappEmulater、Hanime1-improve、Linuxdo-fav、southplus-script、bar-qd（出处分别为各自 `AGENTS.md:1-23`，全文即托管块，第 24 行起为空/文件结束）。这 5 仓的工程规则主要沉淀在 `.trellis/spec/` 里。
3. **3 仓有厚重项目自有规则**（写在托管块之外，不会被 mini-trellis refresh 覆盖）：Dark-viewer（259 行，自有部分 `:25-259`）、Display-preset（61 行，自有部分 `:25-62`）、ALL-SUB-HUB（96 行，自有部分 `:25-96`）。
4. **子代理模型存在三方冲突**（重大发现，详见第四节）：Dark-viewer 强制 `sonnet`、ALL-SUB-HUB 强制 `gemini-3-flash-preview`、当前 zcode 全局铁律强制 `new-provider/opencodego/hy4-flash-free`，三者互不兼容。
5. GEMINI.md **全局 0 个**：对 8 仓执行 `find ... -iname "GEMINI.md"` 无任何输出（已实测，见第五节 gaps）。
6. 规则文件内**未发现明文 API key/token**（见第六节）。

---

## 二、22 项 dot 配置清单核对

### 2.1 基准来源（实测 + 文档双证）

"22 项 dot 配置"基准来自本任务真源文档 `D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/06-git-repos.md:72`，该行以本仓 trellis-card 为全量样板列出记号：`全量套装（AG,CL,TR,ZC,.agents,CU,CX,CK,KI,GE,KR,KL,OP,.agent,.codebuddy,.devin,.factory,.grok,.omp,.pi,.qoder,.trae,GH）`；`:142` 记"22 项 dot 目录高度一致，疑似同一脚本批量注入"；`:156` 记"全量 22 项 dot 配置的仓库约 15+ 个"。注意：第 72 行文字称 22 项但实际列出 23 个缩写记号（含 GH），本报告的"22 项"沿用该文档说法并如实记录此数字差异。

本仓 trellis-card 顶层 dot 目录实测（`find . -maxdepth 1 -type d -name ".*"`）：`.agent .agents .claude .codebuddy .codex .cursor .devin .dsh .factory .gemini .git .github .grok .kilocode .kimi-code .kiro .omp .opencode .pi .qoder .reasonix .snow .trae .trellis .zcode`（25 个，含 .git/.github；顶层规则文件仅 `AGENTS.md`，无顶层 CLAUDE.md/GEMINI.md）。

### 2.2 8 仓 dot 目录实测对照

命令：`find <repo> -maxdepth 1 -type d -name ".*" -printf "%f\n" | sort`。

| 仓库 | 实测 dot 目录 | 注入档位判定 |
|---|---|---|
| Dark-viewer | `.agent .agents .claude .chrome-test-profile .claude .codebuddy .codex .cursor .devin .dsh .factory .gemini .git .github .grok .history .kilocode .kimi-code .kiro .omp .opencode .pi .qoder .reasonix .snow .trae .trellis .zcode`（另含 `.chrome-test-profile`/`.history` 运行产物） | 全量注入（22 项齐 + 运行产物） |
| Display-preset | `.agent .agents .claude .codebuddy .codex .cursor .devin .dsh .factory .gemini .git .github .grok .kilocode .kimi-code .kiro .omp .opencode .pi .qoder .reasonix .snow .trae .trellis .zcode` | 全量注入（22 项齐） |
| EAappEmulater | 同上 24 项（另含 `.editorconfig` 文件，非目录） | 全量注入 |
| Hanime1-improve | 同上 24 项（另含 `.editorconfig` 文件） | 全量注入 |
| Linuxdo-fav | 同上 24 项 + `.pytest_cache` | 全量注入（+测试缓存） |
| southplus-script | 同 Display-preset 的 24 项 | 全量注入 |
| bar-qd | `.agent .agents .claude .codex .cursor .dsh .gemini .git .github .grok .history .kimi-code .pi .trellis .zcode` | **部分注入（14 项）**，缺 codebuddy/codex 完整集、devin/factory/kilocode/kiro/omp/opencode/qoder/reasonix/snow/trae 等 |
| ALL-SUB-HUB | `.agents .archive .chrome-debug-profile .chrome-debug-profile-probe .claude .codex .git .github .husky .output .scratch .trellis .websites .wxt` | **原生仓（14 项）**，非 mini-trellis 全量套装同款；是订阅聚合插件自有工程结构（WXT/husky/websites 等，出处 `D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB/AGENTS.md:27`） |

**核对结论**：B 组 8 仓中 6 仓为完整 22 项全量注入（与 06 报告 `:76-85` 的表格一致），bar-qd 为部分注入，ALL-SUB-HUB 为原生仓未套用 22 项模板。06 报告 `:74` 记 bar-qd 为"全量套装（AG,TR,ZC,.agents,CU,CX,CK,KI,GE,.agent,.grok,.pi,GH）"，本次实测目录与该记法吻合（14 项）；但该报告 `:73` 对 ALL-SUB-HUB 记"AG,CL,TR,.agents,CX,CK,GH"，本次实测目录含 `.wxt/.husky/.websites/.archive` 等原生项，说明 06 报告是按 harness 相关项节选而非全目录。

---

## 三、逐仓全读提炼

### 3.1 Dark-viewer —— 规则最厚重的仓

**AGENTS.md（全文 259 行，出处 `D:/Repo/Github-repo/Pubilc/Dark-viewer/AGENTS.md`）**

- `:1-23` mini-trellis 托管块（标准 23 行）。
- `:25-51` 项目定位：单文件 Tampermonkey 用户脚本 `universal-smart-invert.user.js`（CANONICAL 源，约 8300 行，无构建步骤），`extension/` 为派生构建产物（**禁止手改**，每次 header 变更后 `node scripts/build-extension.js` 重建）；列出 test.js / test-browser.js / test-extension.js / test-firefox.js 四套门禁。
- `:53-63` 提交前必跑 7 条门禁命令（`node --check`、`node test.js`、`node test-browser.js`、`node test-extension.js`、`node test-firefox.js`、`npx web-ext lint` 须 0 errors、`build-extension.js && pack.js`）。
- `:65-112` 真实扩展形态的坑：Chrome/Edge 137+ 忽略 `--load-extension`，只能走 CDP `Extensions.loadUnpacked`；CRLF 行尾陷阱（blob 为 CRLF + `core.autocrlf=true`，git 动作后须归一 LF 再重建）；`test.js` 异步预算"绿必须是断言跑了，不是进程先退出"三道闸门；注入形态覆盖（场景 32/33）。
- `:135-213` Hard rules：`svi:*` 键之外运行时状态永不持久化；图片决策 decide-once；禁 `html`/`body` 全局滤镜；禁动态数据 `innerHTML`；扩展 ID 由公钥决定（ `:151-158`，当前 ID `laldjilafbegbdkjoaamjpcljjmanohe`，私钥 `crx-private-key.pem` 不入库）；Firefox 身份真源 `geckoId`（`:159-167`）；区域掩码唯一构造/校验入口（`:168-173`）；设计 token 单一真源（`:174-179`）；图标只用内联 SVG（`:180-188`）；样式唯一挂载点（`:189-199`）；**提交必须推送**（`:211-212`"Committing without pushing is incomplete 不得只提交"）。
- `:222-243` 子代理与派发（强制，用户 2026-09-28 明令重启）：派发前必须问用户用哪个模型；模型名一律视为近似名须到通道实际清单取精确串；**本仓已确认配置 = Claude 原生 Agent 工具 + `model: sonnet` + `run_in_background`**（`:229-230`）；已失效的 `GLM-5.3 Flash`、`.codex/agents/*.toml` 里写错的 `gpt-5.6-terra` 均为"近似名陷阱"实例（`:231-233`）；禁用 Kimi K3（`:234`）；派发 prompt 首行 `Active task: <task.py current 路径>`（`:237`）。该小节写在 TRELLIS 块外，不会被重新生成覆盖（`:243`）。
- `:245-259` 编排自主权（强制，用户 2026-09-24 明令）：收尾类/低风险/可逆动作自行执行不问；冲突/不可逆/环境变更/方向性取舍/需扩大改动面才问；不豁免全局 §6 PARDON 治理铁律（删文件/装包仍需显式确认）。

**CLAUDE.md**：无（find 实测）。**GEMINI.md**：无。

**特殊规则文件**：`D:/Repo/Github-repo/Pubilc/Dark-viewer/dev/tools/viewer-plugins/hoverzoom/AGENTS.md`（82 行，全文已读）：这是一个**独立的第三方子项目 Hover Zoom+ 的 living document**，要求每次会话把学到的 root-cause/坑回写（`:5-9`）；Chrome MV3 扩展、无构建步骤、无测试套件（`:13`）；核心架构为 `js/hoverzoom.js` 单闭包（`:28-73`）；DOM 探针调试法（`:75-82`）。

**.trellis/spec/（22 文件，3125 行，全部唯一内容全文已读）**——重点自有契约：
- `guides/subagent-model-policy.md`（125 行）：`:15-29` 唯一有效派发配置 = Claude 原生 Agent + `sonnet` + `run_in_background`；`:31-41` 仍有效铁律（禁 Kimi K3、`Active task:` 首行、只读研究子代理只写 research/）；`:43-54` 2026-09-28 实测代理端点 `GET http://127.0.0.1:15721/v1/models` 返回 7 个模型（含 `kimi-k3`、`gpt-5.6-sol` 等），旧 `glm-5.3-flash` 已失效、文档里的 `gpt-5.6-terra` 是错的；`:72-113` 编排自主权细则；`:117-125` 声明本文档是手写规则、不经 `trellis update` 覆盖，且全局规则三处已无子代理章节，本文档是本仓派发唯一权威。
- `guides/index.md`（132 行）：`:26` 把 subagent 策略列为三份指南之一；`:55-66` 子代理强制清单；`:68-77` 修改前是否该问用户的决策清单；`:89-101` AI 交叉评审四类误报（信任边界混淆、忽略设计注释、变量误读、重言式测试），`:101`"每条 CRITICAL/WARNING 必须对照真实代码核验，按 ~35% 误报率预算"。
- `frontend/quality-guidelines.md`（**1086 行**，全文已读，本仓最核心）：按版本沉淀 v3.0（GitHub Actions `if:` 不能用 secrets、异步存储生命周期、按 UTF-8 字节分片）、v3.1、v3.3、v4.0、v4.1、v4.2、v4.3、v4.6、v5.0（Action Registry 契约：决策优先级链"两段 + 中间缓存接缝"、`:455-463` SOURCES/resolveStage/arbitrate/actionEnabled 单一入口）、v5.2（撤销栈 = 反事实回退 + 持久化用户否决）、v5.3（数据闭环，规则合并取 max(hits) 累加会成权重放大器）、v5.4、v5.5、v5.6、v6.5（测试脚手架"绿不是通过是没跑"，三道假绿闸门）、0.6.6~0.6.8（工作区行尾、门禁三分口径、第三方固化产物 SHA-256 门禁、并发会话端口隔离）、2026-11-07（手动结论先落再 revert 的修序铁律、跨类 `this.` 死调用）。
- `frontend/region-mask-contract.md`（168 行）：**冻结契约**（`:1-8`），`:44-57` 不变量 I0~I8，`:60-68` 唯一构造入口 `makeRegionMask` / 唯一校验 `validateRegionMask`、禁第二处分割实现，`:98-133` 渲染三硬约束（mask-image 走 alpha 非亮度、clipPath 子路径并集须 evenodd 单 path、几何映射两步），`:135-159` 差分样本/翻转集自校准（上限 200 条、零遥测）。
- `frontend/cross-browser-extension-contract.md`（130 行）：单份 manifest 双引擎（`:8-18`）；身份双真源（`:21-31`，Chromium ID 来自 `manifest.key`、Firefox ID 来自 `gecko.id`，`geckoId` 缺失必须 fail）；`:35-53` 三个硬约束字段（`data_collection_permissions` 自 2025-11-03 AMO 强制、`strict_min_version` ≥ 140）；`:70-79` 装载通道矩阵；`:108-130` 后台脚本取字节（base64 传二进制，否则 15 字节 `[object Object]`）。
- `frontend/style-mount-contract.md`（123 行）：冻结契约（`:3`），`:8-30` 成因（`document_start` 时 head/documentElement 皆 null，整张 45KB 样式表被静默丢弃），C1~C4 四契约 + I1~I5 不变量 + 场景 32/33 守护断言。
- `frontend/ui-design-tokens.md`（161 行）：`:1-5` UI 外观唯一权威、深青调逐值照搬 Dark Reader；`:28-71` 完整 token 表（`--svi-bg:#141e24` 等，唯一颜色字面量例外是 `background:#000`，需白名单）；`:73-118` `SviControls` 20 项控件建造器 + 24 个内联 SVG 图标 + emoji 两档码位禁则；`:122-161` v0.6.15 跨面写入纪律（四键↔presetId 耦合、作用域感知写 `setImagesEffective`、选项集默认值构建期注入）。
- `frontend/index.md`（43 行）：只列 8 类指南状态，6 类标 "To fill"、quality/token/region/style/cross-browser 标 "Filled"（`:16-26`），其余 backend/database 等为框架空壳模板（如 `backend/index.md` 全文即 To-fill 模板）。
- 通用 guides `code-reuse-thinking-guide.md`（223 行）、`cross-layer-thinking-guide.md`（327 行，含重复段落）、`mini-memory.md`（45 行）为框架通用模板（讲代码复用/跨层数据流/记忆层），与 trellis 工具本体同源。

**.agents/ 等 dot 目录规则文件**：Dark-viewer 有 162 个 SKILL.md（`.zcode/skills/`、`.agent/skills/`、`.cursor/skills/`、`.codebuddy/skills/` 等平台翻份 + `.agents/skills/` 的 mini-trellis 家族）。抽样全读：`trellis-before-dev/SKILL.md`（51 行，读 prd/design/implement → `--mode packages` → 读 spec index → 读具体指南 → 陈述变更边界）、`trellis-meta/SKILL.md`（85 行，Trellis v0.6 本地架构/通道运行时/记忆/双包发布定制入口）、`.agents/skills/mini-trellis-remember/SKILL.md`（42 行，确认决策写主题 + `add_session.py` 记 journal）。跨仓哈希：`.zcode/skills/trellis-before-dev/SKILL.md` 在 Dark-viewer/Display-preset/Hanime1-improve/Linuxdo-fav/southplus-script 五仓 SHA-256 完全相同（`02a88bae9ee5...`），证明同一脚本批量注入。

### 3.2 Display-preset —— Rust 原生桌面应用（touchbind）

**AGENTS.md（61 行，出处 `D:/Repo/Github-repo/Pubilc/Display-preset/AGENTS.md`）**：`:1-23` 托管块；`:25-34` 结构——主项目 `touchbind/` 是独立 git 仓库（remote `github.com/jiozhaoyue/touchbind`），**工作区根目录不是 git 仓库**，只有 `touchbind/` 内可提交；`TouchBind-TV.ps1` 等原型已废弃勿引用；改代码前必读 `.trellis/spec/desktop/` 的 `display-apis.md`（Windows 显示 FFI 契约）与 `app-contracts.md`（配置/命令/热键契约）；`:36-45` 构建门禁 `cargo build --release` / `cargo test` / `cargo clippy --all-targets -- -D warnings` / `cargo fmt --all -- --check` + 只读冒烟；`:47-62` 硬性禁忌：禁无参运行 `touchbind.exe`/GUI（会弹 UAC 提权，代理只允许 CLI 模式）、CLI 新 flag 须登记进 `is_cli_mode()`、Windows FFI 只进 `src/platform/windows.rs`、`set_mode` 不得丢旋转/位置、缩放走未公开 CCD 调用（GET_DPI_SCALE=-3 / SET_DPI_SCALE=-4）、显示器主标识用友好名、`Settings` 新字段须 `#[serde(default)]`、`Command` 新变体四处闭环。

**CLAUDE.md / GEMINI.md**：均无。

**.trellis/spec/（21 文件，1315 行，全部唯一内容全文已读）**——其独特价值在 `desktop/` 层（4 个文件，为全 8 仓独有）：
- `desktop/app-contracts.md`（108 行）：5 个 Scenario——Settings 向后兼容（serde default + normalize + 导出 version 保持 1，`store.rs`）、全局热键跨线程契约（PostMessage + Mutex/OnceLock，VK 约定）、命令通道三处闭环 + 15s 黑屏保护、能力矩阵与自动修复门控（`RepairAuto` 受 `config.auto_repair` 门控）、平台路由降级（未知平台走 `UnsupportedPlatform` 禁回退 `MockPlatform`，build.rs 宿主 cfg + `CARGO_CFG_TARGET_OS` 双层门控）。
- `desktop/display-apis.md`（66 行）：Windows FFI 六签名；`set_mode` 只置 PELS/FREQUENCY 保留 orientation/position；缩放走未公开 `DisplayConfigSetDeviceInfo` 手写 `#[repr(C)]` 包；`:51-52` Wrong vs Correct——`GetDpiForMonitor` 在非 DPI-aware 进程被虚拟化成 96 DPI（v0.1 实测 bug）；Digimon 触控解绑不得用小缓冲 `RegQueryValueExW` 判存在（会误判 `ERROR_MORE_DATA` 为不存在，2026-10-23 真机复现）。
- `desktop/footprint.md`（97 行）：体积预算（Windows exe ≤10MB / Linux AppImage ≤8MB / 空闲内存 ≤40MB）；release profile `opt-level="z" lto="fat" panic="abort" strip="symbols"`；Slint/rfd 显式特性清单；`:88-97` 凭直觉换 `renderer-software` 反而更大（A/B 实测 +90/+113KB）。
- `desktop/index.md`（21 行）、`frontend/directory-structure.md`（15 行）、`frontend/component-guidelines.md`（23 行）、`frontend/state-management.md`（27 行）、`backend/error-handling.md`（25 行，统一 `CoreError` 退出码 2/3/4/5/6/7）、`backend/quality-guidelines.md`（31 行，cargo 门禁 + 真机矩阵 Windows11/Ubuntu GNOME/Fedora KDE/Arch Sway/Hyprland）、`frontend/quality-guidelines.md`（34 行，Slint 冒烟清单）均为本仓填充的真实约定。

### 3.3 EAappEmulater —— 仅托管块，spec 全为框架空壳

**AGENTS.md（23 行，出处 `D:/Repo/Github-repo/Pubilc/EAappEmulater/AGENTS.md:1-23`）**：纯 mini-trellis 托管块，无自有规则段落。技术栈为 C#（`.sln`、`EADesktop/`、`ModernWpf/`）。

**CLAUDE.md / GEMINI.md**：均无。

**.trellis/spec/（17 文件，1344 行）**：全部为 Trellis 框架空壳模板（frontend/backend 各 index + directory-structure/component/hook/state/quality/type-safety/database/error-handling/logging 类，内容均为 "To be filled by the team" 占位，文件结构可与 Dark-viewer 的 `backend/index.md` 模板全文比对）。唯一内容 SHA-256 与其余仓的对应模板大多一致，说明是批量注入的通用占位；本仓无沉淀自有契约。

**特殊发现**：本仓 `.zcode/skills/trellis-before-dev/SKILL.md` 与其余 5 个全量仓哈希不同（`58e561eb0e29...` vs `02a88bae9ee5...`），但全文对读 51 行内容逐字相同，差异来自 CRLF/LF 行尾（diff 显示 `1,51c1,51` 全文标记而内容一致），非规则内容漂移。

### 3.4 Hanime1-improve —— spec 最丰富、业务规则最完整

**AGENTS.md（23 行）**：纯托管块，无自有规则。`CLAUDE.md`：仅 `node_modules/nodemailer/CLAUDE.md`（第三方，非本仓规则）。

**.trellis/spec/（30 文件，2612 行，全部唯一内容全文已读）**——本仓是 B 组自有规则第二丰富的仓，大量中文业务契约：
- `frontend/local-first-product-contract.md`（156 行）：本地优先产品契约（身份 I1~I5、范围 J1~J5、控制中心 U1~U4、备份 B1~B8，含 Gist/WebDAV 明文默认 + 可选 passphrase、错误矩阵、测试点 T-I/T-D/T-J/T-U/T-B/T-R）；`:1-4` 明标"已确认的产品约束，待实施验证，不能据本规范声称代码已遵循"。
- `guides/site-access.md`（151 行）：取原站必须走代理 + 带浏览器请求头（`:9-16` 铁律：直连/默认 UA 一律 403，换头与换 IP 是两件事）；`:22-29` 本机两代理端口出口 IP 快照（端口 7891 当时 200、10808/10809 当时 403，注明"出口 IP 会变，只是当时快照"，属运行事实非凭据）；`:119-132` 403 排查决策树；`:136-143` 脚本同源不需代理、站点实测无 CSP。
- `guides/browser-automation-runbook.md`（139 行）：`:9-21` 首要纪律——不为让浏览器脚本跟上本地而关浏览器（关浏览器/杀进程每次都要单独征求同意）；`:25-70` Edge 155 起默认配置目录远程调试被彻底封死（三组对照实验 + junction 也无效，Edge 报错原文）；`:74-91` 脚本猫安装页 URL 契约（`url` 参数不能百分号编码）；`:95-129` MV3 `userScripts` 闸门（权限 granted 但命名空间 undefined 的误判）。
- `backend/multi-instance.md`（50 行）：一实例 = 一所有者多账户 + 一 bot 一实例；端口/目录/凭据隔离；内存公式"实例数 × 80–90MiB + 共享基建 ~50MiB"；超预算处理顺序减实例→减池成员→扩内存，禁砍抖动/退避换内存。
- `backend/egress-ops.md`（57 行）：出站对抗基建（mihomo 池 + 桥，`127.0.0.1:18080` 只绑回环）；`:8-13` CF 双判事实基线（TLS 指纹 + 出口 IP 信誉）；`:47-52` 内存测量纪律（cgroup `MemoryCurrent`，禁 `ps -C node` 因 tsx 改 comm）。
- `backend/polling-risk.md`（52 行）：15–30 分钟档 + 15 分钟硬下限（ADR-0006）、抖动错峰、429/503 指数退避（base 2s×2、3 次）、双轮询仲裁（真源唯一、判定实现只有一套）、红线 T3 GET 代取凭据服务器注入。
- `backend/modules.md`（45 行）、`backend/quality-guidelines.md`（83 行）、`backend/index.md`（42 行）：六模块边界 + 千行拆分映射（ADR-0003）+ 依赖铁律；安全红线（外部标识不得拼进路径须 `safeSegment()` 白名单 `^[A-Za-z0-9_-]{1,64}$`、`JSON.parse` 的 error.message 含输入片段不得写日志、不向用户回显服务器绝对路径、原子写失败路径也清理 tmp、夹具形状须与生产真源同形）。
- `frontend/site-dom-truth.md`（121 行）：主站评论 DOM 实测（评论无容器靠 `<br>` 平铺、类名 `comment-index-*`、uid 只在头像文件名 `/image/avatar/<uid>-…` 且须三重收窄含 40px 宽、登录态回复框 30px 头像是自己会误判）；双夹具分工纪律。
- `frontend/e2e-multi-engine.md`（103 行）：五 project 矩阵（chromium/edge/firefox/chromium-mobile/firefox-mobile，191 例）；`:24-33` 假绿陷阱——project 名不含独立 `firefox` 段时漏写 `browserName` 会在 Chromium 上跑"Firefox 用例"且报告全绿；`:51-61` 异步回填数据须自动重试断言、`retries:0` 刻意。
- `frontend/notify-config.md`（95 行）：脚本管意图/服务器管凭据（`:18-22` `PUSHABLE_KEYS` 白名单 fail-closed，出现 channels/bot 键直接拒绝）；配对码界面不出现地址；关注/通知两级；模板转义顺序；投递四档；`:77-90` 只读观察 own-* 事件、绝不改写请求、进 spool 文件。
- `frontend/settings-ui.md`（80 行）：文案短名（标题 ≤4 字、禁「与/和」、note ≤46 字，机器守卫 `copy-guard.test.ts`）；自有 UI 全挂 Shadow DOM（零尺寸宿主、CSS 变量继承穿过 shadow）；零油猴菜单（GM_registerMenuCommand 调用数须 0）；按配置路径归区；保存读回校验；焦点归还的 shadow 重定向坑。
- `frontend/feature-contract.md`（96 行）：Feature 挂载契约（配置版本 +1 + 幂等迁移、scanner marker 不传会吞卡、运行时开关门禁放公共交点、E2E 先 build）。
- `frontend/ui-components.md`（78 行）：U1 已落地（2026-11-07 commit 34e88d0）组件库清单、`src/ui/tokens.css` 唯一 token 真源、字号阶 `--h1e-fs-*`、组件禁则（不发请求/token 外禁硬编码/z-index 从 `var(--h1e-z)` 派生/不改站点 DOM/零依赖）。
- `frontend/quality-guidelines.md`（51 行实质）、`frontend/directory-structure.md`（54 行空壳）、`guides/index.md`（99 行，列出 site-access/browser-automation 等自有两项）、`guides/cross-layer-thinking-guide.md`/`code-reuse-thinking-guide.md`（框架通用模板）等。

### 3.5 Linuxdo-fav —— 仅托管块 + favctl 契约

**AGENTS.md（23 行）**：纯托管块。技术栈 Python（`pyproject.toml`、`favctl/`、`rules.yaml`）。CLAUDE.md / GEMINI.md 均无。

**.trellis/spec/（18 文件，1401 行）**——核心自有契约 `backend/favctl-conventions.md`（57 行）：`:5-12` **只归档不删除**（任何代码路径不得调用 `DELETE /bookmarks/{id}`，归档 = 改名称前缀 `[归档·一次性·分类] 原标题`，灰区落 L4 待人工）；`:13-19` 独立 Chromium（不用日常 profile，App-Bound Encryption 无法解密，Cookie 只导入 `_t`/`_forum_session`/`_bypass_cache`）；`:21-26` 名称写入幂等（只剥离本工具写的前缀）；`:28-38` AI 灰区判定（规则→冲突→AI，缓存键含 SYSTEM_PROMPT 与模型名）；`:45-57` 已知限制（449 条云端书签因 UNIQUE(topic_id, post_number) 冲突丢 5 条楼层书签、BAD CSRF、429 限流、书名 100 字符上限）。其余为框架空壳模板。

### 3.6 southplus-script —— 仅托管块 + 三变体 parity

**AGENTS.md（23 行）**：纯托管块。CLAUDE.md / GEMINI.md 均无。

**.trellis/spec/（17 文件，1331 行）**——核心自有契约 `frontend/quality-guidelines.md`（38 行）：`:9-12` 仓库维护三份同步变体（`南加北加论坛强化脚本(凛%2B).original.user.js` 上游原版 / `.bugfix.user.js` 最小侵入修复版 / `.user.js` 增强版，增强版的 bugfix hunks 须 100% 与 bugfix 版一致）；`:16-20` 禁 userscript 沙箱里裸 `fetch()`（`@grant unsafeWindow` 下丢 Window receiver 触发 Illegal invocation）；`:25-30` 要求 `win.fetch.call(win, url, options)` 显式绑定 + Bugfix Parity；`:34-37` 变体 `node --check` 与 diff 校验。其余为框架空壳模板。

### 3.7 bar-qd —— 部分注入，贴吧签到契约

**AGENTS.md（23 行）**：纯托管块。CLAUDE.md / GEMINI.md 均无。

**.trellis/spec/（18 文件，1368 行）**——核心自有契约 `backend/tieba-signin-architecture.md`（80 行）：`:5-17` 模块分层（网络 I/O / 数据纯函数 / 编排，纯函数层不得读 `process.env` 或发网络请求）；`:19-31` 关注列表三源合并（newmoindex 单源单次最多约 200 吧会漏、paginated 分页全量、manual 兜底，去重键 `name.trim().toLowerCase()`）；`:33-39` 时间预算与顺延语义（deferred 不是失败、退出码 0）；`:41-48` 错误码分类（永久 160003/160004/160008/340006/1010/1011/320022/2150040，可重试 160005/3/1102，防 `error_code:0` 假成功）；`:72-80` 规则调配与动态轮转（配额默认 135、低等级优先、按天轮转、320022 优雅顺延）。`backend/quality-guidelines.md`（34 行，26 项离线断言、禁打印未脱敏 BDUSS）、`backend/error-handling.md`（23 行，四类错误）为自有内容；其余为框架空壳模板。

### 3.8 ALL-SUB-HUB —— 原生仓，最丰富前端业务契约

**AGENTS.md（96 行，出处 `D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB/AGENTS.md`）**：`:1-23` 托管块仍存在（说明其也接入了 mini-trellis 托管块，但 dot 目录未套 22 项模板）；`:25-27` 项目定位（机场订阅聚合与分发浏览器插件，WXT + React 19 + TS + Tailwind v4 + plasmohq/storage，AGPL-3.0，骨架自 all-api-hub 精简重建，上游副本 `.archive/ALL-SUB-HUB-lod/` 只读对照勿引用其代码路径）；`:29-44` pnpm 命令 8 条 + CI 五门（compile/lint/knip/test:coverage/build）；`:46-54` 架构边界（entrypoints→features→services、客户端导入矩阵 R37 数据驱动、R36 登录凭证捕获三层、R39 服务端渲染表单跳转补弹）；`:56-82` 已知坑（plasmohq `Storage.set` 会 JSON.stringify 须存字符串、options hash 路由无斜杠、Radix 下拉合成点击、调试端口全景、Firefox WebDriver BiDi 三纪律、观测不得侵入被测行为、Xboard token 在 localStorage 不在 cookie、硬禁令①绝不真 Edge 传 `--user-data-dir`、硬禁令②CDP 热重载退役、Tailwind v4 source(none) 收窄）；`:90-92` 项目决策纪律（重大方向性决策必须先问用户，落 `.trellis/workflow.md` Rules 节 + 用户级三处同步）；`:94-96` **子代理模型纪律：一律使用 `gemini-3-flash-preview`**，支持显式 `model` 的派发必须传入，配置文件 agent 定义须声明该模型，**平台不支持指定时不派发，由主代理亲自执行**，该规则同时落用户级三处同步。

**CLAUDE.md（1 行，出处 `D:/Repo/Github-repo/Pubilc/ALL-SUB-HUB/CLAUDE.md:1`）**：全文仅 `@AGENTS.md`（Claude Code 引用指令）。归档副本 `.archive/ALL-SUB-HUB-lod/CLAUDE.md` 同为 1 行 `@AGENTS.md`；`.archive/ALL-SUB-HUB-lod/AGENTS.md`（26 行）为旧 Trellis 指令块 + 项目决策纪律（`:23-25`），与现行 AGENTS.md:90-92 同源。

**.trellis/spec/（17 文件，1489 行，全部唯一内容全文已读）**——核心自有契约：
- `frontend/quality-guidelines.md`（180 行）：禁 UI/content script 里跨域 fetch（须 background SW 委托）、禁对原始 JSON 文本做字符串匹配（中文以 `\uXXXX` 传输）、凭据形状检测（JWT 三段点分）、优先用服务端资源 URL、Cloudflare challenge relay（借 tab 的 cf_clearance）、登录态检测 cookie API 兜底、测试两层（vitest + 真实站点 E2E `.env.local`）、第三方 REST API 同 bg 委托、Clash YAML 原始块透传、多格式共享 IR（ClashProxyItem）。
- `frontend/state-management.md`（67 行）：无全局 store、跨上下文状态经 plasmohq storage；`:30-38` 双解析 panic 与 storage key 裸字符串（旧 `storageKeys.ts` 已删勿复活）；`:40-57` 同步就绪持久化（updatedAt + tombstone、LWW 合并、secret Gist 单文件载体 ~7.5MB 丢订阅内容）。
- `guides/index.md`（97 行）、backend/database-guidelines.md（51 行）、backend/quality-guidelines.md（51 行）、frontend/component-guidelines.md（59 行）、frontend/directory-structure.md（54 行）等为框架空壳模板（"To be filled"），但 frontend/index.md（39 行）把 state-management / quality-guidelines 标为 `Partial`（`:20-21`），如实反映填充状态。

**.agents/ 规则文件**：仅 3 个 SKILL.md（`mini-trellis-remember/SKILL.md`、`mini-trellis-session-insight/SKILL.md`、`mini-trellis-update-spec/SKILL.md`），全文已读样本 `mini-trellis-update-spec/SKILL.md`（27 行，durable 契约写 `.trellis/spec/`、一条具体规则胜于原则清单、无任务目录）。

---

## 四、横向发现与冲突

1. **子代理模型三方冲突（最高优先级）**：
   - Dark-viewer：`.trellis/spec/guides/subagent-model-policy.md:19-25` + `AGENTS.md:229-230` → `sonnet`（Claude 原生 Agent）。
   - ALL-SUB-HUB：`AGENTS.md:96` → `gemini-3-flash-preview`（不支持指定则不派发）。
   - 本会话 zcode 全局规则（`C:/Users/caocaobi/.zcode/AGENTS.md` §11.1/§12.4）→ 唯一合法档位 `new-provider/opencodego/hy4-flash-free`。
   - 三者指向不同模型且都以"强制/一律"措辞声明；按 Dark-viewer `subagent-model-policy.md:125`"本仓规则与全局规则冲突时按 §二冲突停下询问用户"，此类冲突须交由主人裁决，子代理不得自行选择。本任务为只读盘点，未派发任何子代理，故未触发冲突决策。
2. **托管块 vs 自有规则的双层结构**：所有 8 仓 AGENTS.md 都有 `<!-- TRELLIS:START/END -->` 托管块（由 mini-trellis refresh 同步），项目自有规则写在块外（Dark-viewer 在 `:243`/`:259` 两次显式声明"写在块外不会被覆盖"）。盘点注入仓规则时必须区分这两层，否则会漏掉真正的本地纪律。
3. **spec 内容的"空壳 vs 实质"二分**：8 仓共 159 份 spec / 86 个唯一 SHA 内容中，约 30 个唯一内容为 Trellis 框架空壳模板（"To be filled by the team"，如所有 `backend/database-guidelines.md`、`frontend/component-guidelines.md`、`frontend/directory-structure.md` 的多数仓版本），其余为已填充的实质契约。实质规则高度集中在 3 仓：Dark-viewer（前端引擎/测试/子代理）、Display-preset（Rust 桌面 FFI）、Hanime1-improve（业务产品/后端运维/前端 UI）、以及 ALL-SUB-HUB（前端扩展）、bar-qd/Linuxdo-fav/southplus-script（各一份核心业务契约）。
4. **框架通用模板内容与注入仓业务无关**：`guides/cross-layer-thinking-guide.md`（327 行）与 `guides/code-reuse-thinking-guide.md`（223 行）大量讲 Trellis CLI 开发、模板注册（`getAllScripts()`）、docs-site 版本路由、`@mindfoldhq/trellis` npm 包元数据等——这是从 trellis 工具本体移植来的通用模板，对 B 组业务仓并非项目纪律。这是"批量注入"的副作用，盘点仓库时须注意区分。
5. **批量注入一致性证据**：`.zcode/skills/trellis-before-dev/SKILL.md` 在 5 个全量仓 SHA-256 完全相同；spec 通用模板在多仓哈希相同；06 报告 `:142`"同一脚本批量注入"的判断在文件级得到印证。差异主要来自 CRLF/LF（如 EAappEmulater）和仓自有填充（如 Dark-viewer quality-guidelines 1086 行 vs 空壳版 51 行）。
6. **迁移状态**：据 `D:/Repo/Github-repo/Pubilc/trellis-card/trellis-card-flutter/HANDOFF.md:113-125`，41 个非镜像项目在 2026-11-03 全量迁移，本仓 trellis-card 保留测试样本。B 组 8 仓的 AGENTS.md 形态与之一致；Display-preset（`:110`"2 个活跃任务归并进 research/legacy"）、bar-qd（`:109`"两次 dry-run 哈希一致，回滚 0 差异"）在交接文档中有逐仓记录。

---

## 五、探测未中 / 未能覆盖清单（gaps）

1. **GEMINI.md 全局 0 个**：对 8 仓 `find -iname "GEMINI.md"` 无输出。已如实列为"不存在"，非遗漏。
2. **CLAUDE.md 顶层仅 ALL-SUB-HUB 1 个**（1 行 `@AGENTS.md`）；Hanime1-improve 的 `node_modules/nodemailer/CLAUDE.md`（56 行）是第三方依赖自带文件，非本仓规则；ALL-SUB-HUB `.archive/` 内有旧副本。**其余 7 仓顶层无 CLAUDE.md**。
3. **SKILL.md 未逐字全文读完 162×6+62+3 份**：按"全读铁令"对 AGENTS/CLAUDE/GEMINI/rules/spec/SKILL/README/说明类规则文件要求全文读，但 SKILL.md 数量极大（前 6 仓每仓 162、bar-qd 62，合计约 1040 份），且经 SHA-256 抽样验证绝大多数是同一模板的平台翻份。实际做法：对**每个不同内容/角色的 SKILL.md 代表**（trellis-before-dev、trellis-meta、mini-trellis-remember、mini-trellis-update-spec 等）全文读完，并用哈希分组证明其余为同内容副本。未对全部 1040 份逐字读取——若主人要求逐字读每一份副本，可追加。
4. **Dot 目录内非规则文件未全读**：如 `.github/workflows/*.yml`、`.codex/config.toml`、`.gemini/settings.json`、`.claude/settings.json` 等 harness 配置文件本任务只做存在性核对与 22 项清单对照，未逐字读全文（任务范围聚焦规则文件 AGENTS/CLAUDE/spec/SKILL/说明类）。其中可能含模型名/hooks 配置等，若需要可追加全读。
5. **README.md / CHANGELOG.md / CONTRIBUTING.md 等说明类文档未全读**：任务要求的"说明类规则文件"本报告聚焦规则规章类（AGENTS/CLAUDE/spec/SKILL），README 等大体量产品文档（如 Dark-viewer README.md 62988 字节）未逐字读全文，仅在 AGENTS.md 与 spec 引用处涉及。若需要可追加。
6. **spec 中"To fill"空壳模板按唯一内容读全文后确认无实质规则**，未逐仓逐份重复读（已用 SHA-256 分组证明同内容）。
7. **`.history/` 归档 spec（Dark-viewer 11 份带时间戳的 spec 历史副本）未逐份读全文**：这些是历史快照（如 `quality-guidelines_20260924024501.md`），非现行规则，已如实列出探测到的路径，未纳入现行规则结论。
8. **未对任何仓库执行写操作**：本任务只读，唯一写入为报告文件；未验证任何构建/测试（不在本任务范围），故本报告不含任何"测试通过"的断言。
9. **未派发任何子代理**：本任务为单人只读盘点，未触发子代理模型冲突决策（见第四节第 1 条）。

---

## 六、脱敏声明

- 全量扫描规则文件中的常见密钥模式（`sk-`、`ghp_`、`bot<8位>:`、`AIza` 等），**未发现明文 API key/token**。
- 报告中出现的 IP（如 `127.0.0.1`、`http://127.0.0.1:15721`、`127.0.0.1:18080`、Hanime1 代理出口 IP 快照 `45.202.249.79` / `20.41.97.196`）均为本机回环地址或文档已标注"会变的运行快照"，非凭据；按任务要求如需视为敏感可脱敏为前 8 字符 + 已脱敏。
- 报告中出现的扩展 ID（`laldjilafbegbdkjoaamjpcljjmanohe`、`liilgpjgabokdklappibcjfablkpcekh`）、bot token / SMTP 密码 / Webhook URL / PAT 等仅为**真源说明中的变量名或公开产品 ID**，无实际密钥值；若发现任何真实 token 值，将按"前 8 字符 + 已脱敏"处理。
- 隐私纪律在规则文件内部亦有明确规定（如 `Hanime1-improve/.trellis/spec/frontend/notify-config.md:15-22` 凭据不下发脚本、`backend/quality-guidelines.md:34-40` JSON.parse 错误消息不写日志、`:42-49` 不回显服务器路径、`bar-qd/backend/quality-guidelines.md:30` 禁打印未脱敏 BDUSS），本报告遵守同等标准。

---

## 七、报告元信息

- 独占写入文件（唯一写入点）：`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/13-pubilc-b-group.md`
- 报告语言：中文（全篇）。
- 探查命令清单（关键）：`ls -la <父目录>`（确认 8 仓存在）、`find <repo> -maxdepth 6 -type f (...)`（规则文件清单）、`wc -l`（行数）、`find ... -name "*.md" -exec sha256sum`（spec/SKILL 唯一内容分组）、`python -c`（86 唯一内容的代表/行数/共享仓映射与空壳分类）、`grep -rnE`（22 项真源定位）、`find -iname "GEMINI.md"`（0 个）、`diff`（SKILL.CRLF 差异判定）、`grep -rilE`（敏感串扫描，0 命中）。所有命令单条前台运行均 <10 秒。

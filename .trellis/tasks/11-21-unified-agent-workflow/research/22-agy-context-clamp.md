# Antigravity 上下文钳制分发副本互斥 · 实测裁决报告

> 任务来源：design.md §5 裁决④（分发副本互斥 → 派探子实测 agy 当前上下文钳制实际值定胜负）。
> 性质：只读实测。除本报告外，未写/改/删任何文件（2026-11-22 主代理 find 复核：任务目录、.trellis/tmp、Harness-repo 均无遗留），未执行任何 git 操作，未触碰任何 API 链接设置（8317/15721 保持现状）。
> 口径：结论均带绝对路径出处；实测项附命令与输出；路径先探测后读取，不猜路径；全文级读取规则/配置/报告类文件；无明文凭据，涉密项按占位符原样记录不落明文。
> 探测日期：2026-11-22。

---

## 0. 结论速览（裁决）

**哪处生效：claude / codex / zcode 三份分发副本的「512K 已改」陈述为当前事实。**
**哪处失效/漂移：antigrivity 分发副本的「已回退原版」陈述为过时漂移——该陈述停留在 2026-11-14 时点，与文件系统 11-22 现状相悖，定性为时间线失同步（见 §5）。**

实测钳制值：**引擎钳制由 256000（约 256K）改写到 512000（512K）**，即 `min(x, 256000)` → `min(x, 512000)`（imm32 `0x3e800`→`0x7d000`），并 NOP Gate 3B 实验覆盖 jcc。补丁**已落地且为 shim 配置当前路由的目标二进制（磁盘层确认；运行时是否已加载未验证，见 §7 gap1/gap4）**。

裁决置信度：**极高（磁盘层硬证据三重锁定）**——见 §4 哈希逐字节比对、manifest、shim 路由；运行时加载环节未验证（如实列入 §7 gaps）。唯一未能从文件系统验证的环节是「app 是否已重启加载新二进制」（manifest 标记 `needsRestart: true`），此项如实列入 §7 gaps。

---

## 1. 探测清单（实测，非猜测）

### 1.1 06-agy-full.md 报告中提到的候选配置路径（全文已读，247 行，wc -l 实测）
出处：`D:/Repo/Github-repo/Pubilc/trellis-card/.trellis/tasks/11-21-unified-agent-workflow/research/v2/06-agy-full.md`
- 第 174 行：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/globalStorage/agent-host-config.json`（305 行）
- 第 188 行：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/settings.json`（212 行）
- 第 200 行：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/mcp.json`（249 行，本报告未读，与钳制无关）

### 1.2 精确探测结果（ls 实测）
```
ls -la "C:/Users/caocaobi/AppData/Roaming/Antigravity/User"
→ agent-sessions.code-workspace, chatLanguageModels.json, keybindings.json,
  mcp.json, settings.json, settings.json.bak-20261103-120007,
  settings.json.bak-proxy10808-20261102-170259, globalStorage/, profiles/, ...
ls -la "C:/Users/caocaobi/AppData/Roaming/Antigravity/User/globalStorage"
→ agent-host-config.json (11109 B, Oct 23 03:32), agent-host-storage.json,
  agent-host.db, storage.json, state.vscdb, ...
```

### 1.3 关键发现：钳制值不在 JSON 配置里
全读 `agent-host-config.json`（305 行）与 `settings.json`（212 行）后确认：
- 两文件中**不存在**任何名为 context window / clamp / 限制 的钳制键。
- 最接近的数值/开关键仅为（均非上下文钳制值）：
  - `agent-host-config.json:91` `skillCharBudget: 30000`
  - `agent-host-config.json:23` `agentOrchestrationLimits: "on"`
  - `agent-host-config.json:94` `modelCapabilityOverrides: {}`（空对象）
  - `settings.json:30` `chat.agent.maxRequests: 1000`
  - `settings.json:165` `chat.permissions.default: "autoApprove"`
- 结论：design.md §5 裁决④括号内「（agent-host-config/settings）」的指向有偏差——真实钳制陈述落在**分发副本 AGENTS.md 与 agy-context-config SKILL.md**，实际钳制值落在**引擎二进制补丁**。这是本次实测最重要的路径校正。

### 1.4 互斥陈述来源定位（grep 实测）
```
grep -rn "钳制" <任务目录>
→ design.md:82
→ research/v2/09-harness-repo-full.md:108,109,168
→ research/v2/20-repo-group-rules-final.md:40
```
出处 `research/v2/09-harness-repo-full.md:168`（全文已读相关段）：明确记录「antigrivity/AGENTS.md:34 写回退原版，claude/codex/zcode AGENTS.md:12 写已改 512K，同一被分发内容出现互斥陈述，需主人裁定」。该报告只读范围内无法判定，本次实测补足判定。

---

## 2. 互斥陈述两组（规则类文件全文已读）

### 2.1 组 A：antigrivity 副本「已回退原版」派
- `D:/Repo/Harness-repo/antigrivity/AGENTS.md:34`（全文 48 行已读）：
  「上下文预算约定：引擎钳制补丁**已于 2026-11-14 按用户要求回退至原版**（方法存档在该 skill 第 2 节）；如需重新应用，先读该 skill 的备份与恢复小节。」
- `D:/Repo/Harness-repo/antigrivity/.agents/skills/agy-context-config/SKILL.md:41,43`（全文 74 行已读）：
  - 标题「## 2. 512K 上下文解锁（**已按用户要求回退至原版**，方法存档）」
  - 「**当前状态：未打补丁**（2026-11-14 恢复出厂字节，sha256 `65cdb8d1...` 与原版逐字节一致；manifest 已删除，bin/ 无遗留文件）。保留的 `.orig` 备份在 `%LOCALAPPDATA%\AntigravityContextMeter\backups\context-unlock\`。」

### 2.2 组 B：claude / codex / zcode 副本「512K 已改/已应用」派
- `D:/Repo/Harness-repo/{claude,codex,zcode}/AGENTS.md:12`（三份各 26 行，全文均已读，内容逐字相同）：
  「上下文预算约定：本机引擎钳制已改 512K（只到 512K，不追 900K/1M）；任何补丁操作前先读该 skill 的备份与恢复小节。」
- `D:/Repo/Harness-repo/{claude,codex,zcode}/.agents/skills/agy-context-config/SKILL.md:41,44-48`（三份各 72 行，全文均已读，内容逐字相同）：
  - 标题「## 2. 512K 上下文解锁（已应用，等 app 重启生效）」
  - 第 44 行：Gate 3A `min(x, 256000)` → `min(x, 512000)`（imm32 `0x3e800`→`0x7d000`）
  - 第 45 行：Gate 3B 实验覆盖 jcc 已 NOP（2 字节）
  - 第 48 行：验证「重启 app 后 context-viewer 徽标 budget 应为 `512000`（旧值 256000）」

---

## 3. 补丁机制真源（全文已读）

出处：`D:/Repo/Harness-repo/tmp/patch-512k.js`（179 行，全文已读）——这是实际打补丁的脚本，也是钳制值的第一手法源：
- 第 3-7 行注释： surgical 512K clamp patch，保留 `min(x, CLAMP)` 语义，仅将 256000→512000，硬上限精确 512K。
- 第 33-34 行：`CLAMP_256K_X64 = 81fa00e80300be00e803000f42f2`；`CLAMP_512K_X64 = 81fa000d0700be000d07000f42f2`（`0x0007D000 = 512000`）。
- 第 44-48 行（**关键路径校正**）：2026-11-21 起 AGY 2.34.0 装了 agbridge shim，实际加载 `language_server.agb-patched.exe`（由 agbridge 从 `.agb-orig.exe` 重新生成）；老目标 `language_server.exe` 变成 7MB stub，打它已无效——补丁必须打到 shim 真正路由的 patched 文件。
- 第 95-112 行：Gate 3A 写 512000 clamp 并读回校验；Gate 3B NOP jcc。
- 第 152-171 行：写 manifest 到备份目录，variant 记为「512K clamp (0x3e800 -> 0x7d000), Gate 3B NOPed」。

---

## 4. 实测证据链（命令 + 输出，胜负手）

### 4.1 备份目录与二进制实测
```
ls -la "C:/Users/caocaobi/AppData/Local/AntigravityContextMeter/backups/context-unlock"
→ manifest.json                                          1107 B  Nov 21 17:04   ← 存在（组A称"已删除"）
→ gate3b.json                                             344 B  Nov 18 14:43
→ language_server.agb-patched.exe_374d2ccc386b.orig  207245312 B  Nov 21 16:52
→ language_server.exe_65cdb8d132fc.orig              215547392 B  Nov 14 06:20
→ language_server.exe_cad159f1b49f.orig              215543296 B  Nov 18 12:01
→ language_server.exe_d2270fcf63df.orig              215543296 B  Nov 18 14:43
→ enhance/  (agy.exe.orig.bak 11-14; language_server.exe.orig.bak 11-18)

ls -la "C:/Users/caocaobi/AppData/Local/Programs/antigravity/resources/bin"
→ language_server.exe                 7025152 B  Nov 21 16:52   ← 当前仅 7MB stub
→ language_server.agb-orig.exe      207245312 B  Nov 21 04:24   ← 有遗留（组A称"无遗留"）
→ language_server.agb-patched.exe   207245312 B  Nov 21 17:04   ← 有遗留且为补丁产物
→ agbridge-shim.json                    297 B  Nov 21 16:52
```
备份时间戳链证明：11-14 回退（65cdb8d1）之后，**11-18、11-21 又重新打过补丁**——组 A 陈述停留在 11-14 状态未同步。

### 4.2 manifest.json 原文（全文已读）
出处：`C:/Users/caocaobi/AppData/Local/AntigravityContextMeter/backups/context-unlock/manifest.json`
- 第 2 行 `targetPath` = `.../bin/language_server.agb-patched.exe`
- 第 8 行 `patchedSha256` = `c944c79f9cbec998f764153262822c8273c9dfe3ad3ffe29da489026811e464d`
- 第 9 行 `patchedAt` = `2026-11-21T09:04:38.543Z`
- 第 10 行 `needsRestart: true`
- 第 16 行 `variant` = `512K clamp (0x3e800 -> 0x7d000), Gate 3B NOPed`
→ 这是一份 patch-512k.js 生成的、明确记录 512K 补丁「已应用」的 manifest，与组 A 的「manifest 已删除、未打补丁」陈述相悖（组 A 陈述停留在 11-14 时点；11-18/11-21 重新补丁后组 A 未同步）。

### 4.3 shim 路由（全文已读）
出处：`C:/Users/caocaobi/AppData/Local/Programs/antigravity/resources/bin/agbridge-shim.json`
- 第 4 行 `original` = `language_server.agb-orig.exe`
- 第 5 行 `patched` = `language_server.agb-patched.exe`
→ shim 静态配置的路由目标为 patched 文件（配置层确认）；「运行时引擎是否已实际加载」需 app 重启与 shim.log 佐证，见 §7 gap1/gap4。

### 4.4 哈希逐字节比对（决定性铁证）
```
sha256sum "C:/Users/caocaobi/AppData/Local/Programs/antigravity/resources/bin/language_server.agb-patched.exe"
→ c944c79f9cbec998f764153262822c8273c9dfe3ad3ffe29da489026811e464d

manifest.json:8 patchedSha256
→ c944c79f9cbec998f764153262822c8273c9dfe3ad3ffe29da489026811e464d
```
两者**逐字节一致** → 磁盘上当前存在的 agb-patched.exe 就是 manifest 记录的那次 512K 补丁产物，补丁确已落地、未被后续更新覆盖、未被回滚。

（旁证：`sha256sum language_server.exe`（7MB stub）= `7209487e...`；`language_server.agb-orig.exe` = `cc94d648...`，均非组 A 所称的 `65cdb8d1...` 原版哈希，说明当前状态既非组 A 描述的"原版"，而是补丁态。）

---

## 5. 裁决结论与置信度

| 判据 | 指向 | 强度 |
|---|---|---|
| agb-patched.exe sha256 == manifest.patchedSha256 | 组 B（512K 已改） | 硬证据·逐字节 |
| manifest.json 存在且 patchedAt=11-21、variant=512K | 组 B | 硬证据 |
| shim 路由到 agb-patched.exe，language_server.exe 仅 7MB stub | 组 B | 硬证据 |
| 备份时间戳链 11-14→11-18→11-21 存在二次补丁 | 组 B（组A 过时） | 强证据 |
| patch-512k.js 脚本注释与补丁字节定义 | 组 B（钳制=512000） | 硬证据 |
| 组 A 声称"未打补丁/manifest 已删除/bin 无遗留" | 与 11-22 文件系统现状逐条相悖 | 过时（时间线失同步） |

**裁决：组 B（512K 已改）生效，组 A（已回退原版）失效/漂移。**
置信度：**极高**。理由：存在哈希逐字节比对 + manifest + shim 路由三重互相印证的硬证据，且组 A 的三项事实陈述（未打补丁、manifest 已删除、bin 无遗留）与文件系统 11-22 现状逐条相悖——组 A 陈述带明确 11-14 时点（AGENTS.md:34「已于 2026-11-14 按用户要求回退」），.orig 备份时间戳（Nov 14 06:20）佐证 11-14 确有原版状态，故定性为时间线失同步而非虚构。漂移性质可判定为**时间线失同步**——antigrivity 作为分发源停留在 11-14 回退状态，而 11-18/11-21 重打补丁后只有 claude/codex/zcode 三份副本被更新，antigrivity 未同步。

---

## 6. 供主代理修分发副本的建议（本探子只裁决，不修改）

1. **以组 B 为真源统一口径**：正确陈述 = 「引擎钳制已改 512K（只到 512K，不追 900K/1M）；补丁已落地于 `language_server.agb-patched.exe`，钳制值 256000→512000（0x3e800→0x7d000），Gate 3B 已 NOP」。
2. **需修正的失效副本**（改写组 A 陈述）：
   - `D:/Repo/Harness-repo/antigrivity/AGENTS.md:34`
   - `D:/Repo/Harness-repo/antigrivity/.agents/skills/agy-context-config/SKILL.md:41`（标题）与 `:43`（当前状态整段，含"未打补丁/65cdb8d1/manifest 已删除/bin 无遗留"全部错误陈述）——应改为与 claude/codex/zcode 同版。
3. **组 B 内部次要漂移（建议一并补强）**：claude/codex/zcode 三份 SKILL.md 第 41 行标题「已应用，等 app 重启生效」与实测一致（补丁已落地），但第 43 行「目标二进制 = `language_server.exe`」已过时——patch-512k.js:44-48 与新 manifest 显示真实目标已迁移到 `language_server.agb-patched.exe`（language_server.exe 已降为 7MB stub）。建议三份副本第 43 行同步目标路径，并补记 manifest `needsRestart: true`。
4. **真源落点提醒**：antigrivity 是 `distribute-agy-config.ps1` 的分发源（`09-harness-repo-full.md:121-129` 全文已读证实），故必须先修 antigrivity，再重新分发，否则漂移会再次扩散。

---

## 7. Gaps（未覆盖 / 未能验证，如实列出）

1. **app 重启状态未验证**：manifest 标记 `needsRestart: true`，补丁文件已落地且为 shim 路由目标，但「运行中的 app 是否已重启并加载新二进制」无法从文件系统判定；未启动 GUI、未读 context-viewer 实时 budget（`512000`）做运行时确认。此为只读探子能力边界，不影响"补丁已落地生效路径"的结论。
2. **mcp.json 未读**：`C:/Users/caocaobi/AppData/Roaming/Antigravity/User/mcp.json`（249 行）与上下文钳制无关，未全读（06 号报告已有全文提炼）。
3. **备份 .orig 二进制内部未反汇编**：未逐字节检查 Gate 3A/3B 机器码位置，钳制值 256000→512000 依据 patch-512k.js 字节定义与 manifest variant 记录，属代码/文档层确证，非反汇编层确证。
4. **shim.log 未读**：`C:/Users/caocaobi/AppData/Roaming/agbridge/shim.log`（agbridge-shim.json:6 指向）未读，未核实运行时实际加载记录。
5. **未触碰 API 链接与凭据**：按要求 8317/15721 保持现状未改；settings.json 中 apiKey 为 `$UCPSECRET:` 加密占位符、无明文，未尝试解密、未在报告落明文。

---

## 8. 附：本次执行的完整命令清单（可复核）

- `ls -la "C:/Users/caocaobi/AppData/Roaming/Antigravity"` / `.../User` / `.../User/globalStorage`
- `ls -la "<任务目录>"`、`grep -rn "钳制" <任务目录>`、扩大关键词 grep（context/clamp/128k/512K 等，输出经 stdout 管道读回，未落盘）
- `find "D:/Repo/Harness-repo" -type d -name "agy-context-config"`（命中 4 份）
- `ls -la` ×3：备份 context-unlock 目录、enhance 目录、bin 目录；`ls -la .../tmp/patch-512k.js`
- `sha256sum language_server.exe` / `language_server.agb-patched.exe` / `language_server.agb-orig.exe`
- `grep -nE "当前状态|回退|未打补丁|512K|manifest|已改" <四份 SKILL.md>`
- Read 全文：06-agy-full.md、design.md、09-harness-repo-full.md(节)、agent-host-config.json、settings.json、antigrivity 与 claude/codex/zcode 各 AGENTS.md、各 agy-context-config SKILL.md、manifest.json、gate3b.json、agbridge-shim.json、patch-512k.js

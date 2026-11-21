# 全机噪音 / 备份 / 失效文件全量审计报告

- 审计日期：2026-11-21
- 审计人：噪音全量审计子代理
- 性质：**只读探查**。除本报告外未修改 / 删除任何被盘点文件。
- 路径基准：本机 `C:/Users/caocaobi`（用户主目录，全局配置真源）与 `D:/Repo/Github-repo/Pubilc/trellis-card`（仓库）。

## 〇、关键范围说明（先读）

任务原文提到「`.claude/.codex/.agents/` 下 8 份备份」「`.codex/rules/default.rules`」「zcode hooks 2 份 `.bak-20261031`」。经实测：

- 仓库内 `D:/Repo/Github-repo/Pubilc/trellis-card/.claude|.codex|.agents|.zcode` **均无备份文件**，也无 `.codex/rules/` 目录（探测命令 `find <dir> -type f -iname "*bak*"` 无输出；`ls .codex/rules/` 返回 `NO_RULES_DIR`）。
- 上述目标全部位于**用户主目录** `C:/Users/caocaobi/.claude|.codex|.agents|.zcode`（命令 `ls -la C:/Users/caocaobi/.codex/rules` 命中 `default.rules` + `languages/`）。本报告以实测命中路径为准。

## 一、8 份 AGENTS.md / CLAUDE.md 备份与现行版 diff

现行版三处互比完全一致：`diff -q .agents/AGENTS.md .codex/AGENTS.md` 无输出（相同）。现行版共 175 行，含「铁律0:REPORT-ALL-WRITES」标记（第 1、10 行）与「第13节 前端设计铁律」（第 146 行）——说明现行版是三处同步的最新版。

8 份备份 `diff -q` 全部 **differ**（无一份与现行版相同）。关键差异行（用 `diff <bak> <现行> | grep '^>'` 提取，即现行版相对备份的新增内容）与代际判定如下：

| # | 绝对路径（备份） | 类型 | 与现行版关系 | 行数 | 代际标记 | 处置建议 |
|---|---|---|---|---|---|---|
| 1 | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20260924-batch4b` | 规则备份 | differ，现行版新增「铁律0 REPORT-ALL-WRITES」整段（现行第1-10行）及后续章节 | 85 | 铁律0=0 / 第13节=0 / 检索先行=2 | 旧版（2026-09-24），已被 11-15 版取代；建议归档留存后删除 |
| 2 | `C:/Users/caocaobi/.agents/AGENTS.md.bak-20261115-fe` | 规则备份 | differ，现行版新增「第13节 前端设计与展示产出铁律」（现行第146行起，含13.1/13.2） | 143 | 铁律0=2 / 第13节=0 / 检索先行=2 | 最接近现行版的一代（11-15），含铁律0但缺第13节；建议归档后删除 |
| 3 | `C:/Users/caocaobi/.agents/AGENTS.md.bak_pardon_20260904` | 规则备份 | differ，现行版新增「铁律0」整段 | 48 | 铁律0=0 / 第13节=0 / 检索先行=2 | PARDON 治理期旧版（2026-09-04），最早代际之一；建议归档后删除 |
| 4 | `C:/Users/caocaobi/.codex/AGENTS.md.bak_20260815_215242` | 规则备份 | differ，现行版新增铁律0、第6节PARDON、第7/8/9节、NONBLOCK-EXEC、第10节、第13节 | 41（实测 `wc -l`） | 全文已读：仅到第5节「个性化条目」，无铁律0/无第13节 | **最旧版**（2026-08-15），实读全文见下；建议归档后删除 |
| 5 | `C:/Users/caocaobi/.codex/AGENTS.md.bak-20260924-batch4b` | 规则备份 | differ，现行版新增「铁律0」整段 | 137 | 铁律0=0 / 第13节=0 / 检索先行=2 | 旧版（2026-09-24）；建议归档后删除 |
| 6 | `C:/Users/caocaobi/.codex/AGENTS.md.bak-20261115-fe` | 规则备份 | differ，现行版新增「第13节」 | 143 | 铁律0=2 / 第13节=0 / 检索先行=2 | 次新版（11-15），缺第13节；建议归档后删除 |
| 7 | `C:/Users/caocaobi/.codex/AGENTS.md.bak_pardon_20260904` | 规则备份 | differ，现行版新增「铁律0」整段 | 100 | 铁律0=0 / 第13节=0 / 检索先行=2 | PARDON 期旧版；建议归档后删除 |
| 8 | `C:/Users/caocaobi/.claude/CLAUDE.md.bak-20261115-fe` | 规则备份 | differ，现行版新增「第13节」 | 145 | 铁律0=0 / 第13节=0 / 检索先行=2 | Claude 侧 11-15 旧版（CLAUDE 类本身不适用铁律0）；建议归档后删除 |

**全读铁令执行证据（用 Read 工具读全文，非只读开头）**：

- 现行版 `C:/Users/caocaobi/.agents/AGENTS.md`：全文 175 行已读。关键实文出处：第 1-10 行「铁律0 REPORT-ALL-WRITES」；第 12-28 行「检索先行双通道」；第 41-46 行「4.5 计划先行铁律」；第 68-78 行「第6节 PARDON 治理」；第 102-114 行「第9节 Trellis 任务卫生」；第 116-132 行「NONBLOCK-EXEC 非阻塞/10秒硬上限」；第 135-143 行「第10节 禁止AI自测」；第 146-175 行「第13节 前端设计铁律」。
- 最旧备份 `C:/Users/caocaobi/.codex/AGENTS.md.bak_20260815_215242`：全文 42 行已读。实文出处：第 1 行「# 全局强制规则——检索先行（实例版）」，第 7 行「## 1. 检索先行（双通道）」，第 27 行「## 4. 子代理」，第 31 行「## 5. 个性化条目」，止于第 41 行 socks5 代理失效说明——**无任何后续新增章节**，确为最旧代际。

**结论**：8 份备份均为被现行三处同步版取代的历史代际，无一份含现行版独有的第13节；`20261115-fe` 两份（.agents/.codex）含铁律0但缺第13节，是最接近的上一代。可归档留档后清理，无保留为现行依据的价值。

## 二、`.codex/rules/default.rules` 全文逐条失效性判定

路径：`C:/Users/caocaobi/.codex/rules/default.rules`（9 行，已用 Read 工具读全文）。目录另有 `languages/{golang,python,rust,typescript}.md` 共 4 份语言守则（均已全文读取，为通用编程守则，不依赖本机路径，判定为**有效**）。

逐条判定（实文出处为 default.rules 行号）：

| 行 | 规则内容（prefix_rule） | 失效性判定 | 依据 |
|---|---|---|---|
| 1 | `pwsh -Command Start-Process ... -WorkingDirectory 'D:\Project-repo\otakuroom' ... python -m otakuroom_audit.cli --config config.example.toml --mcp-url http://localhost:4850/mcp serve` → allow | **失效** | 实测 `ls -ld D:/Project-repo/otakuroom` 返回 `No such file or directory`；`config.example.toml`/`otakuroom_audit/cli.py`/`src` 同样不存在。目标目录整体已不存在，规则指向空路径。 |
| 2 | `Stop-Process -Id 46360 -Force -ErrorAction SilentlyContinue` → allow | **失效** | 实测 `Get-Process -Id 46360` 无输出，该 PID 当前无进程。硬编码 PID 为一次性值，重启后必然失效，属于历史残留。 |
| 3 | `npm install` → allow | 有效（通用） | 通用包管理命令白名单，不依赖本机路径。 |
| 4 | `npm run build:webui` → allow | 有效（通用） | 通用构建命令白名单。 |
| 5 | `pwsh -Command $env:PYTHONPATH='src'; python -m pytest` → allow | 有效（通用，但含隐式 cwd 依赖） | 通用测试命令；`src` 为相对路径，依当前目录而定，非失效规则。 |
| 6 | `python -m pip install` → allow | 有效（通用） | 通用包管理命令白名单。 |
| 7 | `cargo test` → allow | 有效（通用） | 通用测试命令白名单。 |
| 8 | `npm run build:desktop` → allow | 有效（通用） | 通用构建命令白名单。 |
| 9 | `docker` → allow | 有效（通用） | 通用命令白名单。 |

**default.rules 结论**：9 条中 **2 条失效**（第 1、2 行：otakuroom 绝对路径 + 硬编码 PID 46360），7 条为通用命令白名单仍有效。建议删除或更新第 1、2 行；其余保留。语言子规则 4 份（golang/python/rust/typescript.md）均为通用守则，**全部有效**，无需处置。

## 三、zcode hooks 2 份 `.bak-20261031` diff

路径：`C:/Users/caocaobi/.zcode/hooks/`（`diff -q` 两份均 differ）。

| 备份绝对路径 | 类型 | 与现行版关系 | 关键差异（备份 → 现行） | 处置建议 |
|---|---|---|---|---|
| `C:/Users/caocaobi/.zcode/hooks/delegate-project-hook.mjs.bak-20261031` | hook 脚本备份 | differ；现行版是修复后的增强版（现行 3245 字节 vs 备份 2757 字节） | 备份旧版 `resolveProjectDir()` 命中即 return、最多8层、失败回落 `process.cwd()`；现行版改为「候选逐个校验 .zcode/hooks/<script> 真实存在 + cwd 向上最多8层祖先探测，全落空返回 null → fail-open」，并新增 ZCODE_PROJECT_DIR 之外的候选与 exit(0) 兜底。实文出处：备份第14-16行注释为旧描述，现行第14-16行标注「2026-10-31: 修复子目录会话 hook 静默失效」 | 已被含子目录会话修复的现行版取代；建议归档后删除 |
| `C:/Users/caocaobi/.zcode/hooks/goal-continuation.mjs.bak-20261031` | hook 脚本备份 | differ；现行版增强（现行 3885 字节 vs 备份 3328 字节） | 备份旧版 `projectDir = argvDir \|\| ZCODE_PROJECT_DIR \|\| CLAUDE_PROJECT_DIR \|\| cwd`（4 行直接取值，无校验）；现行版改为候选数组 + dirname 向上遍历最多8层祖先、逐个校验 `.zcode/goal-state.json` 存在取首个命中，未命中则 allow()。实文出处：现行第17-19行注释标注向上探测逻辑，备份第17行仅一句优先级描述 | 已被增强版取代；建议归档后删除 |

注：两份 `.bak-20261031` 与现行版同日（10-31）生成，是当日修复前的快照；现行版注释明确记录了修复内容，备份无独立价值。

## 四、散落垃圾候选（只列名，未做任何修改）

### 4.1 `~$` 前缀 Office 临时文件（用户主目录顶两层实测）

- `C:/Users/caocaobi/Downloads/~$252252_宫秭义 实验一_2025.doc`
- `C:/Users/caocaobi/Downloads/~$252252_宫秭义 实验二_2025.doc`

处置建议：Word 打开文档时生成的锁文件，非本人有效文档，可安全删除。

### 4.2 `*.tmp` / `*.old`（探测深度 ≤4，节选代表性条目）

- `C:/Users/caocaobi/.codex/..codex-global-state.json.bak.tmp-1781954644990-a5c69490-7d29-4827-b0fa-5ca41cf383ae`（68993 字节，6月20日）
- `C:/Users/caocaobi/.codex/..codex-global-state.json.tmp-1780733687793-edad9091-0f36-4a79-8841-f7e14d6da387`（20432 字节，6月6日）
- `C:/Users/caocaobi/.gemini/bin/agy.exe.1789205855118770300.old`
- `C:/Users/caocaobi/.grok/bin/grok.exe.old`
- `C:/Users/caocaobi/.h1e-ant/profile-h1e/Default/LOG.old`
- `C:/Users/caocaobi/.ssh/known_hosts.old`
- `C:/Users/caocaobi/.codebuddy/local_storage/entry_ebd97dbbc4569449716fc7a5e642f683.info.61741662-fee6-4c56-b111-63b8d223e132.tmp`
- `C:/Users/caocaobi/AppData/Local/Temp/*.tmp`（60+ 个系统临时文件，含 `probe_*.tmp`、`AFX*.tmp`、`wct*.tmp`、`APKTOOL*.tmp` 等）
- `C:/Users/caocaobi/AppData/Roaming/discord/2407f247-1d15-4c3d-956a-b2b17f4ec425.tmp`
- `C:/Users/caocaobi/AppData/Roaming/sillytavern-card-manager/chat_store.json.45508.4.tmp`

处置建议：`*.old`/`*.tmp` 多为工具升级或运行残留；`.ssh/known_hosts.old` 为 ssh 自动备份，可保留或按需删除；系统 Temp 目录下临时文件可由系统清理工具处理。仓库内 `D:/Repo/Github-repo/Pubilc/trellis-card` 在深度5内**未发现** `*.tmp`/`*.old`/`~$` 文件。

### 4.3 nodes 垃圾候选（目录名命中，仅列名未测体积）

- `C:/Users/caocaobi/.ahtml/runtime/node_modules`
- `C:/Users/caocaobi/.dsh/profiles/node_modules`
- `C:/Users/caocaobi/.gemini/config/node_modules`
- `C:/Users/caocaobi/neuro-book/node_modules`
- 另有 `.codex/.tmp/bundled-marketplaces/**/node_modules/classic-level/.../port_uv.h.bak` 等 6 处嵌套备份（见第五节）

处置建议：node_modules 为依赖目录，通常可重装恢复；是否删除需主人按各工具使用情况裁定（涉及删除属不可逆，本报告仅列名不操作）。

## 五、其它 `.bak` 类文件（全量枚举补充）

命令：`find .claude .codex .agents .zcode -type f -iname "*.bak*"`，除前述 8+2 份外还命中：

- `C:/Users/caocaobi/.codex/.codex-global-state.json.bak`（11415 字节，与现行 `.codex-global-state.json` 同大小同日期 11-12，为状态文件滚动备份）
- `C:/Users/caocaobi/.codex/auth.json.bak`（54 字节，4月12日；**含凭据，脱敏：前8字符 + 已脱敏**，本审计不读取其内容）
- `C:/Users/caocaobi/.claude/keysmith/claude-project-rules.md.bak_20261020_101103`
- `C:/Users/caocaobi/.codex/backups_state/provider-sync/{20260728173059,20260728173415,20260729110117,20260729110728,20260729110838,20261015115348,20261015115452,20261015120243,20261020163717}/.codex-global-state.json.bak`（9 份 provider-sync 状态快照）
- `C:/Users/caocaobi/.zcode/v2/agents-state.json.bak`
- `port_uv.h.bak` × 6：位于 `.codex/.tmp/bundled-marketplaces/**` 与 `.codex/plugins/cache/openai-bundled/**` 的 npm 包内（`classic-level/deps/leveldb/port-libuv/`），属第三方包自带备份，建议不动。

处置建议：状态快照类（.codex-global-state.json.bak / backups_state）为程序滚动备份，保留；auth.json.bak 含凭据，脱敏留存即可；第三方包内 port_uv.h.bak 不动。

## 六、chrome 调试残留目录体积（`du` 单目录实测）

探测命令分别在用户主目录与仓库做 `find -maxdepth 4 -type d -iname "*chrome*debug*" -o -iname "*debug*profile*" -o -iname "*chrome-profile*"`，命中：

| 绝对路径 | 类型 | 体积（`du -sh`） | 处置建议 |
|---|---|---|---|
| `C:/Users/caocaobi/AppData/Local/Temp/test-chrome-profile` | 调试残留目录 | 0（仅含空 `Crashpad` 子目录） | 空壳，可直接删除 |
| `C:/Users/caocaobi/AppData/Local/Temp/xuexitong-chrome-profile` | 调试残留目录 | 164K（`Default` 132K + crx/component cache 各4K 等） | 学习通相关 chrome 调试配置残留，非工作数据，可删除 |

注：任务原文点名的 `.chrome-debug-profile` 精确名称**未命中**（已探测用户主目录与仓库 maxdepth 4，均无此目录）；上表为实际存在的同类调试 profile 目录。仓库内无 chrome 调试残留。

## 七、总处置建议汇总

1. **可归档后删除**（8 份 AGENTS/CLAUDE 备份 + 2 份 hooks .bak-20261031）：均已被含最新修复的现行版取代，无独立保留价值。归档建议保留 1 份 `20261115-fe` 作代际留档即可。
2. **应更新规则**：`default.rules` 第 1 行（otakuroom 路径已不存在）、第 2 行（PID 46360 已失效）——删除或改写；其余 7 条 + 4 份语言守则保留。
3. **可直接清理**：`~$` Office 锁文件 2 个、两个 chrome 调试 profile、`AppData/Local/Temp` 下大量 `*.tmp`。
4. **需主人裁定**（涉及不可逆删除）：各 `node_modules` 目录、`.gemini/.grok` 的 `*.old` 升级备份、`.ssh/known_hosts.old`。
5. **保留**：`.codex-global-state.json.bak` 与 `backups_state/` 状态快照、`auth.json.bak`（含凭据，已脱敏）、第三方包内 `port_uv.h.bak`。

## 八、探测未命中清单（如实记录，非猜测）

- 仓库 4 配置目录内：`*bak*` 文件 —— 未命中（目标实为用户主目录）。
- 仓库 `.codex/rules/` —— 不存在（NO_RULES_DIR）。
- `C:/Users/caocaobi` 与仓库内精确名 `.chrome-debug-profile` —— 未命中（命中替代品见第六节）。
- `D:/Project-repo/otakuroom` 及其 `config.example.toml` / `src` / `otakuroom_audit/cli.py` —— 全部不存在（default.rules 第1行失效依据）。
- PID 46360 进程 —— 不存在（default.rules 第2行失效依据）。
- 仓库内 `*.tmp` / `*.old` / `~$` —— 深度5内未命中。
- 一次性笔误说明：`wc -l` 首次将 `.codex/AGENTS.md.bak_20260815_215242` 误写为 `.codex/AGENTS.md.bak-20260815_...`（连字符），报 "No such file or directory"；随后 `ls -lab AGENTS.md.bak*` 与 `find -iname "*20260815*"` 精确复核确认真实文件名为 `bak_20260815_215242` 且存在（41 行），diff 结论不受影响。

---
*本报告为只读审计产物，未对任何被盘点文件做修改或删除。所有结论均附绝对路径与实测命令输出出处。*

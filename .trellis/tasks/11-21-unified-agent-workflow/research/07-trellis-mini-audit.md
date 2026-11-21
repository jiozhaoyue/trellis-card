# 全机 Trellis → mini-trellis 迁移审计（第零波探查）

> 探查时间：2026-11-21　模式：只读　范围：当前仓 + D:/Repo + C:/Users/caocaobi 全局
> 说明：本文件为残留清单数据源，不含任何处置动作；清理由后续阶段执行。所有数字为实测。

---

## 一、当前仓形态判定：完整 Trellis（未迁移，工具宿主/测试样本）

实测证据：

- `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\workflow.md:1` 标题 `# Development Workflow`，`D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\workflow.md:15` 为 `## Trellis System`，第 22、46、59 行仍以 `python ./.trellis/scripts/<脚本>` 形式调用。
- `.trellis\scripts\` 清单（实测齐全，未删）：`task.py`（31751 B）、`add_session.py`（57453 B）、`get_context.py`、`get_developer.py`、`init_developer.py`、`__init__.py`、`common\`、`hooks\`。
- `.trellis\.version` = `0.6.16`；`.trellis\` 下有 `workflow.md`（39316 B）、`.template-hashes.json`、`agents\`、`spec\`、`tasks\`、`workspace\`、`config.yaml`、`workspace\`。
- 对照已迁移试点仓 `D:\Repo\Github-repo\Pubilc\MNPDB-website\.trellis\`：**无** `workflow.md`、**无** `task.py`、**无** `.version`，但保留 `scripts\`（`__init__.py`/`add_session.py`/`common`/`get_context.py`/`get_developer.py`/`hooks`/`init_developer.py`）、`spec\`、`tasks\`、`research\`、`workspace\`、`agents\`、`config.yaml`、`tmp\`。

判定：迁移语义 = 删除工作流核心（`task.py` + `workflow.md` + `.version`），保留知识层（`spec`/`research`/`workspace`/`tasks` 等）。当前仓 `trellis-card` 属**完整 Trellis**，与 `HANDOFF.md` "本仓未迁移，保留 Trellis 作为测试样本" 的记录一致。

（推断，非事实）当前仓是迁移工具与观察器宿主仓，主人"全部 trellis 转 mini"的要求与此仓"刻意保留"存在张力，需主代理/主人决策是否纳入清理。

---

## 二、mini-trellis 真源位置

实测（均为绝对路径）：

- **npm 全局包**：`mini-trellis@0.3.2`，安装根 `C:\nvm4w\nodejs\node_modules\mini-trellis\`（含 `bin\mini-trellis.js` 53 B → `import("../dist/cli/index.js")`、`dist\`、`README.md`、`LICENSE`、`COPYRIGHT`）；bin shim 为 `C:\nvm4w\nodejs\mini-trellis` / `mini-trellis.cmd` / `mini-trellis.ps1`，入口指向 `node_modules\mini-trellis\bin\mini-trellis.js`。
- `npm ls -g --depth=0` 输出仅 `├── mini-trellis@0.3.2`（无其他 trellis 包）。
- 上游来源（README 内）：`https://www.npmjs.com/package/mini-trellis`；README 自述 "One-Command Migration from Trellis"，AGPL-3.0。
- 迁移引擎实现（本项目侧，非上游）：`D:\Repo\Github-repo\Pubilc\trellis-card\trellis-card-flutter\core\src\migrate\`（`command.rs` 负责定位并调用 mini-trellis / trellis / git）；CLI `cli\src\main.rs` (`tcard migrate ...`)；MCP `mcp\src\main.rs` (`tcard_migrate_*`)。
- 版本对照实测：mini-trellis `0.3.2`；旧包 `@mindfoldhq/trellis` `0.6.9`。

---

## 三、迁移脉络（git log --oneline -15，实测）

```
62196b1 docs: 记录全量迁移结果与批量操作规则     <- 迁移收官提交
3109c51 docs: 记录第一批迁移放量结果
cfba555 docs: 记录 bar-qd 迁移回归结果
3e13ba5 docs: 修正交接文档中的归档任务路径
d9ba188 feat: 接入 Trellis 到 mini-trellis 安全迁移与双仓试点
32018ec feat: 界面精修与全量文案统一
d67bcfe feat: 全机 .trellis 扫描与 UI 全面修复
eb85669 chore: bump 0.2.6
4a4b85b ci: release 增加 rpm 产物
4e24d42 feat: 支持 Trellis 0.7 规范路径与工作流变体 (v0.2.5)
```

`git show --stat 62196b1`：仅改 `trellis-card-flutter/HANDOFF.md`（+17 -3）。其正文载明：**2026-11-03 全量迁移完成，D:/Repo 下 41 个非镜像 Trellis 项目全部迁移并 verify 通过（0 partial / 0 failed）；23 个已推送，6 个无 origin 已提交未推送，8 个无 .git 仅迁移，4 个远端已不存在。**

---

## 四、10-23-machine-wide-trellis-observer 任务树产出

路径：`D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\tasks\10-23-machine-wide-trellis-observer\`

实测内容清单（仅此 4 文件，**无** `research\` 子目录）：
- `prd.md` — 需求全集/子任务地图/跨子任务验收/约束/风险；目标为"全机 Trellis 操作台"（发现全机 .trellis、任务生命周期、规范模板、会话时间线、记忆提炼、远程只读）。
- `task.json` — `id=machine-wide-trellis-observer`，`status=planning`，`priority=P1`，`createdAt=2026-10-23`，`children` 含 12 个子任务（machine-wide-scan / trellis-insight-memory / global-memory-system / trellis-templates / trellis-tre operator / planning-artifacts-editor / spec-asset-manager / machine-search-health / session-timeline / remote-observer / dependency-graph / agent-integrations）。
- `implement.jsonl`、`check.jsonl` — 空种子清单。

同级 10-23-* 任务目录共 14 个（均含 trellis 字样或以 ott 命名）：`10-23-agent-integrations`、`10-23-dependency-graph`、`10-23-global-memory-system`、`10-23-machine-search-health`、`10-23-machine-wide-scan`（含 research/）、`10-23-machine-wide-trellis-observer`、`10-23-planning-artifacts-editor`、`10-23-remote-observer`、`10-23-session-timeline`、`10-23-spec-asset-manager`、`10-23-trellis-insight-memory`（含 research/）、`10-23-trellis-operator`、`10-23-trellis-templates`；另有 `11-21-machine-harness-scan`。

判定：该任务树停留在**规划态（planning）**，产出以 PRD 需求全集为主，未落地实现文件；属于 trellis 时代命名资产。

---

## 五、全局探测实测结果

### 5.1 D:/Repo 仓库 .trellis 存在性（深度1，已分片实测）

- `D:\Repo\Github-repo\Pubilc\` 18 仓中 13 仓有 `.trellis`：ALL-SUB-HUB、Dark-viewer、Display-preset、EAappEmulater、Fantiadl、Hanime1-improve、Linuxdo-fav、MNPDB-website、Venera-Next、bar-qd、env-sync、southplus-script、trellis-card。（无 .trellis：Bettbox、Notepad--、PixivALL、danbooru-Scraper）
- `D:\Repo\Github-repo\Private\` 9 仓中 4 仓有 `.trellis`：BingRewards、Github-star、GithubRegister、bilibili-manager。
- 仅有 `trellis-card\.trellis\.version`（0.6.16）；其余仓库 `.trellis` 无 `.version` 文件（已迁移特征）。
- 全域 `D:\Repo` 下 `.trellis` 目录总数（排除 node_modules，深度5）：**61 个**（含 D:/Repo/ADB-repo、D:/Repo/Agent-repo/PI、D:/Repo/Azure-repo 等非 GitHub-repo 区）。

### 5.2 C:/Users/caocaobi 下 trellis 相关（实测）

- `C:\Users\caocaobi\.trellis\` — 仅 `channels\`，共 19 个文件；含 3 个通道项目：`D--Repo-Github-repo-Pubilc-Dark-viewer`、`D--Repo-Tavern-repo-My-repo-ST-zip-converter`、`D--Repo-Tavern-repo-Myfork-ST-Delegation-of-authority`；文件类型 `.bucket`/`.seq`/`events.jsonl`/`*.log`/`*.reservation`/`*.session-id`/`*.inbox-cursor`/`*.thread-id`。属旧 trellis channel 运行时数据。
- `C:\Users\caocaobi\.agent-tools\trellis-presets` — trellis 预设目录。
- `C:\Users\caocaobi\.ai-control\TASK-trellis-track-w.md` — trellis 任务文档。
- **npm 全局包并存（关键残留）**：`npm ls -g --depth=0` → `mini-trellis@0.3.2`（唯一列出项），但 `C:\Users\caocaobi\AppData\Roaming\npm\node_modules\@mindfoldhq\trellis\`（v0.6.9，含 bin/trellis.js、dist/ 全套）仍物理存在，且 bin shim `C:\Users\caocaobi\AppData\Roaming\npm\trellis` / `trellis.cmd` / `trellis.ps1` 仍指向 `@mindfoldhq\trellis\bin\trellis.js`。
- `pip list` 无 trellis 相关包（grep 无输出）。

### 5.3 旧 trellis 技能/命令残留（D:/Repo 全域，排除 node_modules，深度6，实测计数）

- 旧 trellis 工具目录（`trellis` 或 `trellis-*` 命名）：**2709 个**；其中 `*/commands/trellis` = **74 个**。
- 典型分布：`.agent\skills\trellis-*`（before-dev/brainstorm/break-loop/channel/check/meta/session-insight/spec-bootstrap/update-spec）、`.codebuddy\commands\trellis`、`.codebuddy\skills\trellis-*`、`.cursor\skills\trellis-*`、`.zcode\commands\trellis`、`.zcode\skills\trellis-*`、`.claude\skills\trellis-*`。
- 实例路径：`D:\Repo\Azure-repo\.agent\skills\trellis-before-dev`、`D:\Repo\Agent-repo\PI\.codebuddy\commands\trellis`、`D:\Repo\ADB-repo\devices\pd5011\.zcode\skills\trellis-channel`、`D:\Repo\Tavern-repo\My-repo\ST-BgLoader\.agent\skills\trellis-check`。
- mini-trellis 版目录：`mini-trellis*` 共 **321 个**（如 `D:\Repo\Azure-repo\.agents\skills\mini-trellis-remember`、`D:\Repo\ADB-repo\.claude\commands\mini-trellis`）。
- **对比**：旧 2709 ≫ 新 321，且 74 个 `commands/trellis` 仍在 —— 技能/命令层的 trellis 残留量远大于已迁移量。

### 5.4 MCP / harness 配置残留

- `C:\Users\caocaobi\.claude.json` 命中 trellis 字样（仅列键名，**未打印任何值/凭据**）：MCP 类 `tengu_hazel_trellis`、`tengu_orchid_trellis`、`tengu_slate_trellis`、`tengu_sorrel_trellis`、`tengu_sorrel_trellis_lintel`、`tengu_sorrel_trellis_newel`、`tengu_sorrel_trellis_tenon`；技能类 `trellis-before-dev`、`trellis-brainstorm`、`trellis-break-loop`、`trellis-check`、`trellis-meta`、`trellis-session-insight`、`trellis-spec-bootstrap`、`trellis-update-spec`；另有 `mini-trellis-update-spec`。

---

## 六、残留清单表（路径 + 类型 + 建议处置）

| # | 路径（绝对路径） | 类型 | 实测状态 | 建议处置 |
|---|---|---|---|---|
| 1 | `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\`（含 workflow.md/task.py/scripts/.version=0.6.16） | 完整 Trellis 宿主仓 | 未迁移 | **保留**（HANDOFF 明确为迁移工具/测试样本；但"全部转 mini"要求下需主人裁决是否例外） |
| 2 | `C:\Users\caocaobi\AppData\Roaming\npm\node_modules\@mindfoldhq\trellis\`（v0.6.9） | npm 全局旧包 | 物理残留，npm ls 已不列出 | **删除/卸载** |
| 3 | `C:\Users\caocaobi\AppData\Roaming\npm\trellis`、`trellis.cmd`、`trellis.ps1` | bin shim | 仍指向旧包 | **删除**（随 #2） |
| 4 | `C:\Users\caocaobi\.trellis\channels\`（19 文件 / 3 通道） | 旧 channel 运行时数据 | 残留 | **归档**（含会话日志，先备份再删） |
| 5 | `C:\Users\caocaobi\.agent-tools\trellis-presets` | trellis 预设 | 残留 | **归档或删除** |
| 6 | `C:\Users\caocaobi\.ai-control\TASK-trellis-track-w.md` | trellis 任务文档 | 残留 | **归档** |
| 7 | `D:\Repo` 全域 2709 个 `trellis`/`trellis-*` 工具目录（含 74 个 `commands/trellis`；见 §5.3 实例） | 旧技能/命令（多 harness） | 大面积残留；mini 版仅 321 个 | **批量转 mini-trellis 或删除**（残留主体，工作量最大） |
| 8 | `C:\Users\caocaobi\.claude.json` 中 `tengu_*_trellis` MCP 键 + `trellis-*` 技能键 | harness 配置引用 | 残留（键名见 §5.4，值未读未泄露） | **清理/迁移引用**（改指向 mini-trellis） |
| 9 | `D:\Repo\Github-repo\Pubilc\trellis-card\.trellis\tasks\10-23-*\`（14 个 trellis 时代任务目录，含 observer 树） | 任务资产（planning 态） | 停留规划态，PRD 产物 | **随 #1 保留则不动；若全仓清理则归档** |
| 10 | `D:\Repo` 全域 61 个 `.trellis\` 仓（GitHub-repo 外仍有，如 `D:\Repo\ADB-repo\.trellis`、`D:\Repo\Agent-repo\PI\.trellis`、`D:\Repo\Azure-repo\.trellis`） | 项目知识层目录 | HANDOFF 称 41 仓已迁移；实测全域仍有 61 个 .trellis | **逐个核验**：已迁移的保留知识层；未迁移的按官方 migrate 转换（不直接删） |

---

## 七、迁移完成度结论

**判定：数据层已宣告完成，但工具/技能/配置层大面积未完成，整体为"部分完成 + 新旧并存"。**

事实层：
1. HANDOFF 与 git 记录显示 2026-11-03 数据层全量迁移 41 仓 verify 通过；试点仓实测确已删除 `task.py`/`workflow.md`、保留知识层，迁移形态属实。
2. 但全局仍存在：旧 npm 包 `@mindfoldhq/trellis@0.6.9`+bin shim（#2/#3）、用户态 channel 数据（#4）、2709 个旧 trellis 技能/命令目录与 74 个 `commands/trellis`（#7）、`.claude.json` 中 trellis MCP/技能键（#8）、61 个 `.trellis` 目录（#10）。
3. 当前仓 `trellis-card` 明确未迁移（#1），是刻意的宿主/样本例外。
4. 新 mini-trellis 仅 321 个技能目录，远少于旧 2709 个 —— 技能层迁移覆盖不足。

推断层（标注）：主人"全部 trellis 转 mini-trellis，清除仍残留的 trellis 工具"的要求，在数据层已基本满足，但在**工具层/技能层/全局配置层远未完成**；残留主体是 §6 #7（2709 项）与 #2/#3（npm 旧包）。建议主代理优先处理 #2/#3/#4/#5/#6（单点、低风险）、再规划 #7（批量、需按 harness 分批）、#8（配置引用需脱敏谨慎改）、#10（需逐仓核验）、#1/#9（需主人裁决是否作为例外保留）。

---

## 八、覆盖边界与未决

- 探测深度：D:/Repo 工具目录深度≤6、.trellis 深度≤5；C:/Users/caocaobi 相关目录深度≤4；更深子树未穷尽（可能低估 #7 数量）。
- 未读任何 skill/config 的具体值（避免泄露 token/凭据）；仅统计键名/路径/计数。
- `D:\Repo\Github-repo\` 之外（如 `D:\Repo\Tavern-repo`、`D:\Repo\Azure-repo`）仅做了 trellis 命名目录探测 #7，未做逐仓 .version 核验。
- 未执行任何删除/修改；上述均为只读实测 + 建议，清理待后续阶段。

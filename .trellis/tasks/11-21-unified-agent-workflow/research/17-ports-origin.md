# 17 — 本地代理端口 8317 / 15721 真源身份侦察报告

> 探查时间：2026-11-21　探查者：端口真源侦察员（只读）
> 硬约束实测：单条前台命令均 ≤10 秒；引用盘点两条 grep 因目录树过大被 harness 自动转后台（ID `exec_3b8c277e…`、`exec_619bd8f0…`），均已读回结果，未前台死等；全程未修改/删除任何被盘点文件，唯一写入为本报告自身。
> 脱敏声明：下文所有 API key / token / password 均只记录键名或前缀，形如 `oc_sk_ffa26117f231_****`（前 8 字符 + 已脱敏），未记录任何完整值。

---

## 零、结论先行（TL;DR）

| 端口 | 监听 PID / 进程 | 真源身份 | 铁证出处 |
| :--- | :--- | :--- | :--- |
| `127.0.0.1:8317` | 20892 / `C:\Program Files\Docker\Docker\resources\com.docker.backend.exe` | **Docker 容器 `omc-cpa-v8`，镜像 `eceasy/cli-proxy-api:v8.0.76`（CLIProxyAPI）**，映射 `127.0.0.1:8317->8317/tcp` | `docker ps -a`；`D:\Docker\oh-my-cpa\cpa\config\config.yaml:39-40`（`host: "0.0.0.0"` / `port: 8317`） |
| `127.0.0.1:15721` | 3948 / `C:\Users\caocaobi\AppData\Local\Programs\CC Switch\cc-switch.exe` | **CC Switch 内置本地代理（enableLocalProxy）** | `C:\Users\caocaobi\.cc-switch\cc-switch.db` 表 `proxy_config`：`listen_address=127.0.0.1`、`listen_port=15721`（claude/codex/gemini/grokbuild 四行） |

- 8317 不是 cc-switch，也不是 opencodego 本地服务，而是 **CLIProxyAPI 这个多协议 API 网关**（跑在 Docker 容器里）。
- 15721 就是 **cc-switch 自己**，即主人已知的「cc-switch 提供本地代理」得到磁盘与数据库双重印证。
- 两者都在监听（非「当前无监听」分支）。

---

## 一、端口 → PID → 进程（netstat / tasklist / Get-Process 三条实测）

### 1.1 命令与原始输出

命令：`netstat -ano | findstr ":8317"`（≤10s）
关键输出：
```
TCP    127.0.0.1:8317    0.0.0.0:0        LISTENING    20892
TCP    127.0.0.1:8317    127.0.0.1:57074  ESTABLISHED  20892
... （另有 58669/58700/61705/62605-62613/62624/63458 等多条 ESTABLISHED，服务端均为 20892）
TCP    127.0.0.1:57074   127.0.0.1:8317   ESTABLISHED  56288
TCP    127.0.0.1:58669   127.0.0.1:8317   ESTABLISHED  2768
TCP    127.0.0.1:58700   127.0.0.1:8317   ESTABLISHED  26396
TCP    127.0.0.1:62624   127.0.0.1:8317   ESTABLISHED  1392
```

命令：`netstat -ano | findstr ":15721"`（≤10s）
关键输出：
```
TCP    127.0.0.1:15721   0.0.0.0:0        LISTENING    3948
```

> 注：首次 `tasklist /FI "PID eq …"` 在 Git Bash 下因路径转换报 `无效参数/选项 - 'C:/Program Files/Git/FI'`；用 `MSYS_NO_PATHCONV=1 tasklist /FI "PID eq …" /FO LIST` 重跑成功，并与 `Get-Process` 交叉验证一致。

### 1.2 进程身份

| 端口 | PID | ProcessName（Get-Process） | 可执行路径（Get-Process.Path） | tasklist 交叉验证 |
| :--- | :--- | :--- | :--- | :--- |
| 8317 | 20892 | `com.docker.backend` | `C:\Program Files\Docker\Docker\resources\com.docker.backend.exe` | `com.docker.backend.exe`, PID 20892, Console |
| 15721 | 3948 | `cc-switch` | `C:\Users\caocaobi\AppData\Local\Programs\CC Switch\cc-switch.exe` | `cc-switch.exe`, PID 3948, Console |

命令：`powershell -NoProfile -Command "Get-Process -Id 20892,3948 -ErrorAction SilentlyContinue | Select-Object Id,ProcessName,Path | Format-List"`

### 1.3 8317 的客户端是谁

命令：`powershell -NoProfile -Command "Get-Process -Id 56288,2768,26396,1392 -ErrorAction SilentlyContinue | Select-Object Id,ProcessName,Path | Format-List"`
```
Id 1392  ProcessName ZCode  Path C:\Program Files\ZCode\ZCode.exe
Id 2768  ProcessName ZCode  Path C:\Program Files\ZCode\ZCode.exe
Id 26396 ProcessName ZCode  Path C:\Program Files\ZCode\ZCode.exe
Id 56288 ProcessName ZCode  Path C:\Program Files\ZCode\ZCode.exe
```
即连到 8317 的活跃客户端全部是 **ZCode 宿主进程本身**（猫猫当前运行环境），与 `~/.zcode/v2/provider_config.json` 的 baseUrl 指向 8317 完全自洽。

---

## 二、8317 真源：Docker 容器里的 CLIProxyAPI

### 2.1 端口映射铁证

命令：`docker ps -a --format "table {{.ID}}|{{.Names}}|{{.Image}}|{{.Status}}|{{.Ports}}"`（≤10s）
关键行：
```
d0cac0c43866|omc-cpa-v8|eceasy/cli-proxy-api:v8.0.76|Up 21 hours (healthy)|127.0.0.1:8317->8317/tcp
```
- 容器名 `omc-cpa-v8`，镜像 `eceasy/cli-proxy-api:v8.0.76`，状态 Up 21 hours (healthy)。
- 端口 `127.0.0.1:8317->8317/tcp` 解释了为什么宿主 netstat 看到的是 `com.docker.backend.exe` 持有监听。
- 旁证：还有一个已退出的同类容器 `4298ad1b0e11|cpamp-cli-proxy-api-1|eceasy/cli-proxy-api:latest|Exited…|0.0.0.0:8317->8317/tcp`，即 8317 曾被 CLIProxyAPI 的另一实例占用，进一步坐实该端口专用于 CLIProxyAPI。

### 2.2 容器配置挂载点

命令：`docker inspect d0cac0c43866 --format '{{json .Mounts}}'`
```
Source: D:\Docker\oh-my-cpa\cpa\config\config.yaml  → /CLIProxyAPI/config.yaml (rw)
Source: D:\Docker\oh-my-cpa\cpa\logs                → /CLIProxyAPI/logs (rw)
Source: D:\Docker\oh-my-cpa\cpa\plugins             → /CLIProxyAPI/plugins (rw)
Source: D:\Docker\oh-my-cpa\cpa\auths               → /root/.cli-proxy-api (rw)
网络：omc-net
```
命令（环境变量键名，仅键名）：`docker inspect d0cac0c43866 --format '{{range .Config.Env}}{{println .}}{{end}}' | grep -oE '^[A-Za-z_][A-Za-z0-9_]*='`
```
MANAGEMENT_PASSWORD=   （值未读取/未记录）
PATH=
TZ=
```

### 2.3 绑定端口的配置行（脱敏）

命令：`grep -nEi "port|host|…" "D:/Docker/oh-my-cpa/cpa/config/config.yaml" | sed …脱敏`
```
39:    host: "0.0.0.0"
40:    port: 8317
```
这是「配置声明 8317」的直证，与 docker 映射、`netstat` 三者互证。

### 2.4 与 opencodego 的关系（关键）

同一配置文件 `D:\Docker\oh-my-cpa\cpa\config\config.yaml:4-25` 启用了一个官方插件：
```
store:
  id: opencode-go-pool
  name: OpenCode Go Pool
  description: Quota-aware cross-protocol account pooling and failover for OpenCode Go subscriptions.
  author: hrz6976
  version: 0.2.0
  repository: https://github.com/hrz6976/cpa-plugin-opencode-go-pool
  homepage:  https://github.com/hrz6976/cpa-plugin-opencode-go-pool
  source-url: https://raw.githubusercontent.com/router-for-me/CLIProxyAPI-Plugins-Store/main/registry.json
  enabled: true
```
关系结论（有据）：8317 的 CLIProxyAPI 通过名为 `opencode-go-pool` 的插件，对「OpenCode Go 订阅」做跨协议额度池化与故障转移。即 **opencodego（OpenCode Go，`opencode.json` 里 `baseURL=https://opencode.ai/zen/go/v1` 的订阅）是 8317 网关的上游账号来源之一，而不是 8317 服务本身**。这与 zcode 把 baseUrl 指向 8317 的用途一致：zcode/workbuddy 不直接连 opencodego 官方端点，而是连本地网关，由网关池化多个订阅/渠道后统一出口。

---

## 三、15721 真源：CC Switch 内置本地代理

### 3.1 配置铁证（SQLite，只读）

命令：`python -I` 以 `mode=ro` 打开 `C:\Users\caocaobi\.cc-switch\cc-switch.db`，查 `proxy_config` 表结构与数据（仅取非敏感列）：
```
COLS（键名）: app_type, proxy_enabled, listen_address, listen_port, enabled, …（其余为超时/熔断等）
ROW: ('claude',    1, '127.0.0.1', 15721, 1)
ROW: ('codex',     1, '127.0.0.1', 15721, 1)
ROW: ('gemini',    1, '127.0.0.1', 15721, 0)
ROW: ('grokbuild', 1, '127.0.0.1', 15721, 0)
```
- 四条按 app_type 的代理配置，`listen_address` 全为 `127.0.0.1`、`listen_port` 全为 **15721**，`proxy_enabled=1`；`enabled=1` 的是 claude/codex，gemini/grokbuild 为 0。
- 表结构中不存在 key/token 之类需读取的列被导出；猫猫只取了 `app_type/proxy_enabled/listen_address/listen_port/enabled`。

命令：`python -I` 查 `sqlite_master`：`MATCH_TABLES: ['provider_endpoints','provider_health','providers','proxy_config','proxy_live_backup','proxy_request_logs','settings']`——可见 cc-switch 的 provider / 代理 / 请求日志体系。

### 3.2 设置文件旁证

`C:\Users\caocaobi\.cc-switch\settings.json`（read via python -I，已脱敏）：
- `enableLocalProxy: true`（开启本地代理）
- `proxyConfirmed: true`、`usageConfirmed: true`
- `codexConfigDir: "\\\\?\\C:\\Users\\caocaobi\\.codex"`（直接管理 `.codex` 配置目录）
- `currentProviderCodex: "13759eb2-8449-47d4-bacc-998f98f8c19f"`、`currentProviderClaude/Gemini/ClaudeDesktop` 均为 provider UUID（只读结构，不读 key）
- `visibleApps` 覆盖 claude/codex/gemini/grokbuild/opencode/workbuddy/agy/copilot/pi 等 17 种 harness（说明 cc-switch 是统一切换中枢）
- `whatsNewSeenVersion: "4.0.37"`、`language: "zh"`

`settings.json` 内无明文 15721（端口存于 db），与 3.1 一致。

### 3.3 与 `.codex/config.toml` 的关系

命令：`grep -nE "8317|15721" "C:/Users/caocaobi/.codex/config.toml"`
```
4:openai_base_url = "http://127.0.0.1:15721/v1"
8:base_url = "http://127.0.0.1:15721/v1"
```
既有报告 `04-codex-opencode.md:55-56` 亦记录：`[model_providers.custom]` 走 15721、`experimental_bearer_token = "PROXY_MANAGED"`（占位符，鉴权由本地代理托管）。即 Codex 把 API 流量交给 cc-switch 的 15721 代理，由后者按 provider 切换上游，这与 cc-switch `settings.json:31 preserveCodexOfficialAuthOnSwitch`、`:32 codexQuotaProtection` 的语义一致。

---

## 四、引用两端口的配置文件清单（grep 各 harness 配置目录）

命令：`grep -rlnE "127\.0\.0\.1:(8317|15721)|localhost:(8317|15721)" <多个配置目录>`（超时后分两片重跑，结果已读回）。按「配置类」与「运行产物类」归类：

### 4.1 引用 8317 的配置类文件（核心引用方）
- `C:\Users\caocaobi\.zcode\v2\provider_config.json`（`:20 "baseUrl": "http://127.0.0.1:8317"`）—— ZCode 宿主的主 provider 指向
- `C:\Users\caocaobi\.workbuddy\models.json`（`:6 "url": "http://127.0.0.1:8317/v1"`）—— WorkBuddy 模型指向

### 4.2 引用 15721 的配置类文件（核心引用方）
- `C:\Users\caocaobi\.codex\config.toml`（`:4` `:8` = `http://127.0.0.1:15721/v1`）—— Codex 主配置
- `C:\Users\caocaobi\.codex\backups\codex-plus-live-1781771387025\config.toml`
- `C:\Users\caocaobi\.codex\backups\codex-plus-live-1781850313048\config.toml`
- `C:\Users\caocaobi\.codex\backups_state\provider-sync\*\config.toml`（多个 2026-07~10 的同步快照）
- `C:\Users\caocaobi\.cc-switch\cc-switch.db`（TABLE `proxy_config`，非文本但为 15721 绑定真源，见三）

### 4.3 运行产物/日志类（命中但非「主动配置」）
- `.codex\AGENTS.md` 及多个 `.bak*`（规则文本里出现端口号，属说明/历史备份）
- `.zcode\cli\agents\…\task.output`、`output.txt`、`artifacts\…`、`log\zcode-2026-11-2*.jsonl`、`rollout\…`（本会话及历史会话的 agent 输出）
- `.workbuddy\logs\…`、`audit-log\2026-11-17.jsonl`、`traces\*\…`、`projects\d-Repo-Temp-repo\…`、`storage\…\wb-product-config.json`（WorkBuddy 运行日志/轨迹/项目缓存）
- `.codex\.sandbox\sandbox.2026-08-28.log`（sandbox 日志）

> 说明：4.1、4.2 是「配置真源」，4.3 仅为包含该字符串的日志/会话产物，不构成独立配置。

---

## 五、provider / 渠道结构（只看结构不读值）

### 5.1 CLIProxyAPI（8317）

配置 `D:\Docker\oh-my-cpa\cpa\config\config.yaml`：
- 顶层启用官方插件 `opencode-go-pool`（见 2.4），另有 `credentials.concurrency`、`routing.cooldown`、`oauth.auth-dir=/root/.cli-proxy-api` 等结构。
- `api-keys:` 分协议分桶：`gemini: []`（空）、`codex:`（含一项 `name: codex-1`，`base-url: https://api.sevenai.moe`，`models: [{name: gpt-6.1-sol, alias: sevenai/GPT-6.1 Sol}]`）、`claude: []`（空）。
- `openai-compatibility:` 是一组上游渠道（只列结构/渠道名与 base-url，key 已脱敏），例如：
  - `name: "Linuxdo-胖猫"` → `base-url: https://xn--wnup5g6so4wn.de5.net/v1`，含 `proxy-url: http://host.docker.internal:10808`
  - `name: "Linuxdo-月城公益站"` → `https://ai.52ccl.cn/v1`
  - `name: "Linuxdo-小鸡毛降智"` → `https://api-bj.ark2.cn/v1`（模型 gpt-5.5 / gpt-5.6-luna / gpt-5.6-sol / gpt-6-* 等）
  - `name: "Pay-Commandcode"` → `https://api.commandcode.ai/provider/v1`
  - `name: "gemini 公益站"` / `name: "linuxdo-gemini 公益站"` → `https://ai.loveyy.qzz.io/v1`
  - `name: "linuxdo-烁elysia"` → `https://elysia.h-e.top/v1`
  - `name: "linuxdo-pavv-glm"` / `name: "linuxdo-pavv(特价)"` → `https://pavv.me/v1`
  - `name: "Linuxdo-hongshi"` → `https://api.hongshi.cc.cd/v1`
  - `name: "Linuxdo-鸭鸭codex"` → `https://api.fangzong.ccwu.cc/v1`
  - `name: "Linuxdo-魔方"` → `https://www.mofas.one/v1`
  - `name: "Linuxdo-千刀"` → `https://api.zzzcoding.org/v1`
  - `name: "自费-Zcode"` → `http://127.0.0.1:8080/v1`（模型 glm-5.3 / glm-5.3-flash）
- 结构层面：一个 CLIProxyAPI 实例按协议（gemini/codex/claude/openai-compatibility）分桶，每桶可挂多个上游账号/渠道，配合 `opencode-go-pool` 做配额感知与故障转移；model 层用 `name` + `alias` 映射。密钥均配置在 `auths/`（挂载到 `/root/.cli-proxy-api`），猫猫未读取内容。

### 5.2 CC Switch（15721）

- 配置真源在 `C:\Users\caocaobi\.cc-switch\cc-switch.db`，表体系：`providers`（渠道）、`provider_endpoints`、`provider_health`、`proxy_config`（app_type 级代理开关/监听端口）、`proxy_live_backup`、`proxy_request_logs`、`settings`。
- `settings.json` 以 UUID 记录各 app 当前 provider（如 `currentProviderCodex` 等），并管理 `.codex` 目录；`visibleApps` 列出其可接管的 17 种 harness。
- 结构层面：cc-switch 是「多 provider/订阅切换中枢 + 本地代理」，按 app_type（claude/codex/gemini/grokbuild…）在 `proxy_config` 里开关代理并统一监听 15721；Codex 的 `base_url=127.0.0.1:15721` + bearer=`PROXY_MANAGED` 就是这套结构的消费端。

### 5.3 二者与 opencodego 的关系小结

```
ZCode(provider_config.json) ─┐
WorkBuddy(models.json)      ─┼─→ 127.0.0.1:8317 = CLIProxyAPI 容器(omc-cpa-v8)
（各 harness）               │        └─ 插件 opencode-go-pool 池化 OpenCode Go 订阅额度
                             │        └─ 上游: sevenai / 各 Linuxdo 公益站 / commandcode / 自费-Zcode(8080) …
Codex(config.toml) ──────────┴─→ 127.0.0.1:15721 = CC Switch 本地代理
                                      └─ 按 claude/codex/gemini/grokbuild 切换 provider，管理 .codex
```
两个代理彼此独立（不同进程、不同端口、不同配置体系），共同点是都被本机 CLI 当作出网网关，用于屏蔽/池化上游订阅的复杂性。

---

## 六、探测不中与未覆盖范围（gaps）

- `cc-switch.log` 中 `grep 15721` 无输出：主日志不含明文端口，端口证据取自 `cc-switch.db`（已补足），但**未逐条解读日志中的请求路由细节**。
- CLIProxyAPI 容器环境变量仅取键名（`MANAGEMENT_PASSWORD/PATH/TZ`），**未读取任何值**；`auths/` 内的账号凭证文件亦未读取。
- `openai-compatibility` 各渠道的 `api-key` / `proxy-url` 中的凭证只是脱敏呈现（按硬约束不读值），渠道名与 base-url 为结构需要才记录。
- `docker ps` 显示 `omc-updater`（同镜像 v0.4.6）等在跑，但**未展开其与 `omc-cpa-v8` 的更新联动机制**；`opencode2api`（18080/18081）为另一独立服务，非本任务两端口，未深入。
- 已退出容器 `cpamp-cli-proxy-api-1`（曾占 8317）未探查其遗留配置，仅作为端口用途旁证。
- 引用盘点为字符串匹配；`.zcode/v2/provider_config.json` 与 `.workbuddy/models.json` 之外，未逐个打开所有日志类命中文件正文（量太大且与「配置真源」无关）。

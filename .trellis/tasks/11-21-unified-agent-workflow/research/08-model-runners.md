# 08 - 模型运行器探查报告（第零波 / 只读）

> 探查时间：2026-11-21　范围：D:\Repo\Github-repo\Pubilc\trellis-card（只读仓库）+ 当前用户 C:\Users\caocaobi 环境
> 说明：所有 API key / token / 凭证文件仅记录"存在"，未读取内容、未写入任何值。单条命令均 ≤10 秒。

---

## 一、本地模型运行器清单

结论：**未发现任何专用本地模型运行器**（Ollama / LM Studio / llama.cpp / ComfyUI / text-generation-webui / GPT4All 全部未命中）。

### 1.1 明确未命中（已逐个精确 ls，均为 No such file or directory）

| 探测对象 | 绝对路径 | 结果 |
|---|---|---|
| Ollama 用户目录 | `C:\Users\caocaobi\.ollama\` | NOT_FOUND |
| Ollama 系统安装 | `C:\Program Files\Ollama` | NOT_FOUND |
| Ollama Local 安装 | `C:\Users\caocaobi\AppData\Local\Programs\Ollama`、`C:\Users\caocaobi\AppData\Local\Ollama` | NOT_FOUND |
| LM Studio Roaming | `C:\Users\caocaobi\AppData\Roaming\LM Studio` | NOT_FOUND |
| LM Studio 用户配置 | `C:\Users\caocaobi\.lmstudio` | NOT_FOUND |
| LM Studio 缓存 | `C:\Users\caocaobi\.cache\lm-studio` | NOT_FOUND |
| LM Studio Programs | `C:\Users\caocaobi\AppData\Local\Programs\LM Studio`、`C:\Program Files\LM Studio` | NOT_FOUND |
| llama.cpp | `C:\Users\caocaobi\llama.cpp`、`C:\llama.cpp`、`C:\Users\caocaobi\.cache\llama.cpp` | NOT_FOUND |
| ComfyUI | `C:\Users\caocaobi\AppData\Local\Programs\ComfyUI`、`C:\Users\caocaobi\ComfyUI`、`C:\ComfyUI` | NOT_FOUND |
| text-generation-webui | `C:\Users\caocaobi\text-generation-webui`、`C:\text-generation-webui` | NOT_FOUND |
| 其他缓存 | `C:\Users\caocaobi\.ggml`、`C:\Users\caocaobi\.bigdl`、`C:\Users\caocaobi\.cache\torch`、`C:\Users\caocaobi\.cache\whisper` | NOT_FOUND |

命令入口探测同样全部 NOT_FOUND：`ollama` `llama` `llamafile` `lmstudio` `lm-studio` `codellama` `gpt4all` `phi3` `stable-diffusion` `sd-webui` `comfyui` `automatic1111invoke-ai`。

### 1.2 相关但非专用运行器（发现于 Python 环境）

- Python 解释器：`C:\Users\caocaobi\miniconda3\python`（`command -v python`）；`python3` NOT_FOUND；pip：`C:\Users\caocaobi\miniconda3\Scripts\pip`
- conda 环境：`C:\Users\caocaobi\miniconda3\envs\` 下有 `GPTSoVits`、`py311`
- `pip list` 中与模型相关的包（仅 base 环境，grep 过滤）：
  - `onnxruntime 1.31.1`
  - `rapidocr-onnxruntime 1.2.3`
  - `torch 2.15.0` / `torchaudio 2.11.1` / `torchvision 0.29.2`（有推理框架，但**无** transformers / llama-cpp / vllm / diffusers / gguf）
  - `openai 3.42.1`（云端 SDK）
- `C:\Users\caocaobi\AppData\Local\Programs\Python` 存在（1.6G），含 `Launcher`、`Python310`
- 推断（未验证）：有 torch/onnxruntime 作为本地推理底座，但未装 LLM 本地加载库，无法直接跑本地大模型。**conda env `GPTSoVits` 可能含语音模型相关依赖，未深入验证。**

---

## 二、云端 AI CLI 清单（含版本）

### 2.1 已确认可执行（command -v 命中 + `--version` 实测）

| CLI | 解析路径（Git Bash） | 版本（实测输出） |
|---|---|---|
| `claude` | `/c/Users/caocaobi/.local/bin/claude` | `2.1.329 (Claude Code)` |
| `codex` | `/c/nvm4w/nodejs/codex` | `codex-cli 0.171.0` |
| `grok` | `/c/Users/caocaobi/.grok/bin/grok` | `grok 1.0.13 (5e9a58528b76)` |
| `kimi` | `/c/Users/caocaobi/.kimi-code/bin/kimi` | `0.39.1` |
| `copilot` | `/c/Program Files/Microsoft VS Code/bin/copilot-shim/copilot` | `GitHub Copilot CLI 1.0.80.` |
| `cursor` | `/c/Program Files/cursor/resources/app/bin/cursor` | 未取版本（GUI 启动器） |
| `antigravity` | `/c/nvm4w/nodejs/antigravity` | `Free Antigravity CLI v1.2.0 (Community Edition)` |
| `agy` | `/c/Users/caocaobi/AppData/Local/agy/bin/agy` | `1.5.11` |

### 2.2 CLI 可执行文件与配置目录

- `C:\Users\caocaobi\.local\bin\`：`claude.exe`、`browse.exe`、`magpie-cli.exe`、`magpie-gui.exe`、`magpie.exe`、`specify.exe`、`specify-cn.exe`、`uv.exe`、`uvw.exe`、`uvx.exe`、`python3.11/3.12/14.exe`；另有 `claude.exe.old.*`、`fantiadl.cmd`、`strip_proxy.py`
- `C:\Users\caocaobi\.grok\bin\`：`agent.exe`、`grok.exe`、`grok.exe.old`
- `C:\Users\caocaobi\.kimi-code\bin\`：`kimi.exe`
- `C:\Users\caocaobi\.gemini\bin\`：`agy.exe`（+ .old）、`agy.version.json`
- `C:\Users\caocaobi\.codex\`：配置目录，含 `AGENTS.md`、`auth.json`、`cc-switch-model-catalog.json`、`config.toml`、多个 backup/子目录（凭证文件内容未读）
- `C:\Users\caocaobi\.gemini\`：含 `GEMINI.md`、`settings.json`、`oauth_creds.json`、`google_accounts.json`（敏感，未读）、`antigravity-cli`、`antigravity-acp`、`antigravity-ide`、`antigravity`、`autoagy`、`bin`、`config`、`logs`、`sandbox` 等子目录
  - `C:\Users\caocaobi\.gemini\antigravity-cli\` 含 `bin`、`builtin`、`brain`、`conversations`、`antigravity-oauth-token` 等（token 内容未读）
- 存在 CLI 配置目录但 command -v 未命中：`C:\Users\caocaobi\.qwen\`（仅 `skills` 子目录）、无独立 `gemini` 命令（Gemini 入口由 `agy`/antigravity 系列承担）

### 2.3 command -v 明确未命中（已逐个探测）

`gemini` `qwen` `grok`（已命中，见上表）之外，以下均为 NOT_FOUND：
`zcode` `aider` `goose` `cursor-agent` `kimi`（已命中）之外：`claude-code` `aicli` `openai` `azure` `anthropic` `minimax` `deepseek` `dashscope` `copilot`（已命中）之外：`windsurf` `antigravity-cli` `gemini-cli` `antigravity-acp`。
（注：上表已命中的命令行不在此列。）

---

## 三、PATH / AppData 线索

### 3.1 PATH 中 AI 相关条目（`echo $PATH` 按 `:` 拆分后 grep 过滤，Git Bash 形式）

```
/c/Users/caocaobi/.zcode/preinstalled-tools/production/bin
/usr/local/bin
/c/nvm4w/nodejs
/c/Program Files/cursor/resources/app/bin
/c/Users/caocaobi/.kimi-code/bin
/c/Users/caocaobi/.grok/bin
/c/Users/caocaobi/AppData/Local/Programs/OpenAI/Codex/bin
/c/Users/caocaobi/.local/bin
/c/Users/caocaobi/AppData/Local/nvm
/c/Users/caocaobi/.claude/bin
/c/Program Files/ZCode/resources/tools/ripgrep
/c/Program Files/ZCode/resources/tools/ugrep
```

### 3.2 zcode / ZCode 工具链

- `C:\Users\caocaobi\.zcode\preinstalled-tools\production\bin\`：`pandoc.exe`、`pdfimages.exe`、`pdfinfo.exe`、`pdftoppm.exe`、`pdftotext.exe`、`qpdf.exe`、`zcode-python.exe`、`zcode-soffice.exe`（均带 `.shim`）
- `C:\Users\caocaobi\.claude\bin\`：`codeagent-wrapper.exe`
- `C:\Users\caocaobi\AppData\Local\Programs\OpenAI\Codex\bin\`：`codex.exe`、`codex-code-mode-host.exe`
- `C:\Program Files\ZCode\`：Electron 应用（`ZCode.exe`、`Uninstall ZCode.exe`、`resources` 等），带 ripgrep/ugrep 工具

### 3.3 AppData\Local\Programs 一级目录（AI 应用相关项）

`Antigravity IDE`、`CC Switch`、`Codex++`、`DeepSeek Harness`、`Kimi`、`OpenAI`（含 `Codex`）、`Qoder`、`ai.opencode.desktop`、`antigravity`、`enso-code`、`t3code`、`WorkBuddy`、`WorkDaddy`；另有 `Python`、`Logseq`、`Notion`、`Obsidian 类`、`utools`、`Tabby` 等通用工具。

逐个核验的 AI 应用安装内容：
- `C:\Users\caocaobi\AppData\Local\Programs\DeepSeek Harness\`：`DeepSeek Harness.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\Kimi\`：`Kimi.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\OpenAI\Codex\`：`bin/codex.exe`
- `C:\Users\caocaobi\AppData\Local\Programs\Qoder\`：`Qoder.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\CC Switch\`：`cc-switch.exe`
- `C:\Users\caocaobi\AppData\Local\Programs\Codex++\`：`codex-plus-plus.exe`
- `C:\Users\caocaobi\AppData\Local\Programs\ai.opencode.desktop\`：`OpenCode.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\t3code\`：`T3 Code (Beta).exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\antigravity\`：`Antigravity.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\Antigravity IDE\`：`Antigravity IDE.exe`
- `C:\Users\caocaobi\AppData\Local\Programs\enso-code\`：`EnsoCode.exe`（Electron）
- `C:\Users\caocaobi\AppData\Local\Programs\WorkBuddy\`：`WorkBuddy.exe`（含 .NET 组件）
- `C:\Users\caocaobi\AppData\Local\Programs\WorkDaddy\`：`WorkDaddyLauncher.exe` + `scripts`（内含大量 JS 自动化脚本，未深入）

---

## 四、模型权重目录清单

结论：**未发现任何本地模型权重目录。**

已精确 ls 且均为 NOT_FOUND：
- `C:\Users\caocaobi\.ollama`（Ollama blobs 所在）
- `C:\Users\caocaobi\.cache\huggingface\hub`（HF 模型缓存）
- `C:\Users\caocaobi\.cache\lm-studio\models`、`C:\Users\caocaobi\.lmstudio\models`
- `C:\Users\caocaobi\models`、`C:\models`
- `C:\Users\caocaobi\.ggml`、`C:\Users\caocaobi\.bigdl`、`C:\Users\caocaobi\.cache\torch`、`C:\Users\caocaobi\.cache\whisper`

体积统计：`du -sh C:\Users\caocaobi\AppData\Local\Programs\Python` = 1.6G（Python 运行时，非权重）；模型权重相关目录无存在者，故无体积可测。
（说明：初版 du 命令因遍历慢被移到后台，已完成，结果即上述；对权重目录均先做了存在性判定，未命中则不进入 du。）

---

## 五、注册表 Uninstall 快扫

- 语法说明：Git Bash 下 `reg query "HKLM\...\Uninstall" /f X /k` 报"无效语法"（`/k` 非 `reg query` 合法参数）；改用 `cmd //c 'reg query ... /f X /s'` 修正。
- 查询范围：`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`，关键词逐个 `/s` 全子树扫描。
- 结果：关键词 `Ollama`、`LM Studio`、`ComfyUI`、`llama`、`Grok`、`Kimi`、`OpenAI`、`Codex` 全部 **NO_MATCH**（"系统找不到指定的注册表项或值"/无匹配行）。即注册表层面无这些本地运行器的安装登记。

---

## 六、汇总与存疑

**事实（可直接采信）：**
1. 无任何本地模型运行器、无任何模型权重目录；本机是"纯云端 CLI"配置。
2. 云端 CLI 已确认 8 个：claude 2.1.329、codex 0.171.0、grok 1.0.13、kimi 0.39.1、copilot 1.0.80、antigravity 1.2.0、agy 1.5.11、cursor（GUI）。
3. 大量 Electron 系 AI 桌面应用（DeepSeek Harness / Kimi / Qoder / OpenCode / Antigravity / EnsoCode / T3 Code / WorkBuddy / WorkDaddy 等）与配套配置目录。
4. Python 侧有 torch/onnxruntime/openai SDK，可作为推理底座但无 LLM 本地加载库。
5. 凭证/token 文件（auth.json、oauth_creds.json、antigravity-oauth-token 等）存在但未读取内容，严格脱敏。

**推断（需主代理验证）：**
- `conda env GPTSoVits`、`WorkDaddy/scripts`、`antigravity-cli/builtin` 内可能封装了额外模型调用入口，本次未深入。
- `.qwen` 目录存在但目前无可用 `qwen` 命令，可能是残留/仅 skills 配置。

**未覆盖（明确声明）：**
- 未读取任何凭证文件、模型配置文件内容（如 settings.json、config.toml）。
- 未扫描其他用户目录、未做全盘 cnSQLite/GPU 驱动 CUDA 探测、未验证各 Electron 应用内部是否捆绑本地模型。
- 未对 `pip list` 在 conda env `GPTSoVits`、`py311` 中重复执行。

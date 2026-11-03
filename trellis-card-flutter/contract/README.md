# 观察契约 v0

这份契约是本项目与 AI 消费方之间的唯一约定。JSON Schema 为权威，本文件只解释意图。

## 三层

| 层 | 内容 | 预算 |
|---|---|---|
| `machine ≈ 500` | 项目列表 + 计数 + 异常种类，不含异常详情 | 500 token |
| `project ≈ 1500` | 单个仓的任务列表、记忆条目、异常详情 | 1500 token |
| `item ≈ 800` | 单个任务的结构化事实与指针 | 800 token |

超出预算时按优先级裁剪数组，`truncated=true`、`omitted=N`。**预算内的数据永远不包含文件正文。**

## 指针

```json
{ "stable_id": "trellis:t1:prd", "path": ".trellis/tasks/t1/prd.md", "anchor": "Requirements", "valid": true }
```

- `stable_id` 不随文件移动变化；`path` 是相对仓根的当前位置。
- 两者不一致时，`path` 为准，`valid` 标记该指针是否仍可解析。
- `anchor` 用于语义定位；消费方按 `path + anchor` 取窗口，而不是读全文。

## 事实边界

契约只承载：身份、状态、时间、计数、异常标记、指针。

契约**不**承载：文件正文、转述、摘要、重要性评分、行动建议。什么算重要由消费方判断。

## 生态

`ecosystem` 取值 `trellis` / `mini-trellis` / `both` / `unknown`。

- `trellis`：存在 `.trellis/tasks/`
- `mini-trellis`：存在 `.trellis/research/`，或 `AGENTS.md` 含 mini-trellis 标记
- 两者同时命中为 `both`
- 只有 `.trellis/spec/` 时推断为 `mini-trellis`，`confidence < 1`

## 版本

核心字段冻结，扩展字段自由添加。消费方必须忽略未知字段。

# app

Flutter 桌面壳。**不通过 FFI**，而是以 JSON-RPC 连接 `tcard-mcp`——和 AI 会话消费同一套观察契约，GUI 只是另一个客户端。

## 运行

先构建后端二进制：

```bash
cd ..
cargo build -p trellis-card-cli -p trellis-card-mcp
```

再运行 GUI：

```bash
flutter run -d windows
```

首次启动数据库为空，点右上角「扫描整机」，或先执行 `tcard scan --all`。

## 数据通道

- 启动时按设置里的路径拉起 `tcard-mcp`，发送 `initialize`。
- 后续全部走四个工具：`tcard_list` / `tcard_fact` / `tcard_pointer` / `tcard_diff`。
- 「扫描整机」直接调用 `tcard scan --all`，完成后刷新。
- 二进制路径可用 `TCARD_BIN_DIR` 覆盖；设置页也可直接改。

## 结构

```
lib/
├── main.dart
├── theme.dart                 # 设计 token（深/浅两套）
├── models.dart                # 契约模型
├── data/
│   ├── mcp_client.dart        # JSON-RPC over stdio
│   └── config_store.dart      # ui.json 读写与二进制定位
├── state/
│   └── app_state.dart         # ChangeNotifier，无第三方状态库
└── ui/
    ├── shell.dart             # 顶栏 + 左栏 + 内容区
    ├── machine_view.dart      # 卡片网格
    ├── project_view.dart      # 项目/任务/指针
    ├── settings_view.dart
    └── widgets.dart
```

## 设计约束

- 不引入第三方 Dart 包，只用 Flutter SDK。
- 所有颜色、圆角、间距来自 `theme.dart` 的 token。
- 中文输入法、高 DPI、键盘可达性按 `DESIGN.md` 的硬指标验收。

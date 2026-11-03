import 'package:fluent_ui/fluent_ui.dart';

import '../state/app_state.dart';
import 'common.dart';
import 'labels.dart';
import 'tokens.dart';

class SettingsView extends StatelessWidget {
  final AppState state;

  const SettingsView({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(18, 24, 18, 32),
      child: Center(
        child: Container(
          width: 720,
          decoration: BoxDecoration(
            color: c.surface,
            border: Border.all(color: c.border),
            borderRadius: BorderRadius.circular(Insets.cardRadius),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(20, 18, 20, 14),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '设置',
                      style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: c.t1),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      '配置只影响本机 GUI，不写入任何被观察的 .trellis 仓',
                      style: TextStyle(fontSize: 12, color: c.t2),
                    ),
                  ],
                ),
              ),
              _row(context, '数据库', [
                Expanded(child: PathLabel(path: state.config.dbPath, maxChars: 64)),
                Tag(
                  label: 'SQLite',
                  fg: c.t2,
                  bg: c.surface2,
                  border: c.borderStrong,
                  onTap: () => openInExplorer(state.config.dbPath),
                ),
              ]),
              _row(context, 'tcard-mcp', [
                Expanded(child: PathLabel(path: state.config.mcpPath, maxChars: 64)),
                Tag(
                  label: state.ready ? '已连接' : '未连接',
                  fg: state.ready ? c.okInk : c.dangerInk,
                  bg: state.ready ? c.okBg : c.dangerBg,
                  border: state.ready ? c.okLine : c.dangerLine,
                  onTap: state.reconnect,
                  tooltip: '点击重新连接',
                ),
              ]),
              _row(context, 'tcard CLI', [
                Expanded(child: PathLabel(path: state.config.cliPath, maxChars: 64)),
                Tag(
                  label: '扫描使用',
                  fg: c.t2,
                  bg: c.surface2,
                  border: c.borderStrong,
                  onTap: state.scanAll,
                  tooltip: '点击立即扫描整机',
                ),
              ]),
              _row(context, 'mini-trellis', [
                Expanded(
                  child: Text(
                    state.config.miniTrellisPath.isEmpty
                        ? '自动：PATH / TCARD_MINI_TRELLIS'
                        : state.config.miniTrellisPath,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontFamily: 'Consolas',
                      fontSize: 11.5,
                      color: c.t2,
                    ),
                  ),
                ),
                Tag(
                  label: '设置路径',
                  fg: c.accent,
                  bg: c.accentSoft,
                  border: c.accentLine,
                  onTap: () async {
                    final path = await _promptMiniPath(
                      context,
                      state.config.miniTrellisPath,
                    );
                    if (path != null) await state.setMiniTrellisPath(path);
                  },
                  tooltip: '迁移与回滚调用该 CLI；留空自动查找',
                ),
              ]),
              _row(context, '主题', [
                ThemeChoice(
                  value: state.config.themeMode,
                  onChanged: state.setThemeMode,
                ),
              ]),
              _row(context, 'AI 预算', [
                Expanded(
                  child: Text(
                    '机器 ${state.config.machineBudget} / 项目 ${state.config.projectBudget} / 条目 ${state.config.itemBudget} token',
                    style: TextStyle(fontFamily: 'Consolas', fontSize: 11.5, color: c.t2),
                  ),
                ),
                Tag(
                  label: '只作用于 CLI / MCP',
                  fg: c.warnInk,
                  bg: c.warnBg,
                  border: c.warnLine,
                  tooltip: 'GUI 始终请求全量，不按此预算裁剪',
                ),
              ]),
              _row(context, '关于', [
                Text(
                  'Trellis Card 0.3.0 · 契约 v0 · 离线',
                  style: TextStyle(fontFamily: 'Consolas', fontSize: 11.5, color: c.t2),
                ),
              ]),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(14),
                decoration: BoxDecoration(
                  color: c.surface2,
                  border: Border(top: BorderSide(color: c.border)),
                  borderRadius: const BorderRadius.only(
                    bottomLeft: Radius.circular(Insets.cardRadius),
                    bottomRight: Radius.circular(Insets.cardRadius),
                  ),
                ),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.end,
                  children: [
                    _Btn(label: '重新连接', onTap: state.reconnect),
                    const SizedBox(width: 8),
                    _Btn(label: '返回', onTap: state.goProjects, primary: true),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _row(BuildContext context, String label, List<Widget> children) {
    final c = AppColors.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 12),
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: c.border)),
      ),
      child: Row(
        children: [
          SizedBox(
            width: 132,
            child: Text(label, style: TextStyle(fontSize: 12, color: c.t2)),
          ),
          Expanded(
            child: Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: children,
            ),
          ),
        ],
      ),
    );
  }
}

Future<String?> _promptMiniPath(BuildContext context, String initial) async {
  final controller = TextEditingController(text: initial);
  final result = await showDialog<String>(
    context: context,
    builder: (ctx) => ContentDialog(
      title: const Text('mini-trellis 可执行文件'),
      content: SizedBox(
        width: 540,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              '留空表示自动从 PATH 查找。填写完整路径可覆盖，例如 '
              'C:\\nvm4w\\nodejs\\mini-trellis.cmd。',
              style: const TextStyle(fontSize: 12, height: 1.6),
            ),
            const SizedBox(height: 10),
            TextBox(
              controller: controller,
              placeholder: '自动查找',
              style: const TextStyle(fontFamily: 'Consolas', fontSize: 12),
            ),
          ],
        ),
      ),
      actions: [
        Button(
          onPressed: () => Navigator.of(ctx).pop(),
          child: const Text('取消'),
        ),
        FilledButton(
          onPressed: () => Navigator.of(ctx).pop(controller.text),
          child: const Text('保存'),
        ),
      ],
    ),
  );
  controller.dispose();
  return result;
}

class ThemeChoice extends StatelessWidget {  final String value;
  final ValueChanged<String> onChanged;

  const ThemeChoice({super.key, required this.value, required this.onChanged});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    const options = {'system': '跟随系统', 'dark': '深色', 'light': '浅色'};
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        for (final entry in options.entries) ...[
          Tag(
            label: entry.value,
            fg: value == entry.key ? c.accent : c.t2,
            bg: value == entry.key ? c.accentSoft : c.surface2,
            border: value == entry.key ? c.accentLine : c.borderStrong,
            onTap: () => onChanged(entry.key),
          ),
          const SizedBox(width: 4),
        ],
      ],
    );
  }
}

class _Btn extends StatefulWidget {
  final String label;
  final VoidCallback onTap;
  final bool primary;

  const _Btn({required this.label, required this.onTap, this.primary = false});

  @override
  State<_Btn> createState() => _BtnState();
}

class _BtnState extends State<_Btn> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final bg = widget.primary
        ? (_hover ? c.accent : c.accent)
        : (_hover ? c.surface3 : c.surface2);
    final fg = widget.primary ? const Color(0xFF171207) : c.t1;
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: widget.onTap,
        child: Container(
          height: 28,
          padding: const EdgeInsets.symmetric(horizontal: 14),
          decoration: BoxDecoration(
            color: bg,
            border: Border.all(
              color: widget.primary ? c.accent : (_hover ? c.accentLine : c.borderStrong),
            ),
            borderRadius: BorderRadius.circular(Insets.ctrlRadius),
          ),
          child: Center(
            child: Text(
              widget.label,
              style: TextStyle(
                fontSize: 12,
                fontWeight: widget.primary ? FontWeight.w600 : FontWeight.w400,
                color: fg,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

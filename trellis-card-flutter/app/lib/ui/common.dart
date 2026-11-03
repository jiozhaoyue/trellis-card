import 'package:fluent_ui/fluent_ui.dart';

import '../ui/labels.dart';
import 'tokens.dart';

class Tag extends StatelessWidget {
  final String label;
  final String? count;
  final Color fg;
  final Color bg;
  final Color border;
  final VoidCallback? onTap;
  final String? tooltip;

  const Tag({
    super.key,
    required this.label,
    required this.fg,
    required this.bg,
    required this.border,
    this.count,
    this.onTap,
    this.tooltip,
  });

  @override
  Widget build(BuildContext context) {
    final chip = MouseRegion(
      cursor: onTap == null ? SystemMouseCursors.basic : SystemMouseCursors.click,
      child: GestureDetector(
        onTap: onTap,
        child: Container(
          height: 20,
          padding: const EdgeInsets.symmetric(horizontal: 6),
          decoration: BoxDecoration(
            color: bg,
            border: Border.all(color: border),
            borderRadius: BorderRadius.circular(3),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                label,
                style: TextStyle(fontSize: 10.5, color: fg),
              ),
              if (count != null) ...[
                const SizedBox(width: 4),
                Text(
                  count!,
                  style: TextStyle(
                    fontSize: 10.5,
                    fontWeight: FontWeight.w600,
                    color: fg,
                    fontFeatures: const [FontFeature.tabularFigures()],
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
    );
    return tooltip == null ? chip : Tooltip(message: tooltip!, child: chip);
  }
}

class EcoChip extends StatelessWidget {
  final String eco;
  final VoidCallback? onTap;

  const EcoChip({super.key, required this.eco, this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final label = ecoLabel(eco);
    final (fg, bg, border) = switch (eco) {
      'mini-trellis' => (c.okInk, c.okBg, c.okLine),
      'both' => (c.warnInk, c.warnBg, c.warnLine),
      _ => (c.accent, c.accentSoft, c.accentLine),
    };
    return Tag(
      label: label,
      fg: fg,
      bg: bg,
      border: border,
      onTap: onTap,
      tooltip: '生态：$label',
    );
  }
}

class StatusDot extends StatelessWidget {
  final String status;
  final double size;

  const StatusDot({super.key, required this.status, this.size = 6});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final color = switch (status) {
      'in_progress' => c.accent,
      'planning' => c.warn,
      'completed' => c.ok,
      'archived' => c.t3,
      _ => c.t3,
    };
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(color: color, shape: BoxShape.circle),
    );
  }
}

/// 桌面卡片：悬停铜橙边 + 上浮 2px，点击整卡触发。
class HoverCard extends StatefulWidget {
  final Widget child;
  final VoidCallback? onTap;
  final EdgeInsets padding;
  final bool selected;
  final bool expanded;
  final bool draggable;

  const HoverCard({
    super.key,
    required this.child,
    this.onTap,
    this.padding = const EdgeInsets.all(12),
    this.selected = false,
    this.expanded = false,
    this.draggable = false,
  });

  @override
  State<HoverCard> createState() => _HoverCardState();
}

class _HoverCardState extends State<HoverCard> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final active = _hover || widget.selected;
    return MouseRegion(
      cursor: widget.onTap == null
          ? SystemMouseCursors.basic
          : SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: widget.onTap,
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 120),
          curve: Curves.easeOut,
          padding: widget.padding,
          transform: Matrix4.translationValues(
            0,
            (_hover && !widget.expanded) ? -2 : 0,
            0,
          ),
          decoration: BoxDecoration(
            color: active ? c.surface2 : c.surface,
            border: Border.all(color: active ? c.accent : c.border),
            borderRadius: BorderRadius.circular(Insets.cardRadius),
            boxShadow: _hover
                ? [
                    BoxShadow(
                      color: const Color(0x8C000000),
                      blurRadius: 22,
                      offset: const Offset(0, 8),
                    ),
                  ]
                : null,
          ),
          child: widget.child,
        ),
      ),
    );
  }
}

/// 路径控件：单击复制，双击打开文件管理器。
class PathLabel extends StatefulWidget {
  final String path;
  final int maxChars;
  final String? hint;

  const PathLabel({
    super.key,
    required this.path,
    this.maxChars = 40,
    this.hint,
  });

  @override
  State<PathLabel> createState() => _PathLabelState();
}

class _PathLabelState extends State<PathLabel> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Tooltip(
      message: widget.hint ?? '单击复制路径 · 双击在文件管理器中打开\n${widget.path}',
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        onEnter: (_) => setState(() => _hover = true),
        onExit: (_) => setState(() => _hover = false),
        child: GestureDetector(
          onTap: () => copyText(widget.path),
          onDoubleTap: () => openInExplorer(widget.path),
          child: Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(vertical: 2),
            decoration: BoxDecoration(
              color: _hover ? c.accentSoft : null,
              borderRadius: BorderRadius.circular(2),
            ),
            child: Text(
              truncatePath(widget.path, max: widget.maxChars),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 11,
                fontFamily: 'Consolas',
                color: _hover ? c.accent : c.path,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class MiniAction extends StatelessWidget {
  final IconData icon;
  final String? label;
  final String tooltip;
  final VoidCallback onTap;

  const MiniAction({
    super.key,
    required this.icon,
    required this.tooltip,
    required this.onTap,
    this.label,
  });

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Tooltip(
      message: tooltip,
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: GestureDetector(
          onTap: onTap,
          child: Container(
            height: 22,
            padding: EdgeInsets.symmetric(horizontal: label == null ? 5 : 6),
            decoration: BoxDecoration(
              color: c.surface2,
              border: Border.all(color: c.borderStrong),
              borderRadius: BorderRadius.circular(3),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(icon, size: 12, color: c.t2),
                if (label != null) ...[
                  const SizedBox(width: 4),
                  Text(label!, style: TextStyle(fontSize: 10.5, color: c.t2)),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// 卡片的页脚：左侧时间，右侧动作。
class CardFoot extends StatelessWidget {
  final String time;
  final VoidCallback? onTimeTap;
  final List<Widget> actions;

  const CardFoot({super.key, required this.time, this.onTimeTap, this.actions = const []});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Container(
      padding: const EdgeInsets.only(top: 7),
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: c.border)),
      ),
      child: Row(
        children: [
          MouseRegion(
            cursor: onTimeTap == null
                ? SystemMouseCursors.basic
                : SystemMouseCursors.click,
            child: GestureDetector(
              onTap: onTimeTap,
              child: Text(
                time,
                style: TextStyle(fontSize: 11, color: c.t3),
              ),
            ),
          ),
          const Spacer(),
          ...actions,
        ],
      ),
    );
  }
}

/// 文件行：状态点 + 文件名 + 状态。整行可点。
class FileRow extends StatelessWidget {
  final String name;
  final String status; // ok / placeholder / missing
  final VoidCallback onTap;

  const FileRow({
    super.key,
    required this.name,
    required this.status,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final dot = switch (status) {
      'missing' => c.danger,
      'placeholder' => c.warn,
      _ => c.ok,
    };
    final text = switch (status) {
      'missing' => '缺失',
      'placeholder' => '占位',
      _ => '已就绪',
    };
    final textColor = switch (status) {
      'missing' => c.dangerInk,
      'placeholder' => c.warnInk,
      _ => c.okInk,
    };
    return _HoverRow(
      onTap: onTap,
      child: Row(
        children: [
          Container(
            width: 5,
            height: 5,
            decoration: BoxDecoration(color: dot, shape: BoxShape.circle),
          ),
          const SizedBox(width: 7),
          Expanded(
            child: Text(
              name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontFamily: 'Consolas',
                fontSize: 11,
                color: c.t1,
              ),
            ),
          ),
          Text(text, style: TextStyle(fontSize: 10, color: textColor)),
        ],
      ),
    );
  }
}

class _HoverRow extends StatefulWidget {
  final Widget child;
  final VoidCallback onTap;

  const _HoverRow({required this.child, required this.onTap});

  @override
  State<_HoverRow> createState() => _HoverRowState();
}

class _HoverRowState extends State<_HoverRow> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: widget.onTap,
        child: Container(
          height: 24,
          padding: const EdgeInsets.symmetric(horizontal: 6),
          decoration: BoxDecoration(
            color: _hover ? c.surface2 : null,
            border: Border.all(color: _hover ? c.border : const Color(0x00000000)),
            borderRadius: BorderRadius.circular(4),
          ),
          child: widget.child,
        ),
      ),
    );
  }
}

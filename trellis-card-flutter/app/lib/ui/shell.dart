import 'dart:math' as math;

import 'package:fluent_ui/fluent_ui.dart';

import '../state/app_state.dart';
import 'common.dart';
import 'labels.dart';
import 'migration_dialog.dart';
import 'project_wall.dart';
import 'settings_view.dart';
import 'task_wall.dart';
import 'tokens.dart';

class Shell extends StatelessWidget {
  final AppState state;

  const Shell({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return AnimatedBuilder(
      animation: state,
      builder: (context, _) {
        return ColoredBox(
          color: c.canvas,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              _TopBar(state: state),
              Expanded(child: _content(context)),
              _StatusBar(state: state),
            ],
          ),
        );
      },
    );
  }

  Widget _content(BuildContext context) {
    switch (state.view) {
      case WallView.tasks:
        return TaskWall(state: state);
      case WallView.anomalies:
        return _AnomalyWall(state: state);
      case WallView.settings:
        return SettingsView(state: state);
      case WallView.projects:
        return ProjectWall(state: state);
    }
  }
}

class _TopBar extends StatelessWidget {
  final AppState state;

  const _TopBar({required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final project = state.project?.summary;
    final showBreadcrumb = state.view == WallView.tasks && project != null;

    return Container(
      height: Insets.topBarHeight,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      decoration: BoxDecoration(
        color: c.surface,
        border: Border(bottom: BorderSide(color: c.border)),
      ),
      child: Row(
        children: [
          if (showBreadcrumb) ...[
            _Crumb(text: '全机', onTap: state.goProjects),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 3),
              child: Text('›', style: TextStyle(color: c.borderStrong)),
            ),
            Text(
              project.name,
              style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600, color: c.t1),
            ),
          ] else if (state.view == WallView.anomalies) ...[
            _Crumb(text: '全机', onTap: state.goProjects),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 3),
              child: Text('›', style: TextStyle(color: c.borderStrong)),
            ),
            Text('异常', style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600, color: c.t1)),
          ] else ...[
            const _Logo(),
            const SizedBox(width: 8),
            Text(
              'Trellis Card',
              style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: c.t1),
            ),
            const SizedBox(width: 9),
            Container(
              padding: const EdgeInsets.only(left: 9),
              decoration: BoxDecoration(
                border: Border(left: BorderSide(color: c.borderStrong)),
              ),
              child: Text(
                state.workspace?.hostname ?? '本机',
                style: TextStyle(fontSize: 11, color: c.t3, letterSpacing: 0.4),
              ),
            ),
          ],
          const Spacer(),
          if (state.view != WallView.settings) ...[
            SizedBox(
              width: 268,
              child: TextBox(
                controller: state.searchController,
                placeholder: '搜索仓 / 任务 / 路径',
                prefix: Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: Icon(FluentIcons.search, size: 13, color: c.t3),
                ),
                onChanged: state.setQuery,
                style: TextStyle(fontSize: 12.5, color: c.t1),
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              ),
            ),
            const SizedBox(width: 8),
            _SortSelect(state: state),
            const SizedBox(width: 8),
          ],
          Container(
            decoration: BoxDecoration(
              color: c.surface2,
              border: Border.all(color: c.border),
              borderRadius: BorderRadius.circular(Insets.ctrlRadius),
            ),
            child: IconButton(
              icon: const Icon(FluentIcons.settings, size: 14),
              onPressed: state.view == WallView.settings
                  ? state.goProjects
                  : state.goSettings,
            ),
          ),
        ],
      ),
    );
  }
}

class _Logo extends StatelessWidget {
  const _Logo();

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 18,
      height: 18,
      child: CustomPaint(painter: _LogoPainter()),
    );
  }
}

class _LogoPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    const accent = Color(0xFFC87941);
    final paint = Paint()
      ..color = accent
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.4
      ..strokeJoin = StrokeJoin.round;
    final w = size.width;
    final h = size.height;
    final outline = Path()
      ..moveTo(w * 0.16, h * 0.27)
      ..lineTo(w * 0.5, h * 0.08)
      ..lineTo(w * 0.84, h * 0.27)
      ..lineTo(w * 0.84, h * 0.72)
      ..lineTo(w * 0.5, h * 0.92)
      ..lineTo(w * 0.16, h * 0.72)
      ..close();
    canvas.drawPath(outline, paint);
    final inner = Paint()
      ..color = accent.withValues(alpha: 0.55)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.1;
    canvas.drawLine(Offset(w * 0.5, h * 0.08), Offset(w * 0.5, h * 0.48), inner);
    canvas.drawLine(Offset(w * 0.16, h * 0.27), Offset(w * 0.5, h * 0.48), inner);
    canvas.drawLine(Offset(w * 0.84, h * 0.27), Offset(w * 0.5, h * 0.48), inner);
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

class _Crumb extends StatefulWidget {
  final String text;
  final VoidCallback onTap;

  const _Crumb({required this.text, required this.onTap});

  @override
  State<_Crumb> createState() => _CrumbState();
}

class _CrumbState extends State<_Crumb> {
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
          padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 2),
          decoration: BoxDecoration(
            color: _hover ? c.surface2 : null,
            borderRadius: BorderRadius.circular(4),
          ),
          child: Text(
            widget.text,
            style: TextStyle(fontSize: 12.5, color: _hover ? c.accent : c.t2),
          ),
        ),
      ),
    );
  }
}

class _SortSelect extends StatelessWidget {
  final AppState state;

  const _SortSelect({required this.state});

  @override
  Widget build(BuildContext context) {
    final isTasks = state.view == WallView.tasks;
    final options = <(SortMode, String)>[
      (SortMode.recent, '最近变更'),
      isTasks ? (SortMode.anomalies, '名称') : (SortMode.anomalies, '异常数量'),
      isTasks ? (SortMode.tasks, '状态') : (SortMode.tasks, '任务数量'),
      (SortMode.manual, '手动'),
    ];
    return SizedBox(
      width: 152,
      child: ComboBox<SortMode>(
        value: state.sort,
        items: [
          for (final (mode, label) in options)
            ComboBoxItem(
              value: mode,
              child: Text(label, style: const TextStyle(fontSize: 12)),
            ),
        ],
        onChanged: (value) {
          if (value != null) state.setSort(value);
        },
        placeholder: const Text('排序'),
        style: const TextStyle(fontSize: 12),
      ),
    );
  }
}

class _StatusBar extends StatelessWidget {
  final AppState state;

  const _StatusBar({required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final projects = state.workspace?.projects.length ?? 0;
    final anomalies = state.workspace?.stats.anomalies ?? 0;
    final refreshed = state.lastRefresh;
    final statusText = state.scanning
        ? '扫描中…'
        : (state.error != null ? '错误' : '就绪');
    final dotColor = state.scanning
        ? c.accent
        : (state.error != null ? c.danger : c.ok);

    return Container(
      height: Insets.statusBarHeight,
      padding: const EdgeInsets.symmetric(horizontal: 10),
      decoration: BoxDecoration(
        color: c.surface,
        border: Border(top: BorderSide(color: c.border)),
      ),
      child: Row(
        children: [
          Container(
            width: 6,
            height: 6,
            decoration: BoxDecoration(color: dotColor, shape: BoxShape.circle),
          ),
          const SizedBox(width: 7),
          Text(
            statusText,
            style: TextStyle(
              fontSize: 11,
              color: state.error != null ? c.dangerInk : c.t2,
            ),
          ),
          _sep(context),
          Text('$projects 个项目', style: TextStyle(fontSize: 11, color: c.t3)),
          _sep(context),
          Text(
            refreshed == null ? '尚未刷新' : '上次刷新 ${relativeTime(refreshed.toIso8601String())}',
            style: TextStyle(fontSize: 11, color: c.t3),
          ),
          if (state.error != null) ...[
            _sep(context),
            Tooltip(
              message: state.error!,
              child: Text('查看错误', style: TextStyle(fontSize: 11, color: c.dangerInk)),
            ),
          ],
          const Spacer(),
          Tag(
            label: '$anomalies 异常',
            fg: c.dangerInk,
            bg: c.dangerBg,
            border: c.dangerLine,
            onTap: state.goAnomalies,
            tooltip: '查看全部异常',
          ),
          const SizedBox(width: 8),
          _BatchButton(state: state),
          const SizedBox(width: 8),
          _ScanButton(state: state),
        ],
      ),
    );
  }

  Widget _sep(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 8),
      child: Text(
        '·',
        style: TextStyle(fontSize: 11, color: AppColors.of(context).borderStrong),
      ),
    );
  }
}

class _BatchButton extends StatelessWidget {
  final AppState state;

  const _BatchButton({required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final count = state.batchCandidates.length;
    return Tooltip(
      message: '逐仓预览、快照并迁移；任一失败立即停止',
      child: MouseRegion(
        cursor: count == 0 || state.migrating
            ? SystemMouseCursors.basic
            : SystemMouseCursors.click,
        child: GestureDetector(
          onTap: count == 0 || state.migrating
              ? null
              : () => showBatchMigrateWizard(context, state),
          child: Container(
            height: 22,
            padding: const EdgeInsets.symmetric(horizontal: 9),
            decoration: BoxDecoration(
              color: c.surface2,
              borderRadius: BorderRadius.circular(3),
              border: Border.all(color: c.borderStrong),
            ),
            child: Row(
              children: [
                Icon(FluentIcons.sync, size: 12, color: c.t2),
                const SizedBox(width: 5),
                Text(
                  '批量迁移${count > 0 ? " $count" : ""}',
                  style: TextStyle(fontSize: 11, color: c.t2),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _ScanButton extends StatefulWidget {
  final AppState state;

  const _ScanButton({required this.state});

  @override
  State<_ScanButton> createState() => _ScanButtonState();
}

class _ScanButtonState extends State<_ScanButton> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final busy = widget.state.scanning;
    return MouseRegion(
      cursor: busy ? SystemMouseCursors.basic : SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: busy ? null : widget.state.scanAll,
        child: Container(
          height: 22,
          padding: const EdgeInsets.symmetric(horizontal: 10),
          decoration: BoxDecoration(
            color: busy
                ? c.surface3
                : (_hover ? c.accent.withValues(alpha: 0.88) : c.accent),
            borderRadius: BorderRadius.circular(3),
            border: Border.all(color: c.accent),
          ),
          child: Row(
            children: [
              Icon(
                busy ? FluentIcons.sync : FluentIcons.refresh,
                size: 12,
                color: busy ? c.t2 : const Color(0xFF171207),
              ),
              const SizedBox(width: 5),
              Text(
                busy ? '扫描中' : '扫描整机',
                style: TextStyle(
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                  color: busy ? c.t2 : const Color(0xFF171207),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _AnomalyWall extends StatelessWidget {
  final AppState state;

  const _AnomalyWall({required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final rows = state.anomalyRows;
    if (rows.isEmpty) {
      return Center(
        child: Text('没有异常', style: TextStyle(fontSize: 13, color: c.t3)),
      );
    }
    return LayoutBuilder(
      builder: (context, constraints) {
        final maxWidth = constraints.maxWidth - Insets.pagePad * 2;
        final cols = math.max(
          1,
          ((maxWidth + Insets.gap) / (Insets.cardMinWidth + Insets.gap)).floor(),
        );
        final cardWidth = (maxWidth - Insets.gap * (cols - 1)) / cols;
        return SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(Insets.pagePad, 16, Insets.pagePad, 22),
          child: Wrap(
            spacing: Insets.gap,
            runSpacing: Insets.gap,
            crossAxisAlignment: WrapCrossAlignment.start,
            children: [
              for (final row in rows)
                SizedBox(
                  width: cardWidth,
                  height: 168,
                  child: _AnomalyCard(row: row, state: state),
                ),
            ],
          ),
        );
      },
    );
  }
}

class _AnomalyCard extends StatelessWidget {
  final AnomalyRow row;
  final AppState state;

  const _AnomalyCard({required this.row, required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final danger = anomalyIsDanger(row.kind);
    return HoverCard(
      onTap: () => state.openProject(row.project),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: Text(
                  row.project.name,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 14.5,
                    fontWeight: FontWeight.w600,
                    height: 1.45,
                    color: c.t1,
                  ),
                ),
              ),
              const SizedBox(width: 6),
              Tag(
                label: anomalyLabel(row.kind),
                fg: danger ? c.dangerInk : c.warnInk,
                bg: danger ? c.dangerBg : c.warnBg,
                border: danger ? c.dangerLine : c.warnLine,
                onTap: () => state.openProject(row.project),
              ),
            ],
          ),
          const SizedBox(height: 2),
          PathLabel(path: row.project.path, maxChars: 40),
          const Spacer(),
          Row(
            children: [
              Text(
                relativeTime(row.project.lastActivity),
                style: TextStyle(fontSize: 11, color: c.t3),
              ),
              const Spacer(),
              MiniAction(
                icon: FluentIcons.forward,
                label: '进入任务墙',
                tooltip: '打开 ${row.project.name}',
                onTap: () => state.openProject(row.project),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

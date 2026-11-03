import 'dart:math' as math;

import 'package:fluent_ui/fluent_ui.dart';

import '../state/app_state.dart';
import 'project_card.dart';
import 'tokens.dart';

class ProjectWall extends StatelessWidget {
  final AppState state;

  const ProjectWall({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final projects = state.visibleProjects;
    if (state.workspace == null) {
      return _SkeletonWall(busy: state.busy || state.scanning);
    }
    if (projects.isEmpty) {
      return _EmptyWall(state: state);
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
          padding: const EdgeInsets.fromLTRB(
            Insets.pagePad,
            16,
            Insets.pagePad,
            22,
          ),
          child: Wrap(
            spacing: Insets.gap,
            runSpacing: Insets.gap,
            crossAxisAlignment: WrapCrossAlignment.start,
            children: [
              for (final project in projects)
                SizedBox(
                  width: cardWidth,
                  height: cardWidth / Insets.cardAspect,
                  child: ProjectCard(project: project, state: state),
                ),
            ],
          ),
        );
      },
    );
  }
}

class _SkeletonWall extends StatelessWidget {
  final bool busy;

  const _SkeletonWall({required this.busy});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return LayoutBuilder(
      builder: (context, constraints) {
        final maxWidth = constraints.maxWidth - Insets.pagePad * 2;
        final cols = math.max(
          1,
          ((maxWidth + Insets.gap) / (Insets.cardMinWidth + Insets.gap)).floor(),
        );
        final cardWidth = (maxWidth - Insets.gap * (cols - 1)) / cols;
        return SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(
            Insets.pagePad,
            16,
            Insets.pagePad,
            22,
          ),
          child: Wrap(
            spacing: Insets.gap,
            runSpacing: Insets.gap,
            children: [
              for (var i = 0; i < 10; i++)
                Container(
                  width: cardWidth,
                  height: cardWidth / Insets.cardAspect,
                  padding: const EdgeInsets.all(13),
                  decoration: BoxDecoration(
                    color: c.surface,
                    border: Border.all(color: c.border),
                    borderRadius: BorderRadius.circular(Insets.cardRadius),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      _bar(c, 0.62, 13),
                      const SizedBox(height: 10),
                      _bar(c, 0.9, 9),
                      const SizedBox(height: 7),
                      _bar(c, 0.55, 9),
                      const Spacer(),
                      _bar(c, 64, 19),
                    ],
                  ),
                ),
            ],
          ),
        );
      },
    );
  }

  Widget _bar(AppColors c, double widthFactor, double height) {
    return FractionallySizedBox(
      alignment: Alignment.centerLeft,
      widthFactor: widthFactor > 1 ? null : widthFactor,
      child: widthFactor > 1
          ? Container(width: widthFactor, height: height, color: c.surface2)
          : Container(height: height, color: c.surface2),
    );
  }
}

class _EmptyWall extends StatelessWidget {
  final AppState state;

  const _EmptyWall({required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Center(
      child: Container(
        width: 540,
        padding: const EdgeInsets.all(28),
        decoration: BoxDecoration(
          color: c.surface,
          border: Border.all(color: c.border),
          borderRadius: BorderRadius.circular(Insets.cardRadius),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              '还没有扫描过这台机器',
              style: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: c.t1),
            ),
            const SizedBox(height: 6),
            Text(
              '中控只读观察 .trellis 目录，不会写入任何仓。扫描 D:/Repo 约 1.5 秒，整机约 1 分钟。',
              style: TextStyle(fontSize: 12.5, height: 1.6, color: c.t2),
            ),
            const SizedBox(height: 18),
            Row(
              children: [
                FilledButton(
                  onPressed: state.scanning ? null : state.scanAll,
                  child: Text(state.scanning ? '扫描中…' : '扫描整机'),
                ),
              ],
            ),
            const SizedBox(height: 16),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.only(top: 14),
              decoration: BoxDecoration(
                border: Border(top: BorderSide(color: c.border)),
              ),
              child: Text(
                '数据库 ${state.config.dbPath}',
                style: TextStyle(
                  fontFamily: 'Consolas',
                  fontSize: 11,
                  color: c.t3,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

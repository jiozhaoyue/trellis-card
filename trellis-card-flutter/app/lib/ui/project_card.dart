import 'package:fluent_ui/fluent_ui.dart';

import '../models.dart';
import '../state/app_state.dart';
import 'common.dart';
import 'labels.dart';
import 'migration_dialog.dart';
import 'tokens.dart';

class ProjectCard extends StatelessWidget {
  final ProjectBrief project;
  final AppState state;

  const ProjectCard({super.key, required this.project, required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return HoverCard(
      onTap: () => state.openProject(project),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: Text(
                  project.name,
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
              const SizedBox(width: 7),
              EcoChip(
                eco: project.ecosystem,
                onTap: () => state.openProject(project),
              ),
            ],
          ),
          const SizedBox(height: 2),
          PathLabel(path: project.path, maxChars: 34),
          const SizedBox(height: 8),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: [
              _artifact(context, '任务', project.tasksActive, c.accent, c.accentSoft, c.accentLine, 'tasks'),
              _artifact(context, '规范', project.specs, c.okInk, c.okBg, c.okLine, 'specs'),
              _artifact(context, 'research', project.research, c.warnInk, c.warnBg, c.warnLine, 'research'),
            ],
          ),
          const Spacer(),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: [
              migrationBadge(context, state, project),
              ..._anomalyTags(context),
              if (project.confidence < 1)
                Tag(
                  label: '低置信度',
                  fg: c.warnInk,
                  bg: c.warnBg,
                  border: c.warnLine,
                  onTap: () => state.openProject(project),
                  tooltip: '生态判定置信度 ${(project.confidence * 100).round()}%',
                ),
              if (project.isMirror)
                Tag(
                  label: '镜像',
                  fg: c.t2,
                  bg: c.surface2,
                  border: c.borderStrong,
                  onTap: () => state.openProject(project),
                  tooltip: '该路径是 Junction/符号链接，已按真实路径去重',
                ),
            ],
          ),
          const SizedBox(height: 6),
          CardFoot(
            time: relativeTime(project.lastActivity),
            onTimeTap: () => openInExplorer(project.path),
            actions: [
              if (_canApplyMigration) ...[
                MiniAction(
                  icon: FluentIcons.sync,
                  tooltip: '迁移到 mini-trellis（自动快照，可回滚）',
                  onTap: () => showMigrationWizard(context, state, project),
                ),
                const SizedBox(width: 4),
              ],
              if (state.migrationFor(project)?.canRevert == true) ...[
                MiniAction(
                  icon: FluentIcons.undo,
                  tooltip: '回滚到 Trellis（冲突会保全）',
                  onTap: () => showRevertWizard(context, state, project),
                ),
                const SizedBox(width: 4),
              ],
              MiniAction(
                icon: FluentIcons.folder_open,
                tooltip: '在文件管理器中打开',
                onTap: () => openInExplorer(project.path),
              ),
              const SizedBox(width: 4),
              MiniAction(
                icon: FluentIcons.forward,
                tooltip: '进入任务墙',
                onTap: () => state.openProject(project),
              ),
            ],
          ),
        ],
      ),
    );
  }

  bool get _canApplyMigration {
    final eco = project.ecosystem == 'trellis' || project.ecosystem == 'both';
    if (!eco) return false;
    final m = state.migrationFor(project);
    if (m == null) return true;
    return m.state == 'none' || m.state == 'reverted';
  }

  Widget _artifact(    BuildContext context,
    String label,
    int count,
    Color fg,
    Color bg,
    Color border,
    String tab,
  ) {
    final c = AppColors.of(context);
    if (count == 0) {
      // 数量为 0 时只用颜色表达缺失：红色、无数字。
      return Tag(
        label: label,
        fg: c.dangerInk,
        bg: c.dangerBg,
        border: c.dangerLine,
        onTap: () => state.openProject(project, tab: tab),
        tooltip: '$label 缺失 — 点击查看',
      );
    }
    return Tag(
      label: label,
      count: '$count',
      fg: fg,
      bg: bg,
      border: border,
      onTap: () => state.openProject(project, tab: tab),
      tooltip: '$label $count — 点击进入',
    );
  }

  List<Widget> _anomalyTags(BuildContext context) {
    final c = AppColors.of(context);
    final seen = <String>{};
    final tags = <Widget>[];
    for (final kind in project.anomalyKinds) {
      final norm = normalizeKind(kind);
      // 缺 research 已由 research 徽标用红色表达，避免重复。
      if (norm == 'missingresearch' || !seen.add(norm)) continue;
      final danger = anomalyIsDanger(kind);
      tags.add(Tag(
        label: anomalyLabel(kind),
        fg: danger ? c.dangerInk : c.warnInk,
        bg: danger ? c.dangerBg : c.warnBg,
        border: danger ? c.dangerLine : c.warnLine,
        onTap: () => state.openProject(project),
        tooltip: '${anomalyLabel(kind)} — 点击进入该仓定位',
      ));
    }
    return tags;
  }
}

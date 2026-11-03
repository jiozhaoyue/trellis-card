import 'dart:math' as math;

import 'package:fluent_ui/fluent_ui.dart';

import '../models.dart';
import '../state/app_state.dart';
import 'common.dart';
import 'labels.dart';
import 'markdown_view.dart';
import 'tokens.dart';

class TaskWall extends StatelessWidget {
  final AppState state;

  const TaskWall({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final detail = state.project;
    if (detail == null) {
      return Center(child: ProgressRing(strokeWidth: 2));
    }
    final counts = {
      'tasks': detail.workItems.length,
      'specs': state.artifactsOf('spec').length,
      'research': state.artifactsOf('research').length,
      'journals': state.artifactsOf('journal').length,
    };
    const labels = {
      'tasks': '任务',
      'specs': '规范',
      'research': 'research',
      'journals': '日志',
    };

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Container(
          height: 38,
          padding: const EdgeInsets.symmetric(horizontal: Insets.pagePad),
          decoration: BoxDecoration(
            color: c.surface,
            border: Border(bottom: BorderSide(color: c.border)),
          ),
          child: Row(
            children: [
              for (final key in labels.keys)
                _TabButton(
                  label: labels[key]!,
                  count: counts[key] ?? 0,
                  selected: state.tab == key,
                  onTap: () => state.setTab(key),
                ),
            ],
          ),
        ),
        Expanded(child: _body(context, detail)),
      ],
    );
  }

  Widget _body(BuildContext context, ProjectDetail detail) {
    switch (state.tab) {
      case 'specs':
        return _ArtifactGrid(state: state, kind: 'spec');
      case 'research':
        return _ArtifactGrid(state: state, kind: 'research');
      case 'journals':
        return _ArtifactGrid(state: state, kind: 'journal');
      default:
        return _TaskGrid(state: state);
    }
  }
}

class _TabButton extends StatefulWidget {
  final String label;
  final int count;
  final bool selected;
  final VoidCallback onTap;

  const _TabButton({
    required this.label,
    required this.count,
    required this.selected,
    required this.onTap,
  });

  @override
  State<_TabButton> createState() => _TabButtonState();
}

class _TabButtonState extends State<_TabButton> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final active = widget.selected || _hover;
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: widget.onTap,
        child: Container(
          height: 38,
          padding: const EdgeInsets.symmetric(horizontal: 11),
          decoration: BoxDecoration(
            border: Border(
              bottom: BorderSide(
                color: widget.selected ? c.accent : const Color(0x00000000),
                width: 2,
              ),
            ),
          ),
          child: Row(
            children: [
              Text(
                widget.label,
                style: TextStyle(
                  fontSize: 12.5,
                  color: active ? c.t1 : c.t2,
                  fontWeight: widget.selected ? FontWeight.w600 : FontWeight.w400,
                ),
              ),
              const SizedBox(width: 5),
              Text(
                '${widget.count}',
                style: TextStyle(fontSize: 10.5, color: c.t3),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _TaskGrid extends StatelessWidget {
  final AppState state;

  const _TaskGrid({required this.state});

  @override
  Widget build(BuildContext context) {
    final tasks = state.visibleTasks;
    if (tasks.isEmpty) {
      return const _Empty(label: '这个仓没有任务');
    }
    return _WallLayout(
      count: tasks.length,
      builder: (index, width) {
        final task = tasks[index];
        final expanded = state.expandedId == task.id;
        if (expanded) {
          return SizedBox(
            width: width,
            child: TaskCard(
              task: task,
              state: state,
              projectPath: state.project?.summary.path ?? '',
              expanded: true,
            ),
          );
        }
        return SizedBox(
          width: _cardWidthFor(context, width),
          height: _cardWidthFor(context, width) / Insets.cardAspect,
          child: TaskCard(
            task: task,
            state: state,
            projectPath: state.project?.summary.path ?? '',
            expanded: false,
          ),
        );
      },
    );
  }
}

class _ArtifactGrid extends StatelessWidget {
  final AppState state;
  final String kind;

  const _ArtifactGrid({required this.state, required this.kind});

  @override
  Widget build(BuildContext context) {
    final artifacts = state.artifactsOf(kind);
    if (artifacts.isEmpty) {
      return _Empty(label: '没有 ${artifactLabel(kind)} 条目');
    }
    return _WallLayout(
      count: artifacts.length,
      builder: (index, width) {
        final artifact = artifacts[index];
        final expanded = state.expandedArtifactId == artifact.id;
        if (expanded) {
          return SizedBox(
            width: width,
            child: MemoryCard(artifact: artifact, state: state, expanded: true),
          );
        }
        return SizedBox(
          width: _cardWidthFor(context, width),
          height: _cardWidthFor(context, width) / Insets.cardAspect,
          child: MemoryCard(artifact: artifact, state: state, expanded: false),
        );
      },
    );
  }
}

double _cardWidthFor(BuildContext context, double maxWidth) {
  final cols = math.max(1, ((maxWidth + Insets.gap) / (Insets.cardMinWidth + Insets.gap)).floor());
  return (maxWidth - Insets.gap * (cols - 1)) / cols;
}

/// 用 Wrap 代替 GridView：这样展开卡可以占满整行，且不会遮挡邻卡。
class _WallLayout extends StatelessWidget {
  final int count;
  final Widget Function(int index, double maxWidth) builder;

  const _WallLayout({required this.count, required this.builder});

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final maxWidth = constraints.maxWidth - Insets.pagePad * 2;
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
              for (var i = 0; i < count; i++) builder(i, maxWidth),
            ],
          ),
        );
      },
    );
  }
}

class TaskCard extends StatelessWidget {
  final WorkItem task;
  final AppState state;
  final String projectPath;
  final bool expanded;

  const TaskCard({
    super.key,
    required this.task,
    required this.state,
    required this.projectPath,
    required this.expanded,
  });

  Artifact? _artifact(String kind) {
    for (final a in task.artifacts) {
      if (a.kind == kind) return a;
    }
    return null;
  }

  String? get _dir {
    final prd = _artifact('prd');
    final any = prd ?? (task.artifacts.isNotEmpty ? task.artifacts.first : null);
    return any == null ? null : taskDirOf(projectPath, any.path);
  }

  /// task.json 不一定有 updatedAt，退回最近修改的文件时间。
  String? get _latestModified {
    String? best;
    for (final a in task.artifacts) {
      final m = a.modified;
      if (m != null && (best == null || m.compareTo(best) > 0)) best = m;
    }
    return best;
  }

  void _toggle() {
    if (expanded) {
      state.collapse();
      return;
    }
    state.toggleExpanded(task.id);
    final prd = _artifact('prd');
    if (prd != null) state.loadArtifact(prd);
  }

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final head = Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.only(top: 5),
          child: StatusDot(status: task.status),
        ),
        const SizedBox(width: 7),
        Expanded(
          child: Text(
            task.title,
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
      ],
    );

    final meta = Row(
      children: [
        Text(
          stageLabel(task.status),
          style: TextStyle(
            fontSize: 11.5,
            fontWeight: FontWeight.w600,
            color: switch (task.status) {
              'in_progress' => c.accent,
              'planning' => c.warnInk,
              'completed' => c.okInk,
              _ => c.t3,
            },
          ),
        ),
        const SizedBox(width: 8),
        Tag(
          label: relativeTime(task.updated ?? _latestModified),
          fg: c.t2,
          bg: c.surface2,
          border: c.borderStrong,
          onTap: () => openInExplorer(_dir ?? projectPath),
          tooltip: '最近变更 · 点击打开任务目录',
        ),
      ],
    );

    final dir = _dir;
    final pathLine = dir == null
        ? const SizedBox.shrink()
        : PathLabel(path: dir, maxChars: 36, hint: '单击复制任务目录 · 双击打开');

    if (expanded) {
      return HoverCard(
        expanded: true,
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            head,
            const SizedBox(height: 4),
            meta,
            const SizedBox(height: 4),
            pathLine,
            const SizedBox(height: 10),
            Container(
              padding: const EdgeInsets.only(top: 10),
              decoration: BoxDecoration(
                border: Border(top: BorderSide(color: c.border)),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Wrap(
                    spacing: 5,
                    runSpacing: 5,
                    children: [
                      for (final kind in const ['prd', 'design', 'implement', 'check'])
                        _fileChip(context, kind),
                    ],
                  ),
                  const SizedBox(height: 10),
                  _markdown(context),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      _TextButton(
                        label: '在文件管理器中打开',
                        icon: FluentIcons.folder_open,
                        onTap: () => openInExplorer(_dir ?? projectPath),
                      ),
                      const SizedBox(width: 8),
                      _TextButton(
                        label: '收起',
                        icon: FluentIcons.up,
                        onTap: () => state.collapse(),
                      ),
                      const Spacer(),
                      Text(
                        state.expandedArtifactId == null
                            ? '未选择文件'
                            : '来自真实文件，只读',
                        style: TextStyle(fontSize: 10.5, color: c.t3),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
      );
    }

    return HoverCard(
      onTap: _toggle,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          head,
          const SizedBox(height: 4),
          meta,
          const SizedBox(height: 2),
          pathLine,
          const SizedBox(height: 6),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                for (final kind in const ['prd', 'design', 'implement', 'check'])
                  Padding(
                    padding: const EdgeInsets.only(bottom: 2),
                    child: _fileRow(context, kind),
                  ),
              ],
            ),
          ),
          const SizedBox(height: 4),
          CardFoot(
            time: '',
            actions: [
              MiniAction(
                icon: FluentIcons.down,
                label: '展开',
                tooltip: '展开文件清单并渲染 Markdown',
                onTap: _toggle,
              ),
              const SizedBox(width: 4),
              MiniAction(
                icon: FluentIcons.folder_open,
                tooltip: '在文件管理器中打开任务目录',
                onTap: () => openInExplorer(_dir ?? projectPath),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _fileRow(BuildContext context, String kind) {
    final artifact = _artifact(kind);
    return FileRow(
      name: artifactLabel(kind),
      status: artifact == null ? 'missing' : 'ok',
      onTap: () {
        if (artifact == null) {
          state.toggleExpanded(task.id);
        } else {
          state.toggleExpanded(task.id);
          state.loadArtifact(artifact);
        }
      },
    );
  }

  Widget _fileChip(BuildContext context, String kind) {
    final c = AppColors.of(context);
    final artifact = _artifact(kind);
    final selected = artifact != null && state.expandedArtifactId == artifact.id;
    final exists = artifact != null;
    return MouseRegion(
      cursor: exists ? SystemMouseCursors.click : SystemMouseCursors.basic,
      child: GestureDetector(
        onTap: exists ? () => state.loadArtifact(artifact) : null,
        child: Container(
          height: 24,
          padding: const EdgeInsets.symmetric(horizontal: 8),
          decoration: BoxDecoration(
            color: selected ? c.accentSoft : c.surface2,
            border: Border.all(
              color: selected
                  ? c.accent
                  : (exists ? c.borderStrong : c.dangerLine),
            ),
            borderRadius: BorderRadius.circular(3),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 5,
                height: 5,
                decoration: BoxDecoration(
                  color: exists ? c.ok : c.danger,
                  shape: BoxShape.circle,
                ),
              ),
              const SizedBox(width: 6),
              Text(
                artifactLabel(kind),
                style: TextStyle(
                  fontFamily: 'Consolas',
                  fontSize: 11,
                  color: exists ? (selected ? c.accent : c.t1) : c.dangerInk,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _markdown(BuildContext context) {
    if (state.expandedArtifactId == null) {
      return Text(
        '点上面的文件查看内容',
        style: TextStyle(fontSize: 12, color: AppColors.of(context).t3),
      );
    }
    if (state.artifactLoading) {
      return const SizedBox(
        height: 80,
        child: Center(child: ProgressRing(strokeWidth: 2)),
      );
    }
    return MarkdownView(source: state.artifactText ?? '', maxHeight: 340);
  }
}

class _TextButton extends StatelessWidget {
  final String label;
  final IconData icon;
  final VoidCallback onTap;

  const _TextButton({required this.label, required this.icon, required this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      child: GestureDetector(
        onTap: onTap,
        child: Container(
          height: 26,
          padding: const EdgeInsets.symmetric(horizontal: 11),
          decoration: BoxDecoration(
            color: c.surface2,
            border: Border.all(color: c.borderStrong),
            borderRadius: BorderRadius.circular(4),
          ),
          child: Row(
            children: [
              Icon(icon, size: 12, color: c.t2),
              const SizedBox(width: 5),
              Text(label, style: TextStyle(fontSize: 11.5, color: c.t1)),
            ],
          ),
        ),
      ),
    );
  }
}

class MemoryCard extends StatelessWidget {
  final Artifact artifact;
  final AppState state;
  final bool expanded;

  const MemoryCard({
    super.key,
    required this.artifact,
    required this.state,
    required this.expanded,
  });

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final title = fileName(artifact.path);
    final kindLabel = switch (artifact.kind) {
      'spec' => '规范',
      'research' => 'research',
      'journal' => '日志',
      _ => artifact.kind,
    };

    void toggle() {
      if (expanded) {
        state.collapse();
      } else {
        state.toggleExpanded(artifact.id);
        state.loadArtifact(artifact);
      }
    }

    if (expanded) {
      return HoverCard(
        expanded: true,
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    title,
                    style: TextStyle(fontSize: 15, fontWeight: FontWeight.w600, color: c.t1),
                  ),
                ),
                Tag(
                  label: kindLabel,
                  fg: c.t2,
                  bg: c.surface2,
                  border: c.borderStrong,
                ),
              ],
            ),
            const SizedBox(height: 2),
            PathLabel(path: artifact.path, maxChars: 70),
            const SizedBox(height: 10),
            if (state.artifactLoading)
              const SizedBox(
                height: 90,
                child: Center(child: ProgressRing(strokeWidth: 2)),
              )
            else
              MarkdownView(source: state.artifactText ?? '', maxHeight: 320),
            const SizedBox(height: 10),
            Row(
              children: [
                _TextButton(
                  label: '在文件管理器中打开',
                  icon: FluentIcons.folder_open,
                  onTap: () => openInExplorer(artifact.path),
                ),
                const SizedBox(width: 8),
                _TextButton(label: '收起', icon: FluentIcons.up, onTap: () => state.collapse()),
              ],
            ),
          ],
        ),
      );
    }

    return HoverCard(
      onTap: toggle,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: Text(
                  title,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.w600,
                    height: 1.45,
                    color: c.t1,
                  ),
                ),
              ),
              const SizedBox(width: 6),
              Tag(
                label: kindLabel,
                fg: c.t2,
                bg: c.surface2,
                border: c.borderStrong,
                onTap: toggle,
              ),
            ],
          ),
          const SizedBox(height: 2),
          PathLabel(path: artifact.path, maxChars: 34),
          const Spacer(),
          Row(
            children: [
              Tag(
                label: '${artifact.bytes} B',
                fg: c.t2,
                bg: c.surface2,
                border: c.borderStrong,
              ),
              const SizedBox(width: 4),
              Expanded(
                child: Text(
                  relativeTime(artifact.modified),
                  textAlign: TextAlign.right,
                  style: TextStyle(fontSize: 11, color: c.t3),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          CardFoot(
            time: '',
            actions: [
              MiniAction(
                icon: FluentIcons.down,
                label: '展开',
                tooltip: '渲染 Markdown',
                onTap: toggle,
              ),
              const SizedBox(width: 4),
              MiniAction(
                icon: FluentIcons.folder_open,
                tooltip: '在文件管理器中打开',
                onTap: () => openInExplorer(artifact.path),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _Empty extends StatelessWidget {
  final String label;

  const _Empty({required this.label});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Center(
      child: Container(
        width: 420,
        padding: const EdgeInsets.all(26),
        decoration: BoxDecoration(
          color: c.surface,
          border: Border.all(color: c.border),
          borderRadius: BorderRadius.circular(Insets.cardRadius),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(label, style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: c.t1)),
            const SizedBox(height: 6),
            Text('该仓没有可展示的条目。', style: TextStyle(fontSize: 12.5, color: c.t2)),
          ],
        ),
      ),
    );
  }
}

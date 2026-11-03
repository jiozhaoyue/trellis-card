import 'package:fluent_ui/fluent_ui.dart';

import '../models.dart';
import '../state/app_state.dart';
import 'common.dart';
import 'tokens.dart';

const _maxLogLines = 12;

Future<void> showMigrationWizard(
  BuildContext context,
  AppState state,
  ProjectBrief project,
) {
  return showDialog<void>(
    context: context,
    builder: (_) => _MigrationWizard(state: state, project: project),
  );
}

Future<void> showRevertWizard(
  BuildContext context,
  AppState state,
  ProjectBrief project,
) {
  return showDialog<void>(
    context: context,
    builder: (_) => _RevertWizard(state: state, project: project),
  );
}

Future<void> showBatchMigrateWizard(BuildContext context, AppState state) {
  return showDialog<void>(
    context: context,
    builder: (_) => _BatchWizard(state: state),
  );
}

Widget migrationBadge(BuildContext context, AppState state, ProjectBrief project) {
  final m = state.migrationFor(project);
  if (m == null || m.state == 'none') return const SizedBox.shrink();
  final c = AppColors.of(context);
  final (label, fg, bg, border) = switch (m.state) {
    'applied' => ('已迁移', c.okInk, c.okBg, c.okLine),
    'partial' => ('迁移未完成', c.dangerInk, c.dangerBg, c.dangerLine),
    'reverted' => ('可再次迁移', c.t2, c.surface2, c.borderStrong),
    'prepared' || 'applying' || 'reverting' => (
      '迁移进行中',
      c.warnInk,
      c.warnBg,
      c.warnLine,
    ),
    _ => ('未知', c.t2, c.surface2, c.borderStrong),
  };
  return Tag(
    label: m.conflicts > 0 ? '$label · ${m.conflicts} 冲突' : label,
    fg: fg,
    bg: bg,
    border: border,
    tooltip: m.backupPath == null
        ? '迁移状态：${m.state}'
        : '迁移状态：${m.state}\n备份：${m.backupPath}',
  );
}

class _MigrationWizard extends StatefulWidget {
  final AppState state;
  final ProjectBrief project;

  const _MigrationWizard({required this.state, required this.project});

  @override
  State<_MigrationWizard> createState() => _MigrationWizardState();
}

class _MigrationWizardState extends State<_MigrationWizard> {
  MigrationPlan? _plan;
  MigrationResult? _result;
  String? _error;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final plan = await widget.state.planMigration(widget.project);
      if (mounted) setState(() => _plan = plan);
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    }
  }

  Future<void> _apply() async {
    final plan = _plan;
    if (plan == null) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final result = await widget.state.applyMigration(
        widget.project,
        planHash: plan.dryRunHash,
      );
      if (mounted) setState(() => _result = result);
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final plan = _plan;
    final result = _result;
    return ContentDialog(
      title: Text('迁移到 mini-trellis · ${widget.project.name}'),
      content: SizedBox(
        width: 620,
        height: 470,
        child: SingleChildScrollView(
          child: result != null
              ? _resultView(context, result)
              : plan != null
                  ? _planView(context, plan)
                  : _loadingView(context),
        ),
      ),
      actions: [
        Button(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: const Text('关闭'),
        ),
        if (plan != null && result == null)
          FilledButton(
            onPressed: _busy || !plan.migratable ? null : _apply,
            child: Text(_busy ? '迁移中…' : '开始迁移'),
          ),
      ],
    );
  }

  Widget _loadingView(BuildContext context) {
    final c = AppColors.of(context);
    if (_error != null) {
      return _ErrorBox(message: _error!);
    }
    return Row(
      children: [
        const SizedBox(
          width: 16,
          height: 16,
          child: ProgressRing(strokeWidth: 2),
        ),
        const SizedBox(width: 10),
        Text('正在运行官方 dry-run…', style: TextStyle(fontSize: 12, color: c.t2)),
      ],
    );
  }

  Widget _planView(BuildContext context, MigrationPlan plan) {
    final c = AppColors.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _kv(context, '生态', '${plan.ecosystem} · mini-trellis ${plan.toolVersion}'),
        _kv(
          context,
          '自动快照',
          '${plan.snapshotFiles} 个文件 / ${_bytes(plan.snapshotBytes)}'
              '（敏感文件排除 ${plan.excludedSensitive} 个）',
        ),
        _kv(
          context,
          '任务归并',
          '${plan.tasks.converged} 个（活跃 ${plan.tasks.active}，归档 ${plan.tasks.archived}）'
              '；离开主题的任务根文件 ${plan.tasks.rootFilesLeft} 个',
        ),
        const SizedBox(height: 8),
        _SectionTitle('将删除 ${plan.deletes.length} 项'),
        _pathList(context, plan.deletes, c.dangerInk),
        if (plan.replaces.isNotEmpty) ...[
          const SizedBox(height: 8),
          _SectionTitle('将替换'),
          _pathList(context, plan.replaces, c.warnInk),
        ],
        if (plan.hostUpdates.isNotEmpty) ...[
          const SizedBox(height: 8),
          _SectionTitle('宿主配置更新'),
          _pathList(context, plan.hostUpdates, c.warnInk),
        ],
        for (final warning in plan.warnings) ...[
          const SizedBox(height: 8),
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(FluentIcons.warning, size: 14, color: c.warnInk),
              const SizedBox(width: 6),
              Expanded(
                child: Text(
                  warning,
                  style: TextStyle(fontSize: 11.5, height: 1.5, color: c.warnInk),
                ),
              ),
            ],
          ),
        ],
        if (plan.blockedReason != null) ...[
          const SizedBox(height: 8),
          _ErrorBox(message: '不可迁移：${plan.blockedReason}'),
        ],
        if (_error != null) ...[
          const SizedBox(height: 8),
          _ErrorBox(message: _error!),
        ],
        const SizedBox(height: 10),
        Text(
          '迁移前会自动把 .trellis、AGENTS.md 与宿主配置快照到中控目录；'
          '迁移后可在此处或 CLI 执行无损回滚。',
          style: TextStyle(fontSize: 11, height: 1.55, color: c.t3),
        ),
      ],
    );
  }

  Widget _resultView(BuildContext context, MigrationResult result) {
    final c = AppColors.of(context);
    final status = widget.state.migrationFor(widget.project);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Icon(
              result.state == 'applied' ? FluentIcons.accept : FluentIcons.warning,
              size: 16,
              color: result.state == 'applied' ? c.okInk : c.warnInk,
            ),
            const SizedBox(width: 7),
            Text(
              result.state == 'applied' ? '迁移完成' : '迁移未完成：${result.state}',
              style: TextStyle(
                fontSize: 14,
                fontWeight: FontWeight.w600,
                color: result.state == 'applied' ? c.okInk : c.warnInk,
              ),
            ),
          ],
        ),
        const SizedBox(height: 8),
        _kv(context, '迁移 ID', result.migrationId),
        _kv(context, '退出码', '${result.exitCode}'),
        _kv(
          context,
          '校验',
          '${result.verify.ok ? "通过" : "失败"} · 检查 ${result.verify.checked} 项',
        ),
        if (status?.backupPath != null) _kv(context, '备份', status!.backupPath!),
        if (result.conflicts.isNotEmpty) ...[
          const SizedBox(height: 8),
          _SectionTitle('冲突保全 ${result.conflicts.length} 项'),
          _pathList(context, result.conflicts, c.warnInk),
        ],
        for (final note in result.verify.notes) ...[
          const SizedBox(height: 4),
          Text('· $note', style: TextStyle(fontSize: 11, color: c.t2)),
        ],
        if (result.stderrTail.trim().isNotEmpty) ...[
          const SizedBox(height: 8),
          _SectionTitle('stderr'),
          _mono(context, result.stderrTail),
        ],
        if (_error != null) ...[
          const SizedBox(height: 8),
          _ErrorBox(message: _error!),
        ],
      ],
    );
  }
}

class _RevertWizard extends StatefulWidget {
  final AppState state;
  final ProjectBrief project;

  const _RevertWizard({required this.state, required this.project});

  @override
  State<_RevertWizard> createState() => _RevertWizardState();
}

class _RevertWizardState extends State<_RevertWizard> {
  MigrationStatus? _status;
  MigrationResult? _result;
  String? _error;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final local = widget.state.migrationFor(widget.project);
    if (local != null) {
      setState(() => _status = local);
      return;
    }
    try {
      final raw = await widget.state.mcp.migrateStatus(widget.project.path);
      if (mounted) setState(() => _status = MigrationStatus.fromJson(raw));
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    }
  }

  Future<void> _revert() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final result = await widget.state.revertMigration(widget.project);
      if (mounted) setState(() => _result = result);
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final status = _status;
    final result = _result;
    final canRevert = status?.canRevert ?? false;
    return ContentDialog(
      title: Text('回滚到 Trellis · ${widget.project.name}'),
      content: SizedBox(
        width: 600,
        height: 390,
        child: SingleChildScrollView(
          child: result != null
              ? Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Icon(FluentIcons.accept, size: 16, color: c.okInk),
                        const SizedBox(width: 7),
                        Text(
                          '回滚完成',
                          style: TextStyle(
                            fontSize: 14,
                            fontWeight: FontWeight.w600,
                            color: c.okInk,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    _kv(context, '迁移 ID', result.migrationId),
                    _kv(
                      context,
                      '校验',
                      '${result.verify.ok ? "通过" : "失败"} · 检查 ${result.verify.checked} 项',
                    ),
                    if (result.conflicts.isNotEmpty) ...[
                      const SizedBox(height: 8),
                      _SectionTitle('冲突保全 ${result.conflicts.length} 项'),
                      _pathList(context, result.conflicts, c.warnInk),
                    ],
                    for (final note in result.verify.notes) ...[
                      const SizedBox(height: 4),
                      Text('· $note', style: TextStyle(fontSize: 11, color: c.t2)),
                    ],
                  ],
                )
              : Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (status == null && _error == null)
                      const ProgressRing(strokeWidth: 2)
                    else if (status != null) ...[
                      _kv(context, '状态', status.state),
                      _kv(context, '迁移 ID', status.migrationId ?? '-'),
                      _kv(context, '冲突', '${status.conflicts}'),
                      if (status.backupPath != null)
                        _kv(context, '备份', status.backupPath!),
                      const SizedBox(height: 10),
                      Text(
                        '回滚按文件三方比对：迁移前被删除/改写的文件会恢复；'
                        '迁移后新建且未改的文件会移除；迁移后被编辑的文件不会覆盖，'
                        '而是移入 conflicts 目录并在报告中逐条列出。',
                        style: TextStyle(fontSize: 11.5, height: 1.6, color: c.t2),
                      ),
                      if (!canRevert) ...[
                        const SizedBox(height: 8),
                        _ErrorBox(message: '该项目当前没有可回滚的快照。'),
                      ],
                    ],
                    if (_error != null) ...[
                      const SizedBox(height: 8),
                      _ErrorBox(message: _error!),
                    ],
                  ],
                ),
        ),
      ),
      actions: [
        Button(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: const Text('关闭'),
        ),
        if (result == null)
          FilledButton(
            onPressed: _busy || !canRevert ? null : _revert,
            child: Text(_busy ? '回滚中…' : '确认回滚'),
          ),
      ],
    );
  }
}

class _BatchWizard extends StatefulWidget {
  final AppState state;

  const _BatchWizard({required this.state});

  @override
  State<_BatchWizard> createState() => _BatchWizardState();
}

class _BatchWizardState extends State<_BatchWizard> {
  late final List<ProjectBrief> _candidates;
  late final Set<String> _selected;
  List<BatchReport>? _reports;
  String? _error;
  bool _running = false;

  @override
  void initState() {
    super.initState();
    _candidates = widget.state.batchCandidates;
    _selected = _candidates.map((p) => p.id).toSet();
  }

  Future<void> _run() async {
    final chosen = _candidates.where((p) => _selected.contains(p.id)).toList();
    if (chosen.isEmpty) return;
    setState(() {
      _running = true;
      _error = null;
    });
    try {
      final reports = await widget.state.batchMigrate(chosen);
      if (mounted) setState(() => _reports = reports);
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _running = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final reports = _reports;
    return ContentDialog(
      title: const Text('批量迁移到 mini-trellis'),
      content: SizedBox(
        width: 640,
        height: 460,
        child: AnimatedBuilder(
          animation: widget.state,
          builder: (context, _) {
            if (reports != null) {
              return _reportView(context, reports);
            }
            return Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  '逐仓串行执行：每仓先预览、再强制快照、再调用官方 migrate。'
                  '任一仓失败立即停止，已完成仓仍可单独回滚。',
                  style: TextStyle(fontSize: 11.5, height: 1.6, color: c.t2),
                ),
                const SizedBox(height: 10),
                if (_candidates.isEmpty)
                  Text('没有可迁移的 Trellis 仓。', style: TextStyle(fontSize: 12, color: c.t3))
                else
                  Expanded(
                    child: SingleChildScrollView(
                      child: Column(
                        children: [
                          for (final p in _candidates)
                            Checkbox(
                              checked: _selected.contains(p.id),
                              onChanged: _running
                                  ? null
                                  : (v) => setState(() {
                                        if (v == true) {
                                          _selected.add(p.id);
                                        } else {
                                          _selected.remove(p.id);
                                        }
                                      }),
                              content: Row(
                                children: [
                                  Expanded(
                                    child: Text(
                                      p.name,
                                      maxLines: 1,
                                      overflow: TextOverflow.ellipsis,
                                      style: TextStyle(fontSize: 12, color: c.t1),
                                    ),
                                  ),
                                  Text(
                                    '${p.tasksActive} 任务 · ${p.ecosystem}',
                                    style: TextStyle(fontSize: 10.5, color: c.t3),
                                  ),
                                ],
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                if (_running) ...[
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      const SizedBox(
                        width: 14,
                        height: 14,
                        child: ProgressRing(strokeWidth: 2),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          widget.state.migrateProgress ?? '执行中…',
                          style: TextStyle(fontSize: 11.5, color: c.accent),
                        ),
                      ),
                    ],
                  ),
                ],
                if (_error != null) ...[
                  const SizedBox(height: 8),
                  _ErrorBox(message: _error!),
                ],
              ],
            );
          },
        ),
      ),
      actions: [
        Button(
          onPressed: _running ? null : () => Navigator.of(context).pop(),
          child: Text(reports == null ? '取消' : '关闭'),
        ),
        if (reports == null)
          FilledButton(
            onPressed: _running || _selected.isEmpty ? null : _run,
            child: Text(_running ? '迁移中…' : '迁移选中的 ${_selected.length} 个仓'),
          ),
      ],
    );
  }

  Widget _reportView(BuildContext context, List<BatchReport> reports) {
    final c = AppColors.of(context);
    final ok = reports.where((r) => r.ok).length;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          '完成 $ok / ${reports.length}',
          style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: c.t1),
        ),
        const SizedBox(height: 8),
        for (final r in reports)
          Padding(
            padding: const EdgeInsets.only(bottom: 5),
            child: Row(
              children: [
                Icon(
                  r.ok ? FluentIcons.accept : FluentIcons.error,
                  size: 13,
                  color: r.ok ? c.okInk : c.dangerInk,
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    r.project,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: 11.5, color: c.t1),
                  ),
                ),
                Text(r.message, style: TextStyle(fontSize: 10.5, color: c.t2)),
              ],
            ),
          ),
        const SizedBox(height: 8),
        Text(
          '批量已停止于首个失败仓；已完成仓可在项目卡片上单独回滚。',
          style: TextStyle(fontSize: 11, color: c.t3),
        ),
      ],
    );
  }
}

class _SectionTitle extends StatelessWidget {
  final String text;

  const _SectionTitle(this.text);

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Text(
        text,
        style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w600, color: c.t2),
      ),
    );
  }
}

Widget _kv(BuildContext context, String key, String value) {
  final c = AppColors.of(context);
  return Padding(
    padding: const EdgeInsets.only(bottom: 6),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SizedBox(
          width: 96,
          child: Text(key, style: TextStyle(fontSize: 11.5, color: c.t3)),
        ),
        Expanded(
          child: Text(
            value,
            style: TextStyle(
              fontSize: 11.5,
              height: 1.5,
              color: c.t1,
              fontFamily: 'Consolas',
            ),
          ),
        ),
      ],
    ),
  );
}

Widget _pathList(BuildContext context, List<String> paths, Color color) {
  final c = AppColors.of(context);
  return Container(
    width: double.infinity,
    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
    decoration: BoxDecoration(
      color: c.surface2,
      border: Border.all(color: c.border),
      borderRadius: BorderRadius.circular(4),
    ),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        for (final path in paths.take(_maxLogLines))
          Padding(
            padding: const EdgeInsets.only(bottom: 2),
            child: Text(
              path,
              style: TextStyle(
                fontFamily: 'Consolas',
                fontSize: 10.5,
                color: color,
              ),
            ),
          ),
        if (paths.length > _maxLogLines)
          Text(
            '… 其余 ${paths.length - _maxLogLines} 项',
            style: TextStyle(fontSize: 10.5, color: c.t3),
          ),
      ],
    ),
  );
}

Widget _mono(BuildContext context, String text) {
  final c = AppColors.of(context);
  return Container(
    width: double.infinity,
    padding: const EdgeInsets.all(8),
    decoration: BoxDecoration(
      color: c.surface2,
      border: Border.all(color: c.border),
      borderRadius: BorderRadius.circular(4),
    ),
    child: Text(
      text.length > 2000 ? text.substring(text.length - 2000) : text,
      style: TextStyle(fontFamily: 'Consolas', fontSize: 10.5, color: c.t2),
    ),
  );
}

class _ErrorBox extends StatelessWidget {
  final String message;

  const _ErrorBox({required this.message});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(8),
      decoration: BoxDecoration(
        color: c.dangerBg,
        border: Border.all(color: c.dangerLine),
        borderRadius: BorderRadius.circular(4),
      ),
      child: Text(
        message,
        style: TextStyle(fontSize: 11.5, height: 1.5, color: c.dangerInk),
      ),
    );
  }
}

String _bytes(int value) {
  if (value < 1024) return '$value B';
  if (value < 1024 * 1024) return '${(value / 1024).toStringAsFixed(1)} KB';
  return '${(value / 1024 / 1024).toStringAsFixed(2)} MB';
}

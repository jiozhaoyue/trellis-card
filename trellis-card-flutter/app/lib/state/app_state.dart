import 'dart:convert';
import 'dart:io';

import 'package:flutter/widgets.dart';

import '../data/config_store.dart';
import '../data/mcp_client.dart';
import '../models.dart';

enum WallView { projects, tasks, settings, anomalies }

enum SortMode { recent, anomalies, tasks, manual }

class AppState extends ChangeNotifier {
  UiConfig config;
  final McpClient mcp = McpClient();
  final ValueNotifier<String> themeModeNotifier;
  final TextEditingController searchController = TextEditingController();

  Workspace? workspace;
  ProjectDetail? project;
  WorkItem? selectedItem;
  String? error;
  bool busy = false;
  bool scanning = false;
  bool ready = false;
  String query = '';
  DateTime? lastRefresh;

  Map<String, MigrationStatus> migrations = {};
  bool migrating = false;
  String? migrateProgress;

  WallView view = WallView.projects;
  SortMode sort = SortMode.recent;
  String tab = 'tasks';
  final Map<String, int> manualOrder = {};

  String? expandedId;
  String? expandedArtifactId;
  String? artifactText;
  bool artifactLoading = false;

  AppState(this.config)
      : themeModeNotifier = ValueNotifier(config.themeMode);

  Future<void> init() => _connect();

  Future<void> reconnect() async {
    ready = false;
    error = null;
    notifyListeners();
    await _connect();
  }

  Future<void> _connect() async {
    try {
      await mcp.start(
        config.mcpPath,
        config.dbPath,
        environment: {
          ...Platform.environment,
          if (config.miniTrellisPath.trim().isNotEmpty)
            'TCARD_MINI_TRELLIS': config.miniTrellisPath.trim(),
        },
      );
      ready = true;
      await refresh();
      await loadMigrations();
    } catch (e) {
      ready = false;
      error = '无法连接 MCP：$e\n路径：${config.mcpPath}';
      notifyListeners();
    }
  }

  Future<void> refresh() async {
    if (!ready) return;
    busy = true;
    error = null;
    notifyListeners();
    try {
      // GUI 看全量：budget = 0 表示不按 AI 预算裁剪。
      final raw = await mcp.listMachine(budget: 0);
      final view = LayerView<Workspace>.fromJson(raw, Workspace.fromJson);
      workspace = view.data;
      lastRefresh = DateTime.now();
      final current = project?.summary.path;
      if (current != null) {
        await _loadProject(current);
      }
    } catch (e) {
      error = '读取机器层失败：$e';
    }
    busy = false;
    notifyListeners();
  }

  Future<void> openProject(ProjectBrief brief, {String? tab}) async {
    view = WallView.tasks;
    this.tab = tab ?? 'tasks';
    expandedId = null;
    expandedArtifactId = null;
    artifactText = null;
    busy = true;
    error = null;
    notifyListeners();
    await _loadProject(brief.path);
    busy = false;
    notifyListeners();
  }

  Future<void> _loadProject(String path) async {
    try {
      final raw = await mcp.listProject(path, budget: 0);
      project = ProjectDetail.fromLayer(raw);
      selectedItem = null;
    } catch (e) {
      error = '读取项目失败：$e';
    }
  }

  void goProjects() {
    view = WallView.projects;
    project = null;
    selectedItem = null;
    expandedId = null;
    expandedArtifactId = null;
    artifactText = null;
    notifyListeners();
  }

  void goSettings() {
    view = WallView.settings;
    expandedId = null;
    expandedArtifactId = null;
    notifyListeners();
  }

  void goAnomalies() {
    view = WallView.anomalies;
    expandedId = null;
    expandedArtifactId = null;
    notifyListeners();
  }

  void setSort(SortMode mode) {
    sort = mode;
    notifyListeners();
  }

  void setTab(String value) {
    tab = value;
    collapse();
  }

  void setQuery(String value) {
    query = value;
    notifyListeners();
  }

  void setThemeMode(String mode) {
    config.themeMode = mode;
    themeModeNotifier.value = mode;
    ConfigStore.save(config);
    notifyListeners();
  }

  void toggleExpanded(String id) {
    expandedId = expandedId == id ? null : id;
    expandedArtifactId = null;
    artifactText = null;
    expandedArtifactId = id;
    notifyListeners();
  }

  void collapse() {
    expandedId = null;
    expandedArtifactId = null;
    artifactText = null;
    notifyListeners();
  }

  Future<void> loadArtifact(Artifact artifact) async {
    expandedArtifactId = artifact.id;
    artifactText = null;
    artifactLoading = true;
    notifyListeners();
    try {
      artifactText = await mcp.pointer(artifact.id, context: 200);
    } catch (e) {
      artifactText = '读取失败：$e';
    }
    artifactLoading = false;
    notifyListeners();
  }

  void moveProject(String path, int index) {
    manualOrder[path] = index;
    sort = SortMode.manual;
    notifyListeners();
  }

  Future<void> scanAll() async {
    if (scanning) return;
    scanning = true;
    error = null;
    notifyListeners();
    try {
      final process = await Process.start(config.cliPath, [
        '--db',
        config.dbPath,
        'scan',
        '--all',
      ]);
      final code = await process.exitCode;
      if (code != 0) {
        final stderrText = await process.stderr.transform(utf8.decoder).join();
        error = '扫描失败（退出码 $code）：$stderrText';
      } else {
        await refresh();
        await loadMigrations();
      }
    } catch (e) {
      error = '无法启动扫描：$e\n路径：${config.cliPath}';
    }
    scanning = false;
    notifyListeners();
  }

  Future<void> loadMigrations() async {
    if (!ready) return;
    try {
      final raw = await mcp.migrateList();
      final list = (raw['migrations'] as List? ?? const [])
          .map((e) => MigrationStatus.fromJson((e as Map).cast<String, dynamic>()))
          .toList();
      migrations = {for (final m in list) m.projectId: m};
      notifyListeners();
    } catch (_) {
      // Migration state is supplementary; a failure must not break the wall.
    }
  }

  MigrationStatus? migrationFor(ProjectBrief project) => migrations[project.id];

  List<ProjectBrief> get batchCandidates => visibleProjects.where((p) {
    final eco = p.ecosystem == 'trellis' || p.ecosystem == 'both';
    final state = migrationFor(p)?.state ?? 'none';
    return eco && (state == 'none' || state == 'reverted');
  }).toList();

  Future<MigrationPlan> planMigration(ProjectBrief project) async =>
      MigrationPlan.fromJson(await mcp.migratePlan(project.path));

  Future<MigrationResult> applyMigration(
    ProjectBrief project, {
    required String planHash,
    bool allowDirty = false,
  }) async {
    migrating = true;
    migrateProgress = '正在迁移 ${project.name}…';
    notifyListeners();
    try {
      final raw = await mcp.migrateApply(
        project.path,
        planHash: planHash,
        allowDirty: allowDirty,
      );
      final result = MigrationResult.fromJson(raw);
      await refresh();
      await loadMigrations();
      return result;
    } finally {
      migrating = false;
      migrateProgress = null;
      notifyListeners();
    }
  }

  Future<MigrationResult> revertMigration(ProjectBrief project) async {
    migrating = true;
    migrateProgress = '正在回滚 ${project.name}…';
    notifyListeners();
    try {
      final raw = await mcp.migrateRevert(project.path);
      final result = MigrationResult.fromJson(raw);
      await refresh();
      await loadMigrations();
      return result;
    } finally {
      migrating = false;
      migrateProgress = null;
      notifyListeners();
    }
  }

  Future<List<BatchReport>> batchMigrate(List<ProjectBrief> projects) async {
    final out = <BatchReport>[];
    migrating = true;
    notifyListeners();
    try {
      for (var i = 0; i < projects.length; i++) {
        final p = projects[i];
        migrateProgress = '(${i + 1}/${projects.length}) ${p.name} · 预览';
        notifyListeners();
        try {
          final plan = await planMigration(p);
          if (!plan.migratable) {
            out.add(BatchReport(
              project: p.name,
              ok: false,
              message: plan.blockedReason ?? '不可迁移',
            ));
            break;
          }
          migrateProgress = '(${i + 1}/${projects.length}) ${p.name} · 迁移';
          notifyListeners();
          final result = MigrationResult.fromJson(
            await mcp.migrateApply(p.path, planHash: plan.dryRunHash),
          );
          final ok = result.state == 'applied';
          out.add(BatchReport(
            project: p.name,
            ok: ok,
            message: '${result.state}（校验${result.verify.ok ? "通过" : "失败"}）',
          ));
          if (!ok) break;
        } catch (e) {
          out.add(BatchReport(project: p.name, ok: false, message: '$e'));
          break;
        }
      }
    } finally {
      migrating = false;
      migrateProgress = null;
      notifyListeners();
      await refresh();
      await loadMigrations();
    }
    return out;
  }

  Future<void> setMiniTrellisPath(String path) async {
    config.miniTrellisPath = path.trim();
    await ConfigStore.save(config);
    notifyListeners();
    await reconnect();
  }

  Future<String> pointer(String stableId, {int context = 40}) =>
      mcp.pointer(stableId, context: context);

  // ── 派生数据 ──────────────────────────────────────────────

  List<ProjectBrief> get visibleProjects {
    final all = workspace?.projects ?? const <ProjectBrief>[];
    final q = query.trim().toLowerCase();
    final list = q.isEmpty
        ? List<ProjectBrief>.from(all)
        : all
            .where((p) =>
                p.name.toLowerCase().contains(q) ||
                p.path.toLowerCase().contains(q) ||
                p.ecosystem.toLowerCase().contains(q))
            .toList();
    switch (sort) {
      case SortMode.anomalies:
        list.sort((a, b) => b.anomalies.compareTo(a.anomalies));
      case SortMode.tasks:
        list.sort((a, b) => b.tasksActive.compareTo(a.tasksActive));
      case SortMode.manual:
        list.sort((a, b) =>
            (manualOrder[a.path] ?? 1 << 30).compareTo(manualOrder[b.path] ?? 1 << 30));
      case SortMode.recent:
        list.sort((a, b) => (b.lastActivity ?? '').compareTo(a.lastActivity ?? ''));
    }
    return list;
  }

  List<WorkItem> get visibleTasks {
    final items = project?.workItems ?? const <WorkItem>[];
    final q = query.trim().toLowerCase();
    final list = q.isEmpty
        ? List<WorkItem>.from(items)
        : items.where((t) => t.title.toLowerCase().contains(q)).toList();
    switch (sort) {
      case SortMode.tasks:
        list.sort((a, b) => a.status.compareTo(b.status));
      case SortMode.anomalies:
        list.sort((a, b) => a.title.compareTo(b.title));
      case SortMode.manual:
      case SortMode.recent:
        list.sort((a, b) => (b.updated ?? '').compareTo(a.updated ?? ''));
    }
    return list;
  }

  List<Artifact> artifactsOf(String kind) {
    final all = project?.artifacts ?? const <Artifact>[];
    final q = query.trim().toLowerCase();
    return all
        .where((a) => a.kind == kind)
        .where((a) => q.isEmpty || a.path.toLowerCase().contains(q))
        .toList();
  }

  List<AnomalyRow> get anomalyRows {
    final rows = <AnomalyRow>[];
    for (final p in workspace?.projects ?? const <ProjectBrief>[]) {
      for (final kind in p.anomalyKinds) {
        rows.add(AnomalyRow(project: p, kind: kind));
      }
    }
    return rows;
  }

  @override
  void dispose() {
    mcp.dispose();
    themeModeNotifier.dispose();
    searchController.dispose();
    super.dispose();
  }
}

class AnomalyRow {
  final ProjectBrief project;
  final String kind;

  const AnomalyRow({required this.project, required this.kind});
}

class WorkspaceStats {
  final int projects;
  final int mirrors;
  final int activeTasks;
  final int anomalies;

  const WorkspaceStats({
    this.projects = 0,
    this.mirrors = 0,
    this.activeTasks = 0,
    this.anomalies = 0,
  });

  factory WorkspaceStats.fromJson(Map<String, dynamic> j) => WorkspaceStats(
    projects: _int(j['projects']),
    mirrors: _int(j['mirrors']),
    activeTasks: _int(j['active_tasks']),
    anomalies: _int(j['anomalies']),
  );
}

class ProjectBrief {
  final String id;
  final String name;
  final String path;
  final String ecosystem;
  final double confidence;
  final bool isMirror;
  final String? lastActivity;
  final int tasksActive;
  final int specs;
  final int research;
  final int anomalies;
  final List<String> anomalyKinds;

  const ProjectBrief({
    required this.id,
    required this.name,
    required this.path,
    required this.ecosystem,
    this.confidence = 1,
    this.isMirror = false,
    this.lastActivity,
    this.tasksActive = 0,
    this.specs = 0,
    this.research = 0,
    this.anomalies = 0,
    this.anomalyKinds = const [],
  });

  factory ProjectBrief.fromJson(Map<String, dynamic> j) => ProjectBrief(
    id: j['id'] as String? ?? '',
    name: j['name'] as String? ?? '',
    path: j['path'] as String? ?? '',
    ecosystem: j['ecosystem'] as String? ?? 'unknown',
    confidence: (j['confidence'] as num?)?.toDouble() ?? 1,
    isMirror: j['is_mirror'] as bool? ?? false,
    lastActivity: j['last_activity'] as String?,
    tasksActive: _int(j['tasks_active']),
    specs: _int(j['specs']),
    research: _int(j['research']),
    anomalies: _int(j['anomalies']),
    anomalyKinds: (j['anomaly_kinds'] as List?)?.cast<String>() ?? const [],
  );
}

class Workspace {
  final String hostname;
  final String os;
  final String generatedAt;
  final List<ProjectBrief> projects;
  final WorkspaceStats stats;

  const Workspace({
    required this.hostname,
    required this.os,
    required this.generatedAt,
    required this.projects,
    required this.stats,
  });

  factory Workspace.fromJson(Map<String, dynamic> j) => Workspace(
    hostname: j['hostname'] as String? ?? '',
    os: j['os'] as String? ?? '',
    generatedAt: j['generated_at'] as String? ?? '',
    projects: (j['projects'] as List? ?? const [])
        .map((e) => ProjectBrief.fromJson(e as Map<String, dynamic>))
        .toList(),
    stats: WorkspaceStats.fromJson(
      (j['stats'] as Map?)?.cast<String, dynamic>() ?? const {},
    ),
  );
}

class Artifact {
  final String id;
  final String kind;
  final String path;
  final String? anchor;
  final int bytes;
  final String? modified;

  const Artifact({
    required this.id,
    required this.kind,
    required this.path,
    this.anchor,
    this.bytes = 0,
    this.modified,
  });

  factory Artifact.fromJson(Map<String, dynamic> j) {
    final pointer = (j['pointer'] as Map?)?.cast<String, dynamic>() ?? const {};
    return Artifact(
      id: j['id'] as String? ?? '',
      kind: j['kind'] as String? ?? 'other',
      path: pointer['path'] as String? ?? '',
      anchor: pointer['anchor'] as String?,
      bytes: _int(j['bytes']),
      modified: j['modified'] as String?,
    );
  }
}

class WorkItem {
  final String id;
  final String title;
  final String status;
  final String? assignee;
  final String? created;
  final String? updated;
  final List<Artifact> artifacts;

  const WorkItem({
    required this.id,
    required this.title,
    required this.status,
    this.assignee,
    this.created,
    this.updated,
    this.artifacts = const [],
  });

  factory WorkItem.fromJson(Map<String, dynamic> j) => WorkItem(
    id: j['id'] as String? ?? '',
    title: j['title'] as String? ?? '',
    status: j['status'] as String? ?? 'unknown',
    assignee: j['assignee'] as String?,
    created: j['created'] as String?,
    updated: j['updated'] as String?,
    artifacts: (j['artifacts'] as List? ?? const [])
        .map((e) => Artifact.fromJson(e as Map<String, dynamic>))
        .toList(),
  );
}

class AnomalyInfo {
  final String kind;
  final String message;
  final String? path;

  const AnomalyInfo({required this.kind, required this.message, this.path});

  factory AnomalyInfo.fromJson(Map<String, dynamic> j) {
    final pointer = (j['pointer'] as Map?)?.cast<String, dynamic>();
    return AnomalyInfo(
      kind: j['kind'] as String? ?? 'unknown',
      message: j['message'] as String? ?? '',
      path: pointer?['path'] as String?,
    );
  }
}

class ProjectDetail {
  final ProjectBrief summary;
  final List<WorkItem> workItems;
  final List<Artifact> artifacts;
  final List<AnomalyInfo> anomalies;
  final int tokenEstimate;
  final int budget;
  final bool truncated;

  const ProjectDetail({
    required this.summary,
    this.workItems = const [],
    this.artifacts = const [],
    this.anomalies = const [],
    this.tokenEstimate = 0,
    this.budget = 0,
    this.truncated = false,
  });

  factory ProjectDetail.fromLayer(Map<String, dynamic> view) {
    final data = (view['data'] as Map?)?.cast<String, dynamic>() ?? const {};
    final summary =
        (data['summary'] as Map?)?.cast<String, dynamic>() ?? const {};
    final counts =
        (summary['counts'] as Map?)?.cast<String, dynamic>() ?? const {};
    return ProjectDetail(
      summary: ProjectBrief(
        id: summary['id'] as String? ?? '',
        name: summary['name'] as String? ?? '',
        path: summary['path'] as String? ?? '',
        ecosystem: summary['ecosystem'] as String? ?? 'unknown',
        confidence: (summary['confidence'] as num?)?.toDouble() ?? 1,
        isMirror: summary['is_mirror'] as bool? ?? false,
        lastActivity: summary['last_activity'] as String?,
        tasksActive: _int(counts['tasks_active']),
        specs: _int(counts['specs']),
        research: _int(counts['research']),
        anomalies: (summary['anomalies'] as List?)?.length ?? 0,
        anomalyKinds: const [],
      ),
      workItems: (data['work_items'] as List? ?? const [])
          .map((e) => WorkItem.fromJson(e as Map<String, dynamic>))
          .toList(),
      artifacts: (data['artifacts'] as List? ?? const [])
          .map((e) => Artifact.fromJson(e as Map<String, dynamic>))
          .toList(),
      anomalies: (summary['anomalies'] as List? ?? const [])
          .map((e) => AnomalyInfo.fromJson(e as Map<String, dynamic>))
          .toList(),
      tokenEstimate: _int(view['token_estimate']),
      budget: _int(view['budget']),
      truncated: view['truncated'] as bool? ?? false,
    );
  }
}

class LayerView<T> {
  final T data;
  final int tokenEstimate;
  final int budget;
  final bool truncated;
  final int omitted;

  const LayerView({
    required this.data,
    this.tokenEstimate = 0,
    this.budget = 0,
    this.truncated = false,
    this.omitted = 0,
  });

  factory LayerView.fromJson(
    Map<String, dynamic> j,
    T Function(Map<String, dynamic>) parse,
  ) {
    final data = (j['data'] as Map?)?.cast<String, dynamic>() ?? const {};
    return LayerView<T>(
      data: parse(data),
      tokenEstimate: _int(j['token_estimate']),
      budget: _int(j['budget']),
      truncated: j['truncated'] as bool? ?? false,
      omitted: _int(j['omitted']),
    );
  }
}

int _int(Object? v) => (v as num?)?.toInt() ?? 0;

class MigrationStatus {
  final String projectId;
  final String? migrationId;
  final String state;
  final String? createdAt;
  final bool canApply;
  final bool canRevert;
  final int conflicts;
  final String? backupPath;

  const MigrationStatus({
    required this.projectId,
    this.migrationId,
    this.state = 'none',
    this.createdAt,
    this.canApply = false,
    this.canRevert = false,
    this.conflicts = 0,
    this.backupPath,
  });

  factory MigrationStatus.fromJson(Map<String, dynamic> j) => MigrationStatus(
    projectId: j['project_id'] as String? ?? '',
    migrationId: j['migration_id'] as String?,
    state: j['state'] as String? ?? 'none',
    createdAt: j['created_at'] as String?,
    canApply: j['can_apply'] as bool? ?? false,
    canRevert: j['can_revert'] as bool? ?? false,
    conflicts: _int(j['conflicts']),
    backupPath: j['backup_path'] as String?,
  );
}

class MigrationTaskSummary {
  final int converged;
  final int active;
  final int archived;
  final int rootFilesLeft;

  const MigrationTaskSummary({
    this.converged = 0,
    this.active = 0,
    this.archived = 0,
    this.rootFilesLeft = 0,
  });

  factory MigrationTaskSummary.fromJson(Map<String, dynamic> j) =>
      MigrationTaskSummary(
        converged: _int(j['converged']),
        active: _int(j['active']),
        archived: _int(j['archived']),
        rootFilesLeft: _int(j['root_files_left']),
      );
}

class MigrationPlan {
  final String projectId;
  final String projectPath;
  final String ecosystem;
  final bool migratable;
  final String? blockedReason;
  final String toolVersion;
  final String dryRunHash;
  final List<String> deletes;
  final List<String> replaces;
  final List<String> hostUpdates;
  final MigrationTaskSummary tasks;
  final int snapshotFiles;
  final int snapshotBytes;
  final int excludedSensitive;
  final List<String> warnings;

  const MigrationPlan({
    required this.projectId,
    required this.projectPath,
    required this.ecosystem,
    required this.migratable,
    this.blockedReason,
    required this.toolVersion,
    required this.dryRunHash,
    this.deletes = const [],
    this.replaces = const [],
    this.hostUpdates = const [],
    this.tasks = const MigrationTaskSummary(),
    this.snapshotFiles = 0,
    this.snapshotBytes = 0,
    this.excludedSensitive = 0,
    this.warnings = const [],
  });

  factory MigrationPlan.fromJson(Map<String, dynamic> j) => MigrationPlan(
    projectId: j['project_id'] as String? ?? '',
    projectPath: j['project_path'] as String? ?? '',
    ecosystem: j['ecosystem'] as String? ?? 'unknown',
    migratable: j['migratable'] as bool? ?? false,
    blockedReason: j['blocked_reason'] as String?,
    toolVersion: j['tool_version'] as String? ?? '',
    dryRunHash: j['dry_run_hash'] as String? ?? '',
    deletes: (j['deletes'] as List?)?.cast<String>() ?? const [],
    replaces: (j['replaces'] as List?)?.cast<String>() ?? const [],
    hostUpdates: (j['host_updates'] as List?)?.cast<String>() ?? const [],
    tasks: MigrationTaskSummary.fromJson(
      (j['tasks'] as Map?)?.cast<String, dynamic>() ?? const {},
    ),
    snapshotFiles: _int(j['snapshot_files']),
    snapshotBytes: _int(j['snapshot_bytes']),
    excludedSensitive: _int(j['excluded_sensitive']),
    warnings: (j['warnings'] as List?)?.cast<String>() ?? const [],
  );
}

class VerifyReport {
  final bool ok;
  final int checked;
  final List<String> missing;
  final List<String> mismatched;
  final List<String> extra;
  final List<String> notes;

  const VerifyReport({
    this.ok = false,
    this.checked = 0,
    this.missing = const [],
    this.mismatched = const [],
    this.extra = const [],
    this.notes = const [],
  });

  factory VerifyReport.fromJson(Map<String, dynamic> j) => VerifyReport(
    ok: j['ok'] as bool? ?? false,
    checked: _int(j['checked']),
    missing: (j['missing'] as List?)?.cast<String>() ?? const [],
    mismatched: (j['mismatched'] as List?)?.cast<String>() ?? const [],
    extra: (j['extra'] as List?)?.cast<String>() ?? const [],
    notes: (j['notes'] as List?)?.cast<String>() ?? const [],
  );
}

class MigrationResult {
  final String migrationId;
  final String state;
  final int exitCode;
  final String stdoutTail;
  final String stderrTail;
  final VerifyReport verify;
  final List<String> conflicts;

  const MigrationResult({
    required this.migrationId,
    required this.state,
    this.exitCode = 0,
    this.stdoutTail = '',
    this.stderrTail = '',
    this.verify = const VerifyReport(),
    this.conflicts = const [],
  });

  factory MigrationResult.fromJson(Map<String, dynamic> j) => MigrationResult(
    migrationId: j['migration_id'] as String? ?? '',
    state: j['state'] as String? ?? 'unknown',
    exitCode: _int(j['exit_code']),
    stdoutTail: j['stdout_tail'] as String? ?? '',
    stderrTail: j['stderr_tail'] as String? ?? '',
    verify: VerifyReport.fromJson(
      (j['verify'] as Map?)?.cast<String, dynamic>() ?? const {},
    ),
    conflicts: (j['conflicts'] as List?)?.cast<String>() ?? const [],
  );
}

class BatchReport {
  final String project;
  final bool ok;
  final String message;

  const BatchReport({required this.project, required this.ok, required this.message});
}

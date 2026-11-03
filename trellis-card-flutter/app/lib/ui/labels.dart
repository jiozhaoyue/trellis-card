import 'dart:io';

import 'package:flutter/services.dart';

String normalizeKind(String kind) => kind.toLowerCase().replaceAll('-', '');

/// Trellis 的 AnomalyKind → 中文标签。摘要层给的是 Debug 名，详情层是 kebab-case，
/// 两边都先归一化再查表。
String anomalyLabel(String kind) {
  switch (normalizeKind(kind)) {
    case 'prdplaceholder':
      return 'PRD 占位';
    case 'unarchivedcompleted':
      return '未归档';
    case 'emptyspec':
      return '空规范';
    case 'missingresearch':
      return 'research';
    case 'brokenreference':
      return '断链';
    case 'missingworkflow':
      return '缺工作流';
    case 'stale':
      return '长期未动';
  }
  return kind;
}

/// 红色 = 阻塞/缺失，琥珀 = 卫生问题。
bool anomalyIsDanger(String kind) {
  switch (normalizeKind(kind)) {
    case 'prdplaceholder':
    case 'emptyspec':
    case 'missingresearch':
    case 'brokenreference':
    case 'missingworkflow':
      return true;
  }
  return false;
}

String stageLabel(String status) {
  switch (status) {
    case 'planning':
      return '规划中';
    case 'in_progress':
      return '进行中';
    case 'completed':
      return '已完成';
    case 'archived':
      return '已归档';
  }
  return status;
}

String ecoLabel(String eco) => switch (eco) {
  'mini-trellis' => 'mini-trellis',
  'both' => 'both',
  'trellis' => 'trellis',
  _ => eco,
};

String artifactLabel(String kind) => switch (kind) {
  'prd' => 'prd.md',
  'design' => 'design.md',
  'implement' => 'implement.md',
  'check' => 'check.jsonl',
  'spec' => '规范',
  'research' => 'research',
  'journal' => '日志',
  _ => kind,
};

String fileName(String path) {
  final parts = path.split(RegExp(r'[\\/]'));
  return parts.isEmpty ? path : parts.last;
}

/// 目录段截断：保留末段与父目录，前缀 `…/`。Windows 的反斜杠先归一化为 `/` 再展示。
String truncatePath(String path, {int max = 40}) {
  final normalized = path.replaceAll('\\', '/');
  if (normalized.length <= max) return normalized;
  final parts = normalized.split('/');
  var out = parts.isEmpty ? normalized : parts.last;
  for (var i = parts.length - 2; i >= 0; i--) {
    final next = '${parts[i]}/$out';
    if (('…/$next').length > max) break;
    out = next;
  }
  return '…/$out';
}

String relativeTime(String? iso) {
  if (iso == null || iso.isEmpty) return '—';
  final parsed = DateTime.tryParse(iso);
  if (parsed == null) return iso;
  final now = DateTime.now();
  final diff = now.difference(parsed.toLocal());
  if (diff.inSeconds < 60) return '刚刚';
  if (diff.inMinutes < 60) return '${diff.inMinutes} 分钟前';
  if (diff.inHours < 24) return '${diff.inHours} 小时前';
  if (diff.inDays < 30) return '${diff.inDays} 天前';
  final d = parsed.toLocal();
  final mm = d.month.toString().padLeft(2, '0');
  final dd = d.day.toString().padLeft(2, '0');
  return '${d.year}-$mm-$dd';
}

/// 任务目录取自 prd 指针（如 `.trellis/tasks/10-27-x/prd.md`）。
String? taskDirOf(String projectPath, String? artifactPath) {
  if (artifactPath == null || artifactPath.isEmpty) return null;
  final dir = artifactPath.substring(0, artifactPath.lastIndexOf('/'));
  return '$projectPath/$dir';
}

Future<void> copyText(String text) async {
  await Clipboard.setData(ClipboardData(text: text));
}

Future<void> openInExplorer(String path) async {
  try {
    if (Platform.isWindows) {
      await Process.run('explorer', [path.replaceAll('/', '\\')]);
    } else if (Platform.isMacOS) {
      await Process.run('open', [path]);
    } else {
      await Process.run('xdg-open', [path]);
    }
  } catch (_) {
    // 打开失败不阻塞界面。
  }
}

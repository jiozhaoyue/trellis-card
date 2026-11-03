import 'dart:async';
import 'dart:convert';
import 'dart:io';

/// A thin JSON-RPC client over the `tcard-mcp` child process.
///
/// The GUI is just another consumer of the observation contract: it speaks the
/// same protocol as an AI session, so both see identical facts and pointers.
class McpClient {
  Process? _process;
  StreamSubscription<String>? _outSub;
  final Map<int, Completer<Map<String, dynamic>>> _pending = {};
  int _nextId = 1;
  final List<String> _log = [];

  List<String> get log => List.unmodifiable(_log);
  bool get isRunning => _process != null;

  Future<void> start(
    String executable,
    String dbPath, {
    Map<String, String>? environment,
  }) async {
    await dispose();
    final process = await Process.start(
      executable,
      [dbPath],
      environment: environment,
    );
    _process = process;

    _outSub = process.stdout
        .transform(utf8.decoder)
        .transform(const LineSplitter())
        .listen(_onLine, onDone: _onExit);
    process.stderr
        .transform(utf8.decoder)
        .transform(const LineSplitter())
        .listen((line) {
          if (line.trim().isNotEmpty) {
            _log.add(line);
            if (_log.length > 200) _log.removeAt(0);
          }
        });

    await _request('initialize', {
      'protocolVersion': '2024-11-05',
      'capabilities': <String, dynamic>{},
      'clientInfo': {'name': 'trellis-card-flutter', 'version': '0.1.0'},
    });
    _write({
      'jsonrpc': '2.0',
      'method': 'notifications/initialized',
      'params': <String, dynamic>{},
    });
  }

  void _write(Map<String, dynamic> msg) {
    _process?.stdin.writeln(jsonEncode(msg));
  }

  void _onLine(String line) {
    if (line.trim().isEmpty) return;
    Map<String, dynamic> msg;
    try {
      msg = jsonDecode(line) as Map<String, dynamic>;
    } catch (_) {
      return;
    }
    final id = msg['id'];
    if (id is int) {
      final completer = _pending.remove(id);
      completer?.complete(msg);
    }
  }

  void _onExit() {
    for (final completer in _pending.values.toList()) {
      completer.completeError(StateError('MCP process exited'));
    }
    _pending.clear();
    _process = null;
  }

  Future<Map<String, dynamic>> _request(
    String method,
    Map<String, dynamic> params, {
    Duration timeout = const Duration(seconds: 30),
  }) {
    final id = _nextId++;
    final completer = Completer<Map<String, dynamic>>();
    _pending[id] = completer;
    _write({'jsonrpc': '2.0', 'id': id, 'method': method, 'params': params});
    return completer.future.timeout(
      timeout,
      onTimeout: () {
        _pending.remove(id);
        throw TimeoutException('MCP request timed out: $method');
      },
    );
  }

  Future<Map<String, dynamic>> _tool(
    String name, [
    Map<String, dynamic> arguments = const {},
  ]) => _toolWithTimeout(name, arguments);

  Future<Map<String, dynamic>> _toolWithTimeout(
    String name,
    Map<String, dynamic> arguments, {
    Duration timeout = const Duration(seconds: 30),
  }) async {
    final response = await _request(
      'tools/call',
      {'name': name, 'arguments': arguments},
      timeout: timeout,
    );
    final result = (response['result'] as Map?)?.cast<String, dynamic>();
    if (result == null) {
      final error = (response['error'] as Map?)?.cast<String, dynamic>();
      throw StateError(error?['message'] as String? ?? 'MCP call failed');
    }
    final content = (result['content'] as List?) ?? const [];
    final text = content.isNotEmpty
        ? ((content.first as Map)['text'] as String? ?? '{}')
        : '{}';
    if (result['isError'] == true) {
      throw StateError(text);
    }
    return (jsonDecode(text) as Map).cast<String, dynamic>();
  }

  Future<Map<String, dynamic>> listMachine({int? budget}) =>
      _tool('tcard_list', {'layer': 'machine', 'budget': ?budget});

  Future<Map<String, dynamic>> listProject(String project, {int? budget}) =>
      _tool('tcard_list', {
        'layer': 'project',
        'project': project,
        'budget': ?budget,
      });

  Future<Map<String, dynamic>> fact(String task, {String? project}) =>
      _tool('tcard_fact', {'task': task, 'project': ?project});

  Future<String> pointer(String stableId, {int context = 40}) async {
    final result = await _tool('tcard_pointer', {
      'stable_id': stableId,
      'context': context,
    });
    return result['text'] as String? ?? '';
  }

  Future<Map<String, dynamic>> diff(String project) =>
      _tool('tcard_diff', {'project': project});

  Future<Map<String, dynamic>> migratePlan(String project) => _toolWithTimeout(
    'tcard_migrate_plan',
    {'project': project},
    timeout: const Duration(minutes: 2),
  );

  Future<Map<String, dynamic>> migrateStatus(String project) =>
      _tool('tcard_migrate_status', {'project': project});

  Future<Map<String, dynamic>> migrateList() => _tool('tcard_migrate_list');

  Future<Map<String, dynamic>> migrateApply(
    String project, {
    String? planHash,
    bool allowDirty = false,
    bool forceUnlock = false,
  }) => _toolWithTimeout(
    'tcard_migrate_apply',
    {
      'project': project,
      'plan_hash': ?planHash,
      'confirm': true,
      'allow_dirty': allowDirty,
      'force_unlock': forceUnlock,
    },
    timeout: const Duration(minutes: 10),
  );

  Future<Map<String, dynamic>> migrateRevert(
    String project, {
    String? migration,
    bool forceUnlock = false,
  }) => _toolWithTimeout(
    'tcard_migrate_revert',
    {
      'project': project,
      'migration': ?migration,
      'confirm': true,
      'force_unlock': forceUnlock,
    },
    timeout: const Duration(minutes: 10),
  );

  Future<Map<String, dynamic>> migrateVerify(
    String project, {
    String? migration,
  }) => _toolWithTimeout(
    'tcard_migrate_verify',
    {'project': project, 'migration': ?migration},
    timeout: const Duration(minutes: 2),
  );

  Future<void> dispose() async {
    await _outSub?.cancel();
    _outSub = null;
    _process?.kill();
    _process = null;
    _pending.clear();
  }
}

import 'dart:convert';
import 'dart:io';

class UiConfig {
  String dbPath;
  String mcpPath;
  String cliPath;
  String miniTrellisPath;
  int machineBudget;
  int projectBudget;
  int itemBudget;
  bool dark;
  String themeMode; // system | dark | light

  UiConfig({
    required this.dbPath,
    required this.mcpPath,
    required this.cliPath,
    this.miniTrellisPath = '',
    this.machineBudget = 500,
    this.projectBudget = 1500,
    this.itemBudget = 800,
    this.dark = true,
    this.themeMode = 'system',
  });

  UiConfig copy() => UiConfig(
    dbPath: dbPath,
    mcpPath: mcpPath,
    cliPath: cliPath,
    miniTrellisPath: miniTrellisPath,
    machineBudget: machineBudget,
    projectBudget: projectBudget,
    itemBudget: itemBudget,
    dark: dark,
    themeMode: themeMode,
  );

  Map<String, dynamic> toJson() => {
    'db_path': dbPath,
    'mcp_path': mcpPath,
    'cli_path': cliPath,
    'mini_trellis_path': miniTrellisPath,
    'machine_budget': machineBudget,
    'project_budget': projectBudget,
    'item_budget': itemBudget,
    'dark': dark,
    'theme_mode': themeMode,
  };

  factory UiConfig.fromJson(Map<String, dynamic> j) => UiConfig(
    dbPath: j['db_path'] as String? ?? defaultDbPath(),
    mcpPath: j['mcp_path'] as String? ?? findBinary('tcard-mcp'),
    cliPath: j['cli_path'] as String? ?? findBinary('tcard'),
    miniTrellisPath: j['mini_trellis_path'] as String? ?? '',
    machineBudget: (j['machine_budget'] as num?)?.toInt() ?? 500,
    projectBudget: (j['project_budget'] as num?)?.toInt() ?? 1500,
    itemBudget: (j['item_budget'] as num?)?.toInt() ?? 800,
    dark: j['dark'] as bool? ?? true,
    themeMode: j['theme_mode'] as String? ??
        ((j['dark'] as bool? ?? true) ? 'dark' : 'light'),
  );
}

class ConfigStore {
  static File configFile() {
    final base =
        Platform.environment['APPDATA'] ??
        '${Platform.environment['HOME']}/.config';
    return File('$base/trellis-card/ui.json');
  }

  static Future<UiConfig> load() async {
    final file = configFile();
    try {
      if (await file.exists()) {
        final text = await file.readAsString();
        return UiConfig.fromJson(
          (jsonDecode(text) as Map).cast<String, dynamic>(),
        );
      }
    } catch (_) {
      // Fall through to defaults.
    }
    return UiConfig(
      dbPath: defaultDbPath(),
      mcpPath: findBinary('tcard-mcp'),
      cliPath: findBinary('tcard'),
    );
  }

  static Future<void> save(UiConfig config) async {
    final file = configFile();
    await file.parent.create(recursive: true);
    await file.writeAsString(
      const JsonEncoder.withIndent('  ').convert(config.toJson()),
    );
  }
}

String defaultDbPath() {
  if (Platform.isWindows) {
    final appData = Platform.environment['APPDATA'] ?? '.';
    return '$appData\\trellis-card\\observatory.db';
  }
  final home = Platform.environment['HOME'] ?? '.';
  return '$home/.local/share/trellis-card/observatory.db';
}

/// Locate a sibling Rust binary during development or a packaged build.
String findBinary(String name) {
  final exe = Platform.isWindows ? '$name.exe' : name;
  final override = Platform.environment['TCARD_BIN_DIR'];
  final candidates = <String>[
    if (override != null) '$override/$exe',
    '${Directory.current.path}/../target/debug/$exe',
    '${Directory.current.path}/../target/release/$exe',
    '${Directory.current.path}/target/debug/$exe',
    '${Directory.current.path}/target/release/$exe',
    '${File(Platform.resolvedExecutable).parent.path}/$exe',
  ];
  for (final path in candidates) {
    if (File(path).existsSync()) return path;
  }
  return candidates.first;
}

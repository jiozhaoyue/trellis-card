import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:trellis_card_app/data/config_store.dart';
import 'package:trellis_card_app/models.dart';
import 'package:trellis_card_app/state/app_state.dart';
import 'package:trellis_card_app/ui/project_wall.dart';
import 'package:trellis_card_app/ui/task_wall.dart';

AppState _state() => AppState(
  UiConfig(dbPath: 'test.db', mcpPath: 'mcp', cliPath: 'cli'),
);

ProjectBrief _brief(String name) => ProjectBrief(
  id: 'id-$name',
  name: name,
  path: 'D:/repo/$name',
  ecosystem: 'trellis',
  tasksActive: 3,
  specs: 2,
  research: 1,
  anomalies: 0,
);

void main() {
  testWidgets('项目墙渲染全部项目并可按关键词过滤', (tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    final state = _state();
    state.workspace = Workspace(
      hostname: 'TESTHOST',
      os: 'windows',
      generatedAt: '2026-10-27T00:00:00Z',
      projects: [_brief('alpha-repo'), _brief('beta-repo')],
      stats: const WorkspaceStats(projects: 2),
    );

    await tester.pumpWidget(
      FluentApp(
        home: AnimatedBuilder(
          animation: state,
          builder: (context, _) => ProjectWall(state: state),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('alpha-repo'), findsOneWidget);
    expect(find.text('beta-repo'), findsOneWidget);
    expect(find.text('任务'), findsNWidgets(2));

    state.setQuery('alpha');
    await tester.pumpAndSettle();

    expect(find.text('alpha-repo'), findsOneWidget);
    expect(find.text('beta-repo'), findsNothing);

    state.setQuery('');
    await tester.pumpAndSettle();
    expect(find.text('beta-repo'), findsOneWidget);
  });

  testWidgets('任务卡把缺失文件标为缺失', (tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    final state = _state();
    const task = WorkItem(
      id: 't1',
      title: '示例任务',
      status: 'in_progress',
      artifacts: [
        Artifact(id: 'a1', kind: 'prd', path: '.trellis/tasks/t1/prd.md'),
        Artifact(id: 'a2', kind: 'check', path: '.trellis/tasks/t1/check.jsonl'),
      ],
    );

    await tester.pumpWidget(
      FluentApp(
        home: Center(
          child: SizedBox(
            width: 280,
            height: 350,
            child: TaskCard(
              task: task,
              state: state,
              projectPath: 'D:/repo/demo',
              expanded: false,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('示例任务'), findsOneWidget);
    expect(find.text('进行中'), findsOneWidget);
    expect(find.text('prd.md'), findsOneWidget);
    expect(find.text('design.md'), findsOneWidget);
    expect(find.text('已就绪'), findsNWidgets(2));
    expect(find.text('缺失'), findsNWidgets(2));
  });

  testWidgets('记忆卡展示真实文件名与字节数', (tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    final state = _state();
    const artifact = Artifact(
      id: 'spec:index',
      kind: 'spec',
      path: '.trellis/spec/frontend/index.md',
      bytes: 1441,
    );

    await tester.pumpWidget(
      FluentApp(
        home: Center(
          child: SizedBox(
            width: 280,
            height: 350,
            child: MemoryCard(artifact: artifact, state: state, expanded: false),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('index.md'), findsOneWidget);
    expect(find.text('规范'), findsOneWidget);
    expect(find.text('1441 B'), findsOneWidget);
  });
}

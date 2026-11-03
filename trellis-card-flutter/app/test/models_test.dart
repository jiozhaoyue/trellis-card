import 'package:flutter_test/flutter_test.dart';
import 'package:trellis_card_app/models.dart';

void main() {
  test('parses the machine layer', () {
    final view = LayerView<Workspace>.fromJson({
      'layer': 'machine',
      'token_estimate': 120,
      'budget': 500,
      'truncated': false,
      'omitted': 0,
      'data': {
        'hostname': 'host',
        'os': 'windows',
        'generated_at': '2026-10-27T00:00:00Z',
        'projects': [
          {
            'id': 'd:/a',
            'name': 'A',
            'path': 'D:/a',
            'ecosystem': 'trellis',
            'confidence': 1.0,
            'tasks_active': 2,
            'specs': 3,
            'research': 1,
            'anomalies': 1,
            'anomaly_kinds': ['PrdPlaceholder'],
          },
        ],
        'stats': {
          'projects': 1,
          'mirrors': 0,
          'active_tasks': 2,
          'anomalies': 1,
        },
      },
    }, Workspace.fromJson);

    expect(view.budget, 500);
    expect(view.data.projects.single.tasksActive, 2);
    expect(view.data.projects.single.anomalyKinds, ['PrdPlaceholder']);
    expect(view.data.stats.activeTasks, 2);
  });

  test('parses a project layer with work items and pointers', () {
    final detail = ProjectDetail.fromLayer({
      'layer': 'project',
      'token_estimate': 300,
      'budget': 1500,
      'truncated': false,
      'omitted': 0,
      'data': {
        'summary': {
          'id': 'd:/a',
          'name': 'A',
          'path': 'D:/a',
          'ecosystem': 'trellis',
          'confidence': 1.0,
          'counts': {'tasks_active': 1, 'specs': 0, 'research': 0},
          'anomalies': [
            {'kind': 'EmptySpec', 'message': 'no spec'},
          ],
        },
        'work_items': [
          {
            'id': 't1',
            'title': 'Task One',
            'status': 'in_progress',
            'artifacts': [
              {
                'id': 'trellis:t1:prd',
                'kind': 'prd',
                'bytes': 42,
                'pointer': {
                  'stable_id': 'trellis:t1:prd',
                  'path': '.trellis/tasks/t1/prd.md',
                  'anchor': 'Requirements',
                  'valid': true,
                },
              },
            ],
          },
        ],
        'artifacts': [],
      },
    });

    expect(detail.workItems.single.title, 'Task One');
    expect(
      detail.workItems.single.artifacts.single.path,
      '.trellis/tasks/t1/prd.md',
    );
    expect(detail.workItems.single.artifacts.single.anchor, 'Requirements');
    expect(detail.anomalies.single.kind, 'EmptySpec');
    expect(detail.budget, 1500);
  });
}

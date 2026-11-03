import 'package:flutter_test/flutter_test.dart';
import 'package:trellis_card_app/ui/labels.dart';

void main() {
  group('anomalyLabel', () {
    test('摘要层 Debug 名与详情层 kebab-case 都能映射', () {
      expect(anomalyLabel('PrdPlaceholder'), 'PRD 占位');
      expect(anomalyLabel('prd-placeholder'), 'PRD 占位');
      expect(anomalyLabel('UnarchivedCompleted'), '未归档');
      expect(anomalyLabel('missing-research'), 'research');
    });

    test('缺失类为红色，卫生类为琥珀', () {
      expect(anomalyIsDanger('PrdPlaceholder'), isTrue);
      expect(anomalyIsDanger('BrokenReference'), isTrue);
      expect(anomalyIsDanger('UnarchivedCompleted'), isFalse);
      expect(anomalyIsDanger('Stale'), isFalse);
    });
  });

  group('truncatePath', () {
    test('短路径原样返回', () {
      expect(truncatePath('D:/repo', max: 40), 'D:/repo');
    });

    test('长路径保留末段并加省略前缀', () {
      final out = truncatePath(
        'D:/Repo/Tavern-repo/Tavern/Project/Bocchi_the_rock',
        max: 34,
      );
      expect(out.startsWith('…/'), isTrue);
      expect(out.endsWith('Bocchi_the_rock'), isTrue);
      expect(out.length, lessThanOrEqualTo(34));
    });
  });

  group('relativeTime', () {
    test('空值返回占位符', () {
      expect(relativeTime(null), '—');
      expect(relativeTime(''), '—');
    });

    test('两小时前', () {
      final iso = DateTime.now()
          .subtract(const Duration(hours: 2))
          .toIso8601String();
      expect(relativeTime(iso), '2 小时前');
    });

    test('三天前', () {
      final iso = DateTime.now()
          .subtract(const Duration(days: 3))
          .toIso8601String();
      expect(relativeTime(iso), '3 天前');
    });
  });

  group('stageLabel', () {
    test('阶段中文', () {
      expect(stageLabel('planning'), '规划中');
      expect(stageLabel('in_progress'), '进行中');
      expect(stageLabel('completed'), '已完成');
    });
  });

  group('artifactLabel', () {
    test('真实文件名', () {
      expect(artifactLabel('prd'), 'prd.md');
      expect(artifactLabel('check'), 'check.jsonl');
    });
  });
}

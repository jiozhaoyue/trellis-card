import 'package:fluent_ui/fluent_ui.dart';

import 'tokens.dart';

/// 极简 Markdown 渲染：标题、列表、任务框、行内代码/加粗、代码块、分隔线。
/// 不引入第三方渲染器，也没有 CDN 依赖。
class MarkdownView extends StatelessWidget {
  final String source;
  final double maxHeight;

  const MarkdownView({super.key, required this.source, this.maxHeight = 320});

  @override
  Widget build(BuildContext context) {
    final c = AppColors.of(context);
    final children = <Widget>[];
    var inCode = false;
    final code = <String>[];

    void flushCode() {
      if (code.isEmpty) return;
      children.add(
        Container(
          width: double.infinity,
          margin: const EdgeInsets.only(bottom: 8),
          padding: const EdgeInsets.all(10),
          decoration: BoxDecoration(
            color: c.surface3,
            borderRadius: BorderRadius.circular(4),
          ),
          child: Text(
            code.join('\n'),
            style: TextStyle(
              fontFamily: 'Consolas',
              fontSize: 11.5,
              color: c.t2,
              height: 1.5,
            ),
          ),
        ),
      );
      code.clear();
    }

    for (final raw in source.split('\n')) {
      final line = raw.replaceAll(RegExp(r'\s+$'), '');
      if (line.trimLeft().startsWith('```')) {
        if (inCode) {
          flushCode();
          inCode = false;
        } else {
          inCode = true;
        }
        continue;
      }
      if (inCode) {
        code.add(raw);
        continue;
      }
      if (line.trim().isEmpty) {
        children.add(const SizedBox(height: 4));
        continue;
      }
      if (line.startsWith('### ')) {
        children.add(_heading(context, line.substring(4), 12.5, c));
      } else if (line.startsWith('## ')) {
        children.add(_heading(context, line.substring(3), 13.5, c, divider: true));
      } else if (line.startsWith('# ')) {
        children.add(_heading(context, line.substring(2), 16, c));
      } else if (line.trim() == '---') {
        children.add(Container(height: 1, color: c.border, margin: const EdgeInsets.symmetric(vertical: 10)));
      } else if (RegExp(r'^\s*[-*] \[[ xX]\] ').hasMatch(line)) {
        final checked = RegExp(r'\[[xX]\]').hasMatch(line);
        final text = line.replaceFirst(RegExp(r'^\s*[-*] \[[ xX]\] '), '');
        children.add(_bullet(context, text, checked: checked));
      } else if (RegExp(r'^\s*[-*] ').hasMatch(line)) {
        final text = line.replaceFirst(RegExp(r'^\s*[-*] '), '');
        children.add(_bullet(context, text));
      } else {
        children.add(_paragraph(context, line));
      }
    }
    flushCode();

    return Container(
      constraints: BoxConstraints(maxHeight: maxHeight),
      padding: const EdgeInsets.fromLTRB(14, 12, 14, 8),
      decoration: BoxDecoration(
        color: c.canvas,
        border: Border.all(color: c.border),
        borderRadius: BorderRadius.circular(5),
      ),
      child: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: children,
        ),
      ),
    );
  }

  Widget _heading(BuildContext context, String text, double size, AppColors c, {bool divider = false}) {
    return Container(
      width: double.infinity,
      margin: const EdgeInsets.only(top: 8, bottom: 6),
      padding: divider ? const EdgeInsets.only(bottom: 4) : EdgeInsets.zero,
      decoration: divider
          ? BoxDecoration(border: Border(bottom: BorderSide(color: c.border)))
          : null,
      child: RichText(
        text: TextSpan(
          children: _inline(text, c, TextStyle(fontSize: size, fontWeight: FontWeight.w600, color: c.t1)),
        ),
      ),
    );
  }

  Widget _bullet(BuildContext context, String text, {bool? checked}) {
    final c = AppColors.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 3, left: 2),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (checked == null)
            Padding(
              padding: const EdgeInsets.only(top: 5, right: 8, left: 4),
              child: Container(
                width: 3,
                height: 3,
                decoration: BoxDecoration(color: c.t3, shape: BoxShape.circle),
              ),
            )
          else
            Padding(
              padding: const EdgeInsets.only(top: 1, right: 6, left: 2),
              child: Icon(
                checked ? FluentIcons.check_mark : FluentIcons.checkbox,
                size: 12,
                color: checked ? c.okInk : c.t3,
              ),
            ),
          Expanded(
            child: RichText(
              text: TextSpan(
                children: _inline(text, c, TextStyle(fontSize: 12.5, color: c.t2, height: 1.55)),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _paragraph(BuildContext context, String text) {
    final c = AppColors.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: RichText(
        text: TextSpan(
          children: _inline(text, c, TextStyle(fontSize: 12.5, color: c.t2, height: 1.6)),
        ),
      ),
    );
  }

  List<InlineSpan> _inline(String text, AppColors c, TextStyle base) {
    final spans = <InlineSpan>[];
    final pattern = RegExp(r'\*\*([^*]+)\*\*|`([^`]+)`');
    var index = 0;
    for (final m in pattern.allMatches(text)) {
      if (m.start > index) {
        spans.add(TextSpan(text: text.substring(index, m.start), style: base));
      }
      if (m.group(1) != null) {
        spans.add(TextSpan(
          text: m.group(1),
          style: base.copyWith(color: c.t1, fontWeight: FontWeight.w600),
        ));
      } else {
        spans.add(TextSpan(
          text: m.group(2),
          style: base.copyWith(
            fontFamily: 'Consolas',
            fontSize: (base.fontSize ?? 12) - 1.5,
            color: c.accent,
          ),
        ));
      }
      index = m.end;
    }
    if (index < text.length) {
      spans.add(TextSpan(text: text.substring(index), style: base));
    }
    return spans;
  }
}

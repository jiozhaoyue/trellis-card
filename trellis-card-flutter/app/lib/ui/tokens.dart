import 'package:fluent_ui/fluent_ui.dart';

/// 单一颜色来源。深色为石墨黑，浅色为米白，强调色铜橙，全表不出现蓝色。
class AppColors {
  final Color canvas;
  final Color surface;
  final Color surface2;
  final Color surface3;
  final Color border;
  final Color borderStrong;
  final Color accent;
  final Color accentSoft;
  final Color accentLine;
  final Color t1;
  final Color t2;
  final Color t3;
  final Color path;
  final Color danger;
  final Color dangerInk;
  final Color dangerBg;
  final Color dangerLine;
  final Color warn;
  final Color warnInk;
  final Color warnBg;
  final Color warnLine;
  final Color ok;
  final Color okInk;
  final Color okBg;
  final Color okLine;

  const AppColors({
    required this.canvas,
    required this.surface,
    required this.surface2,
    required this.surface3,
    required this.border,
    required this.borderStrong,
    required this.accent,
    required this.accentSoft,
    required this.accentLine,
    required this.t1,
    required this.t2,
    required this.t3,
    required this.path,
    required this.danger,
    required this.dangerInk,
    required this.dangerBg,
    required this.dangerLine,
    required this.warn,
    required this.warnInk,
    required this.warnBg,
    required this.warnLine,
    required this.ok,
    required this.okInk,
    required this.okBg,
    required this.okLine,
  });

  static const dark = AppColors(
    canvas: Color(0xFF0E0E10),
    surface: Color(0xFF161619),
    surface2: Color(0xFF1B1B1F),
    surface3: Color(0xFF212127),
    border: Color(0xFF26262B),
    borderStrong: Color(0xFF35353C),
    accent: Color(0xFFC87941),
    accentSoft: Color(0x22C87941),
    accentLine: Color(0x73C87941),
    t1: Color(0xFFEFEDE9),
    t2: Color(0xFFB4B1AA),
    t3: Color(0xFF6B6A67),
    path: Color(0xFF8A8478),
    danger: Color(0xFFA33A32),
    dangerInk: Color(0xFFE0A69E),
    dangerBg: Color(0x2EA33A32),
    dangerLine: Color(0x6BA33A32),
    warn: Color(0xFFB98A3E),
    warnInk: Color(0xFFDCBE80),
    warnBg: Color(0x29B98A3E),
    warnLine: Color(0x66B98A3E),
    ok: Color(0xFF4E7A57),
    okInk: Color(0xFF93BC9A),
    okBg: Color(0x294E7A57),
    okLine: Color(0x6B4E7A57),
  );

  static const light = AppColors(
    canvas: Color(0xFFF5F3EF),
    surface: Color(0xFFFFFDFA),
    surface2: Color(0xFFF0EDE7),
    surface3: Color(0xFFE7E2D9),
    border: Color(0xFFE2DED7),
    borderStrong: Color(0xFFCEC7BD),
    accent: Color(0xFFA85E2C),
    accentSoft: Color(0x1CA85E2C),
    accentLine: Color(0x6BA85E2C),
    t1: Color(0xFF191816),
    t2: Color(0xFF4C4A45),
    t3: Color(0xFF8B8880),
    path: Color(0xFF6F6A61),
    danger: Color(0xFF9C332B),
    dangerInk: Color(0xFF8B2C25),
    dangerBg: Color(0x1A9C332B),
    dangerLine: Color(0x4D9C332B),
    warn: Color(0xFF8A6420),
    warnInk: Color(0xFF75530F),
    warnBg: Color(0x1C8A6420),
    warnLine: Color(0x4D8A6420),
    ok: Color(0xFF3C6244),
    okInk: Color(0xFF35583C),
    okBg: Color(0x1A3C6244),
    okLine: Color(0x4D3C6244),
  );

  static AppColors of(BuildContext context) =>
      FluentTheme.of(context).brightness == Brightness.dark ? dark : light;
}

/// 布局常量：8 的倍数为主，桌面端偏紧凑。
class Insets {
  static const double cardRadius = 7;
  static const double ctrlRadius = 4;
  static const double gap = 14;
  static const double pagePad = 18;
  static const double topBarHeight = 48;
  static const double statusBarHeight = 30;
  static const double cardAspect = 4 / 5; // 宽 : 高
  static const double cardMaxWidth = 300;
  static const double cardMinWidth = 232;
}

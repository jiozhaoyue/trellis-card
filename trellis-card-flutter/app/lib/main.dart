import 'package:fluent_ui/fluent_ui.dart';

import 'data/config_store.dart';
import 'state/app_state.dart';
import 'ui/shell.dart';
import 'ui/tokens.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final config = await ConfigStore.load();
  final state = AppState(config);
  runApp(TrellisCardApp(state: state));
  await state.init();
}

FluentThemeData _theme(Brightness brightness) {
  final c = brightness == Brightness.dark ? AppColors.dark : AppColors.light;
  return FluentThemeData(
    brightness: brightness,
    accentColor: AccentColor.swatch({
      'darkest': const Color(0xFF5E3518),
      'darker': const Color(0xFF8A4A22),
      'dark': const Color(0xFFA85E2C),
      'normal': c.accent,
      'light': const Color(0xFFD89A6A),
      'lighter': const Color(0xFFE5B994),
      'lightest': const Color(0xFFF3DCC9),
    }),
    scaffoldBackgroundColor: c.canvas,
    cardColor: c.surface,
    menuColor: c.surface2,
    activeColor: c.t1,
    inactiveColor: c.t2,
    fontFamily: 'Segoe UI Variable Text',
  );
}

ThemeMode _themeMode(String value) => switch (value) {
  'dark' => ThemeMode.dark,
  'light' => ThemeMode.light,
  _ => ThemeMode.system,
};

class TrellisCardApp extends StatelessWidget {
  final AppState state;

  const TrellisCardApp({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<String>(
      valueListenable: state.themeModeNotifier,
      builder: (context, mode, _) => FluentApp(
        title: 'Trellis Card',
        debugShowCheckedModeBanner: false,
        theme: _theme(Brightness.light),
        darkTheme: _theme(Brightness.dark),
        themeMode: _themeMode(mode),
        home: Shell(state: state),
      ),
    );
  }
}

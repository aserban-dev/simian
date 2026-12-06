import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'app.dart';
import 'core/config/app_config.dart';
import 'core/currency/currency_preference.dart';
import 'core/l10n/language_preference.dart';
import 'features/tip/data/tip_purchase_listener.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Fails at startup on a missing key or a flavor/env mismatch (AD-1).
  final config = AppConfig.fromEnvironment();
  final container = ProviderContainer(
    overrides: [appConfigProvider.overrideWithValue(config)],
  );
  // Before any screen: a tip bought while the app was closed is finished
  // and thanked on this launch (FR-50.AC-1). Gated by AD-21, fail closed.
  startTipPurchaseListener(container);
  // Saved choices are read before the first frame so the app never flashes
  // the device language or currency first (FR-29, FR-30).
  // An unreadable store must not stop the app: the device defaults apply.
  try {
    await Future.wait([
      container.read(languageOverrideProvider.future),
      container.read(currencyOverrideProvider.future),
    ]);
  } on Object {
    // The providers hold the error; device defaults are shown.
  }
  runApp(
    UncontrolledProviderScope(container: container, child: const SimianApp()),
  );
}

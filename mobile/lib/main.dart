import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'app.dart';
import 'core/config/app_config.dart';
import 'features/tip/data/tip_purchase_listener.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  // Fails at startup on a missing key or a flavor/env mismatch (AD-1).
  final config = AppConfig.fromEnvironment();
  final container = ProviderContainer(
    overrides: [appConfigProvider.overrideWithValue(config)],
  );
  // Before any screen: a tip bought while the app was closed is finished
  // and thanked on this launch (FR-50.AC-1). Gated by AD-21, fail closed.
  startTipPurchaseListener(container);
  runApp(
    UncontrolledProviderScope(container: container, child: const SimianApp()),
  );
}

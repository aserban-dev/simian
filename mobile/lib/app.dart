import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'core/l10n/app_localizations.dart';
import 'core/l10n/language_preference.dart';
import 'core/router/app_router.dart';
import 'core/ui/theme/simian_theme.dart';

class SimianApp extends ConsumerWidget {
  const SimianApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) => MaterialApp.router(
    // A null override follows the device through the callback below.
    locale: ref.watch(languageOverrideProvider).valueOrNull?.locale,
    localeListResolutionCallback: (locales, supported) =>
        resolveLanguage(locales ?? const []).locale,
    routerConfig: ref.watch(routerProvider),
    onGenerateTitle: (context) => AppLocalizations.of(context).appTitle,
    localizationsDelegates: AppLocalizations.localizationsDelegates,
    supportedLocales: AppLocalizations.supportedLocales,
    theme: SimianTheme.light(),
    darkTheme: SimianTheme.dark(),
    themeMode: ThemeMode.system,
  );
}

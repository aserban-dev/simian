import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/ui/theme/simian_theme.dart';

/// Pumps [child] in a themed, localised app; under a `GoRouter` with a
/// `/shop` route (showing `shopMarker`) when [withRouter] is true.
Future<void> pumpState(
  WidgetTester tester,
  Widget child, {
  Locale locale = const Locale('en'),
  bool withRouter = false,
  MediaQueryData Function(MediaQueryData)? media,
}) {
  Widget wrap(Widget w) => media == null
      ? w
      : Builder(
          builder: (context) =>
              MediaQuery(data: media(MediaQuery.of(context)), child: w),
        );
  if (withRouter) {
    final router = GoRouter(
      initialLocation: '/state',
      routes: [
        GoRoute(path: '/shop', builder: (_, _) => const Text(shopMarker)),
        GoRoute(
          path: '/state',
          builder: (_, _) => Scaffold(body: Center(child: wrap(child))),
        ),
      ],
    );
    return tester.pumpWidget(
      ProviderScope(
        child: MaterialApp.router(
          theme: SimianTheme.light(),
          locale: locale,
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          routerConfig: router,
        ),
      ),
    );
  }
  return tester.pumpWidget(
    ProviderScope(
      child: MaterialApp(
        theme: SimianTheme.light(),
        locale: locale,
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(body: Center(child: wrap(child))),
      ),
    ),
  );
}

const shopMarker = 'shop-home';

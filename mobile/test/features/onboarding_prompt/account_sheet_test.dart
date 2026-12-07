import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:simian/core/auth/sign_in_method.dart';
import 'package:simian/core/auth/user_session.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/ui/theme/simian_theme.dart';
import 'package:simian/features/onboarding_prompt/domain/gated_action.dart';
import 'package:simian/features/onboarding_prompt/ui/require_account.dart';

import '../../core/auth/auth_fakes.dart';
import '../browse_fakes.dart';

const _reasons = {
  GatedAction.addToBasket: 'Create a free account to fill your basket',
  GatedAction.saveToWishlist: 'Create a free account to save favourites',
  GatedAction.writeReview: 'Create a free account to write a review',
  GatedAction.saveAddress: 'Create a free account to save an address',
  GatedAction.checkout: 'Create a free account to place a pretend order',
  GatedAction.enableNotifications:
      'Create a free account to get delivery updates',
};
const _footer = "New here or coming back? It's the same step.";
const _google = 'Continue with Google';
const _failure =
    "Couldn't sign in with Google. Try again or pick another option.";
const _unavailable = "Sign-in isn't available right now.";

/// A screen with one button that runs [action] behind `requireAccount`.
class _Harness {
  _Harness(this.tester);

  final WidgetTester tester;
  final backend = FakeAuthBackend();
  late final google = FakeSignInAdapter(SignInMethod.google, backend);
  var runs = 0;
  late ProviderContainer container;
  late GoRouter router;

  Future<void> pump(
    GatedAction action, {
    List<SignInMethodAdapter>? adapters,
  }) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    container = ProviderContainer(
      overrides: [
        ...authOverrides(backend, adapters ?? [google]),
        appDatabaseProvider.overrideWithValue(db),
      ],
    );
    addTearDown(container.dispose);
    router = GoRouter(
      initialLocation: '/screen',
      routes: [
        GoRoute(
          path: '/screen',
          builder: (context, state) => Scaffold(
            body: Consumer(
              builder: (context, ref, _) => Center(
                child: TextButton(
                  key: const Key('gated'),
                  onPressed: () =>
                      requireAccount(context, ref, action, () => runs++),
                  child: const SizedBox(width: 40, height: 40),
                ),
              ),
            ),
          ),
        ),
      ],
    );
    addTearDown(router.dispose);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: MaterialApp.router(
          routerConfig: router,
          theme: SimianTheme.light(),
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          locale: const Locale('en'),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> tapGated() async {
    await tester.tap(find.byKey(const Key('gated')));
    await tester.pumpAndSettle();
  }

  String get location => router.routerDelegate.currentConfiguration.uri.path;
}

void main() {
  for (final entry in _reasons.entries) {
    testWidgets('AC-1 AC-2 guest ${entry.key.name}: sheet with reason, '
        'providers and footer; the action does not run', (tester) async {
      final h = _Harness(tester);
      await h.pump(entry.key);
      await h.tapGated();
      expect(find.text(entry.value), findsOneWidget);
      expect(find.text(_google), findsOneWidget);
      expect(find.text(_footer), findsOneWidget);
      expect(h.runs, 0);
    });
  }

  test('AC-1 the six FR-2 actions each have their own reason', () {
    const fr2GatedActions = [
      GatedAction.addToBasket,
      GatedAction.saveToWishlist,
      GatedAction.writeReview,
      GatedAction.saveAddress,
      GatedAction.checkout,
      GatedAction.enableNotifications,
    ];
    expect(fr2GatedActions.toSet(), _reasons.keys.toSet());
  });

  testWidgets('AC-2 dismissing with close changes nothing', (tester) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.byTooltip('Close'));
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 0);
    expect(h.location, '/screen');
    expect(h.container.read(userSessionProvider), SessionStatus.guest);
  });

  testWidgets('AC-2 a swipe down dismisses with no change', (tester) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.fling(find.text(_footer), const Offset(0, 600), 2000);
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 0);
    expect(h.google.calls, 0);
    expect(h.location, '/screen');
  });

  testWidgets('AC-4 the sheet cannot be dismissed while signing in, so the '
      'action still runs once', (tester) async {
    final h = _Harness(tester);
    h.google.gate = Completer<void>();
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pump();
    await tester.tap(find.byTooltip('Close'));
    await tester.pump();
    await tester.tapAt(const Offset(5, 5)); // the barrier
    await tester.pump();
    expect(find.text(_footer), findsOneWidget);
    h.google.gate!.complete();
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 1);
  });

  testWidgets('AC-4 a drag down while signing in still runs the action '
      'once after success', (tester) async {
    final h = _Harness(tester);
    h.google.gate = Completer<void>();
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pump();
    await tester.fling(find.text(_footer), const Offset(0, 600), 2000);
    await tester.pumpAndSettle();
    expect(h.runs, 0, reason: 'sign-in still running');
    h.google.gate!.complete();
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.container.read(userSessionProvider), SessionStatus.signedIn);
    expect(h.runs, 1);
    expect(h.location, '/screen');
  });

  testWidgets('AC-2 a drag down while signing in, then a cancel, runs '
      'nothing', (tester) async {
    final h = _Harness(tester);
    h.google
      ..gate = Completer<void>()
      ..outcome = SignInOutcome.cancelled;
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pump();
    await tester.fling(find.text(_footer), const Offset(0, 600), 2000);
    await tester.pumpAndSettle();
    h.google.gate!.complete();
    await tester.pumpAndSettle();
    expect(h.container.read(userSessionProvider), SessionStatus.guest);
    expect(h.runs, 0);
    expect(h.location, '/screen');
  });

  testWidgets('AC-2 a dismiss after a failed attempt runs nothing', (
    tester,
  ) async {
    final h = _Harness(tester);
    h.google.outcome = SignInOutcome.failed;
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_failure), findsOneWidget);
    await tester.tap(find.byTooltip('Close'));
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 0);
  });

  testWidgets('AC-3 AC-4 success closes the sheet and runs the action once '
      'on the same route', (tester) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.container.read(userSessionProvider), SessionStatus.signedIn);
    expect(h.runs, 1);
    expect(h.location, '/screen');
  });

  testWidgets('AC-3 a cancel keeps the sheet with no message', (tester) async {
    final h = _Harness(tester);
    h.google.outcome = SignInOutcome.cancelled;
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsOneWidget);
    expect(find.text(_failure), findsNothing);
    expect(h.runs, 0);
  });

  testWidgets('AC-3 a failure shows the inline message and allows a retry', (
    tester,
  ) async {
    final h = _Harness(tester);
    h.google.error = StateError('network');
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_failure), findsOneWidget);
    expect(h.runs, 0);

    h.google.error = null;
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 1);
    expect(h.google.calls, 2);
  });

  testWidgets('AC-3 a failed outcome shows the same inline message', (
    tester,
  ) async {
    final h = _Harness(tester);
    h.google.outcome = SignInOutcome.failed;
    await h.pump(GatedAction.saveAddress);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pumpAndSettle();
    expect(find.text(_failure), findsOneWidget);
  });

  testWidgets('AC-2 a second tap while signing in is ignored', (tester) async {
    final h = _Harness(tester);
    h.google.gate = Completer<void>();
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    await tester.tap(find.text(_google));
    await tester.pump();
    await tester.tap(find.text(_google));
    await tester.pump();
    expect(h.google.calls, 1);
    h.google.gate!.complete();
    await tester.pumpAndSettle();
    expect(h.runs, 1);
  });

  testWidgets('AC-4 a signed-in user runs the action with no sheet', (
    tester,
  ) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.checkout);
    h.backend.setSignedIn(true);
    await tester.pumpAndSettle();
    await h.tapGated();
    expect(find.text(_footer), findsNothing);
    expect(h.runs, 1);
  });

  testWidgets('AC-3 no methods: the reason and the unavailable line, '
      'no provider buttons', (tester) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.writeReview, adapters: const []);
    await h.tapGated();
    expect(find.text(_reasons[GatedAction.writeReview]!), findsOneWidget);
    expect(find.text(_unavailable), findsOneWidget);
    expect(find.byType(FilledButton), findsNothing);
  });

  testWidgets('C-M4 the provider and close buttons have semantic labels', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    final h = _Harness(tester);
    await h.pump(GatedAction.addToBasket);
    await h.tapGated();
    expect(find.bySemanticsLabel(_google), findsOneWidget);
    expect(
      tester.getSemantics(find.byTooltip('Close')),
      containsSemantics(tooltip: 'Close', isButton: true),
    );
    handle.dispose();
  });

  group('AC-4 guest tabs', () {
    Future<ProviderContainer> pumpApp(
      WidgetTester tester,
      FakeAuthBackend backend,
      FakeSignInAdapter adapter,
    ) => pumpBrowseApp(tester, extra: authOverrides(backend, [adapter]));

    String location(ProviderContainer c) =>
        c.read(routerProvider).routerDelegate.currentConfiguration.uri.path;

    for (final (tab, label, message) in [
      ('/basket', 'Basket', 'Make an account to start filling a basket'),
      ('/orders', 'Orders', 'Your pretend parcels will show up here'),
    ]) {
      testWidgets('"Create an account" on $label signs in and stays', (
        tester,
      ) async {
        final backend = FakeAuthBackend();
        final adapter = FakeSignInAdapter(SignInMethod.google, backend);
        final c = await pumpApp(tester, backend, adapter);
        await tester.tap(find.text(label));
        await tester.pumpAndSettle();
        expect(find.text(message), findsOneWidget);

        await tester.tap(find.text('Create an account'));
        await tester.pumpAndSettle();
        expect(find.text(_footer), findsOneWidget);
        await tester.tap(find.text(_google));
        await tester.pumpAndSettle();

        expect(find.text(_footer), findsNothing);
        expect(find.text(message), findsNothing);
        expect(location(c), tab);
        expect(c.read(userSessionProvider), SessionStatus.signedIn);
      });
    }

    testWidgets('the Orders sheet says why', (tester) async {
      final backend = FakeAuthBackend();
      await pumpApp(
        tester,
        backend,
        FakeSignInAdapter(SignInMethod.google, backend),
      );
      await tester.tap(find.text('Orders'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Create an account'));
      await tester.pumpAndSettle();
      expect(
        find.text('Create a free account to see your orders'),
        findsOneWidget,
      );
    });
  });

  testWidgets('AC-2 Spanish copy', (tester) async {
    final h = _Harness(tester);
    await h.pump(GatedAction.addToBasket);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: h.container,
        child: MaterialApp.router(
          routerConfig: h.router,
          theme: SimianTheme.light(),
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          locale: const Locale('es'),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await h.tapGated();
    expect(
      find.text('Crea una cuenta gratis para llenar tu cesta'),
      findsOneWidget,
    );
    expect(find.text('Continuar con Google'), findsOneWidget);
  });
}

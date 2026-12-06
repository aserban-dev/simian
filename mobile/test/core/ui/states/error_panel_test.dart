// FR-42.AC-2 / AC-3: inline error panel with a way forward, never a dialog.
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/errors/app_error_code.dart';
import 'package:simian/core/errors/error_mapper.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/ui/states/error_panel.dart';

import 'states_harness.dart';

final _request = RequestOptions(path: '/x');

/// The four FR-42.AC-1 cases as the app receives them.
final Map<String, Object> _fourCases = {
  'offline': DioException.connectionError(requestOptions: _request, reason: ''),
  'unreachable': DioException(
    requestOptions: _request,
    type: DioExceptionType.receiveTimeout,
  ),
  'backend': DioException.badResponse(
    statusCode: 503,
    requestOptions: _request,
    response: Response(
      requestOptions: _request,
      statusCode: 503,
      data: {'code': 'unavailable', 'detail': 'pool exhausted at db:5432'},
    ),
  ),
  'purchase': AppErrorCode.storePurchaseFailed,
};

void main() {
  for (final locale in const [Locale('en'), Locale('es')]) {
    final l10n = lookupAppLocalizations(locale);

    testWidgets('FR-42.AC-2 four distinct inline messages with Retry '
        '(${locale.languageCode})', (tester) async {
      final shown = <String>{};
      for (final entry in _fourCases.entries) {
        var retries = 0;
        await pumpState(
          tester,
          ErrorPanel(error: entry.value, onRetry: () => retries++),
          locale: locale,
        );
        final code = appErrorCodeOf(entry.value);
        final message = errorMessage(l10n, code);
        expect(find.text(message), findsOneWidget, reason: entry.key);
        shown.add(message);
        expect(find.text(l10n.retry), findsOneWidget);
        expect(find.byType(Dialog), findsNothing);
        expect(find.byType(AlertDialog), findsNothing);
        await tester.tap(find.text(l10n.retry));
        expect(retries, 1);
      }
      expect(shown, hasLength(4));
    });
  }

  testWidgets('FR-42.AC-4 no server text or status code reaches the UI', (
    tester,
  ) async {
    await pumpState(
      tester,
      ErrorPanel(error: _fourCases['backend']!, onRetry: () {}),
    );
    expect(find.textContaining('5432'), findsNothing);
    expect(find.textContaining('503'), findsNothing);
    expect(find.textContaining('pool'), findsNothing);
  });

  testWidgets('FR-42.AC-2 not found offers Go to Home under a GoRouter', (
    tester,
  ) async {
    final notFound = DioException.badResponse(
      statusCode: 404,
      requestOptions: _request,
      response: Response(
        requestOptions: _request,
        statusCode: 404,
        data: {'code': 'not_found'},
      ),
    );
    await pumpState(
      tester,
      ErrorPanel(error: notFound, onRetry: () {}),
      withRouter: true,
    );
    expect(find.text('Retry'), findsOneWidget);
    expect(find.text('Go to Home'), findsOneWidget);
    await tester.tap(find.text('Go to Home'));
    await tester.pumpAndSettle();
    expect(find.text(shopMarker), findsOneWidget);
  });

  testWidgets('FR-42.AC-2 Go to Home is absent when retry helps or no router', (
    tester,
  ) async {
    await pumpState(
      tester,
      ErrorPanel(error: AppErrorCode.offline, onRetry: () {}),
      withRouter: true,
    );
    expect(find.text('Go to Home'), findsNothing);

    await pumpState(
      tester,
      ErrorPanel(error: AppErrorCode.notFound, onRetry: () {}),
    );
    expect(find.text('Retry'), findsOneWidget);
    expect(find.text('Go to Home'), findsNothing);
  });

  testWidgets('FR-42.AC-2 deviceOnline turns offline into unreachable', (
    tester,
  ) async {
    final l10n = lookupAppLocalizations(const Locale('en'));
    await pumpState(
      tester,
      ErrorPanel(
        error: _fourCases['offline']!,
        onRetry: () {},
        deviceOnline: true,
      ),
    );
    expect(find.text(l10n.errorUnreachable), findsOneWidget);
  });

  testWidgets('FR-42.AC-2 the message is a live region; the icon is labelled', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    final l10n = lookupAppLocalizations(const Locale('en'));
    await pumpState(
      tester,
      ErrorPanel(error: AppErrorCode.offline, onRetry: () {}),
    );
    expect(
      tester.getSemantics(find.text(l10n.errorOffline)),
      containsSemantics(isLiveRegion: true, label: l10n.errorOffline),
    );
    expect(find.bySemanticsLabel(l10n.errorIconLabel), findsOneWidget);
    expect(
      tester.getSemantics(find.text(l10n.retry)),
      containsSemantics(isButton: true, label: l10n.retry),
    );
    handle.dispose();
  });
}

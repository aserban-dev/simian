// FR-42.AC-1: every error maps to a code and every code to localised copy.
import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/errors/app_error_code.dart';
import 'package:simian/core/errors/error_mapper.dart';
import 'package:simian/core/l10n/app_localizations.dart';

final _request = RequestOptions(path: '/products');

DioException _bad(Object? body, {int status = 500}) => DioException.badResponse(
  statusCode: status,
  requestOptions: _request,
  response: Response(requestOptions: _request, statusCode: status, data: body),
);

DioException _ofType(DioExceptionType type) =>
    DioException(requestOptions: _request, type: type);

void main() {
  group('FR-42.AC-1 appErrorCodeOf', () {
    test('a problem code in a Map body maps to its AppErrorCode', () {
      expect(
        appErrorCodeOf(_bad({'code': 'rate_limited'}, status: 429)),
        AppErrorCode.rateLimited,
      );
    });

    test('a problem code in a JSON string body maps too', () {
      expect(
        appErrorCodeOf(_bad('{"code":"not_found","title":"x"}', status: 404)),
        AppErrorCode.notFound,
      );
    });

    test('every AD-12 wire code round-trips', () {
      for (final c in AppErrorCode.values.where((c) => c.problemCode != null)) {
        expect(appErrorCodeOf(_bad({'code': c.problemCode})), c);
      }
    });

    test(
      'unknown code, no body, non-JSON body (4xx) and non-Dio errors → unknown',
      () {
        AppErrorCode of4xx(Object? body) =>
            appErrorCodeOf(_bad(body, status: 418));
        expect(of4xx({'code': 'teapot'}), AppErrorCode.unknown);
        expect(of4xx(null), AppErrorCode.unknown);
        expect(of4xx('<html>oops</html>'), AppErrorCode.unknown);
        expect(of4xx({'code': 42}), AppErrorCode.unknown);
        expect(of4xx([1, 2]), AppErrorCode.unknown);
        expect(appErrorCodeOf(StateError('boom')), AppErrorCode.unknown);
        expect(appErrorCodeOf('text'), AppErrorCode.unknown);
        expect(
          appErrorCodeOf(_ofType(DioExceptionType.cancel)),
          AppErrorCode.unknown,
        );
      },
    );

    test('a 5xx without a known problem code is a backend error', () {
      for (final status in [500, 502, 503, 504]) {
        expect(
          appErrorCodeOf(_bad('<html>Bad Gateway</html>', status: status)),
          AppErrorCode.unavailable,
        );
      }
      expect(appErrorCodeOf(_bad(null, status: 503)), AppErrorCode.unavailable);
      expect(
        appErrorCodeOf(_bad({'code': 'teapot'}, status: 502)),
        AppErrorCode.unavailable,
      );
      // A known code still wins over the status.
      expect(
        appErrorCodeOf(_bad({'code': 'rate_limited'}, status: 503)),
        AppErrorCode.rateLimited,
      );
    });

    test('a connection error is offline unless the device is online', () {
      final e = DioException.connectionError(
        requestOptions: _request,
        reason: 'x',
      );
      expect(appErrorCodeOf(e), AppErrorCode.offline);
      expect(appErrorCodeOf(e, deviceOnline: false), AppErrorCode.offline);
      expect(appErrorCodeOf(e, deviceOnline: true), AppErrorCode.unreachable);
    });

    test('a timeout is unreachable unless the device is offline', () {
      for (final t in [
        DioExceptionType.connectionTimeout,
        DioExceptionType.sendTimeout,
        DioExceptionType.receiveTimeout,
      ]) {
        expect(appErrorCodeOf(_ofType(t)), AppErrorCode.unreachable);
        expect(
          appErrorCodeOf(_ofType(t), deviceOnline: true),
          AppErrorCode.unreachable,
        );
        expect(
          appErrorCodeOf(_ofType(t), deviceOnline: false),
          AppErrorCode.offline,
        );
      }
    });

    test('an AppErrorCode passes through (storePurchaseFailed)', () {
      expect(
        appErrorCodeOf(AppErrorCode.storePurchaseFailed),
        AppErrorCode.storePurchaseFailed,
      );
      expect(AppErrorCode.storePurchaseFailed.problemCode, isNull);
    });
  });

  group('FR-42.AC-1 errorMessage', () {
    for (final locale in AppLocalizations.supportedLocales) {
      final l10n = lookupAppLocalizations(locale);

      test('every code has non-empty copy (${locale.languageCode})', () {
        for (final c in AppErrorCode.values) {
          expect(errorMessage(l10n, c), isNotEmpty, reason: '$c');
        }
      });

      test(
        'unknown maps to the generic retry copy (${locale.languageCode})',
        () {
          expect(errorMessage(l10n, AppErrorCode.unknown), l10n.errorGeneric);
        },
      );

      test('the four FR-42 cases are distinct (${locale.languageCode})', () {
        final messages = {
          errorMessage(l10n, AppErrorCode.offline),
          errorMessage(l10n, AppErrorCode.unreachable),
          errorMessage(l10n, AppErrorCode.internal),
          errorMessage(l10n, AppErrorCode.storePurchaseFailed),
        };
        expect(messages, hasLength(4));
        expect(
          errorMessage(l10n, AppErrorCode.unavailable),
          errorMessage(l10n, AppErrorCode.internal),
        );
      });
    }

    test('en and es copy differ', () {
      final en = lookupAppLocalizations(const Locale('en'));
      final es = lookupAppLocalizations(const Locale('es'));
      for (final c in AppErrorCode.values) {
        expect(errorMessage(en, c), isNot(errorMessage(es, c)), reason: '$c');
      }
    });
  });

  test('FR-42.AC-2 retryLikelyHelps is false only where retry cannot help', () {
    const noRetry = {
      AppErrorCode.notFound,
      AppErrorCode.validationFailed,
      AppErrorCode.geocodeNoMatch,
      AppErrorCode.unauthenticated,
      AppErrorCode.integrityRequired,
    };
    for (final c in AppErrorCode.values) {
      expect(retryLikelyHelps(c), !noRetry.contains(c), reason: '$c');
    }
  });
}

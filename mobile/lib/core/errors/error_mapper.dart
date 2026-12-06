import 'dart:convert';

import 'package:dio/dio.dart';

import '../l10n/app_localizations.dart';
import 'app_error_code.dart';

/// Maps any thrown [error] to an [AppErrorCode] (AD-12). Never throws.
///
/// A problem+json response maps by its `code`; a 5xx without a known code
/// maps to [AppErrorCode.unavailable]. Without a connectivity service
/// a `connectionError` is taken as no internet and a timeout as an unreachable
/// backend; [deviceOnline], when known, overrides that guess.
AppErrorCode appErrorCodeOf(Object error, {bool? deviceOnline}) {
  if (error is AppErrorCode) return error;
  if (error is! DioException) return AppErrorCode.unknown;
  switch (error.type) {
    case DioExceptionType.connectionError:
      return deviceOnline == true
          ? AppErrorCode.unreachable
          : AppErrorCode.offline;
    case DioExceptionType.connectionTimeout:
    case DioExceptionType.sendTimeout:
    case DioExceptionType.receiveTimeout:
      return deviceOnline == false
          ? AppErrorCode.offline
          : AppErrorCode.unreachable;
    case DioExceptionType.badResponse:
      final code = AppErrorCode.fromProblemCode(
        _problemCode(error.response?.data),
      );
      // A 5xx without a known problem code (for example an HTML 502 from a
      // proxy) is still a backend error.
      if (code == AppErrorCode.unknown &&
          (error.response?.statusCode ?? 0) >= 500) {
        return AppErrorCode.unavailable;
      }
      return code;
    case DioExceptionType.transformTimeout:
    case DioExceptionType.badCertificate:
    case DioExceptionType.cancel:
    case DioExceptionType.unknown:
      return AppErrorCode.unknown;
  }
}

/// The `code` of a problem+json body given as a map or a JSON string.
String? _problemCode(Object? body) {
  try {
    final decoded = body is String ? jsonDecode(body) : body;
    if (decoded is Map) {
      final code = decoded['code'];
      if (code is String) return code;
    }
  } on FormatException {
    // Not JSON: no code.
  }
  return null;
}

/// The localised "what happened + next step" copy for [code].
String errorMessage(AppLocalizations l10n, AppErrorCode code) => switch (code) {
  AppErrorCode.offline => l10n.errorOffline,
  AppErrorCode.unreachable => l10n.errorUnreachable,
  AppErrorCode.internal || AppErrorCode.unavailable => l10n.errorBackend,
  AppErrorCode.storePurchaseFailed => l10n.errorStorePurchaseFailed,
  AppErrorCode.unauthenticated => l10n.errorUnauthenticated,
  AppErrorCode.notFound => l10n.errorNotFound,
  AppErrorCode.validationFailed => l10n.errorValidationFailed,
  AppErrorCode.priceChanged => l10n.errorPriceChanged,
  AppErrorCode.cardDeclined => l10n.errorCardDeclined,
  AppErrorCode.geocodeNoMatch => l10n.errorGeocodeNoMatch,
  AppErrorCode.rateLimited => l10n.errorRateLimited,
  AppErrorCode.integrityRequired => l10n.errorIntegrityRequired,
  AppErrorCode.unknown => l10n.errorGeneric,
};

/// Whether repeating the same request is likely to succeed.
bool retryLikelyHelps(AppErrorCode code) => switch (code) {
  AppErrorCode.notFound ||
  AppErrorCode.validationFailed ||
  AppErrorCode.geocodeNoMatch ||
  AppErrorCode.unauthenticated ||
  AppErrorCode.integrityRequired => false,
  _ => true,
};

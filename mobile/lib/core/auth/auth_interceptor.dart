import 'package:dio/dio.dart';

import '../errors/app_error_code.dart';
import '../errors/error_mapper.dart';

/// What [AuthInterceptor] needs from the session (`UserSession`).
typedef BearerSession = ({
  Future<String?> Function({bool forceRefresh}) idToken,
  Future<void> Function() expire,
});

/// Sends the ID token on `bearerAuth` operations only (AD-13): the generated
/// client names the scheme in `extra['secure']`. A 401 `unauthenticated`
/// gets one forced token refresh and one retry; if the retry is a 401
/// `unauthenticated` too, the session expires and the error is passed on.
/// Public operations never carry `Authorization`. Tokens are never logged.
class AuthInterceptor extends Interceptor {
  AuthInterceptor(this._dio, this._session);

  final Dio _dio;
  final BearerSession _session;

  static const _retried = 'simian.auth_retried';
  static const _header = 'Authorization';

  /// Whether the generated request names the `bearerAuth` scheme.
  static bool isBearerOperation(RequestOptions o) {
    final secure = o.extra['secure'];
    return secure is List &&
        secure.any((s) => s is Map && s['name'] == 'bearerAuth');
  }

  static bool _isUnauthenticated(DioException e) =>
      e.response?.statusCode == 401 &&
      appErrorCodeOf(e) == AppErrorCode.unauthenticated;

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    if (!isBearerOperation(options)) {
      options.headers.remove(_header);
      return handler.next(options);
    }
    // A retry already carries the refreshed token.
    if (options.extra[_retried] == true) return handler.next(options);
    final token = await _session.idToken(forceRefresh: false);
    if (token == null) {
      options.headers.remove(_header);
    } else {
      options.headers[_header] = 'Bearer $token';
    }
    handler.next(options);
  }

  @override
  Future<void> onError(
    DioException err,
    ErrorInterceptorHandler handler,
  ) async {
    final o = err.requestOptions;
    if (!isBearerOperation(o) ||
        o.extra[_retried] == true ||
        !_isUnauthenticated(err)) {
      return handler.next(err);
    }
    final token = await _session.idToken(forceRefresh: true);
    // A guest, or no fresh token: nothing to retry and nothing to clear.
    if (token == null) return handler.next(err);
    final retry = o.copyWith(
      headers: {...o.headers, _header: 'Bearer $token'},
      extra: {...o.extra, _retried: true},
    );
    try {
      handler.resolve(await _dio.fetch<dynamic>(retry));
    } on DioException catch (e) {
      if (_isUnauthenticated(e)) await _session.expire();
      handler.next(e);
    }
  }
}

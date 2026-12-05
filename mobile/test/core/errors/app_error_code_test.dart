import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/errors/app_error_code.dart';

void main() {
  test('AC-2 every AD-12 problem code maps to its enum value', () {
    const wire = {
      'unauthenticated': AppErrorCode.unauthenticated,
      'not_found': AppErrorCode.notFound,
      'validation_failed': AppErrorCode.validationFailed,
      'price_changed': AppErrorCode.priceChanged,
      'card_declined': AppErrorCode.cardDeclined,
      'geocode_no_match': AppErrorCode.geocodeNoMatch,
      'rate_limited': AppErrorCode.rateLimited,
      'integrity_required': AppErrorCode.integrityRequired,
      'unavailable': AppErrorCode.unavailable,
      'internal': AppErrorCode.internal,
    };
    wire.forEach(
      (code, expected) => expect(AppErrorCode.fromProblemCode(code), expected),
    );
  });

  test('AC-2 an unknown or missing code maps to unknown', () {
    expect(AppErrorCode.fromProblemCode('teapot'), AppErrorCode.unknown);
    expect(AppErrorCode.fromProblemCode(null), AppErrorCode.unknown);
  });

  test('AC-2 transport codes are not reachable from the wire', () {
    expect(AppErrorCode.fromProblemCode('offline'), AppErrorCode.unknown);
    expect(AppErrorCode.fromProblemCode('unreachable'), AppErrorCode.unknown);
  });
}

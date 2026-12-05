import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/delivery/parcel_position.dart';

void main() {
  const origin = GeoPoint(latitude: 40.0, longitude: -4.0);
  const destination = GeoPoint(latitude: 42.0, longitude: 2.0);
  final shippedAt = DateTime.utc(2026, 12, 6);
  final deliveredAt = DateTime.utc(2026, 12, 10);
  final span = deliveredAt.difference(shippedAt);

  GeoPoint at(DateTime now) =>
      positionAt(origin, destination, shippedAt, deliveredAt, now);

  void expectPoint(GeoPoint actual, double latitude, double longitude) {
    expect(actual.latitude, closeTo(latitude, 1e-9));
    expect(actual.longitude, closeTo(longitude, 1e-9));
  }

  test('AC-2 before shipped_at the parcel is at the origin', () {
    expect(at(shippedAt.subtract(const Duration(days: 1))), origin);
    expect(at(shippedAt.subtract(const Duration(microseconds: 1))), origin);
  });

  test('AC-2 at shipped_at the parcel is at the origin', () {
    expect(at(shippedAt), origin);
  });

  test('AC-2 at a quarter of the time the parcel is a quarter of the way', () {
    expectPoint(at(shippedAt.add(span ~/ 4)), 40.5, -2.5);
  });

  test('AC-2 at the midpoint the parcel is halfway in lat and lng', () {
    expectPoint(at(shippedAt.add(span ~/ 2)), 41.0, -1.0);
  });

  test('AC-2 at and after delivered_at the parcel is at the destination', () {
    expect(at(deliveredAt), destination);
    expect(at(deliveredAt.add(const Duration(days: 30))), destination);
  });

  test('AC-2 elapsed fraction is clamped to [0, 1]', () {
    expect(
      elapsedFraction(
        shippedAt,
        deliveredAt,
        shippedAt.subtract(const Duration(days: 2)),
      ),
      0.0,
    );
    expect(elapsedFraction(shippedAt, deliveredAt, shippedAt), 0.0);
    expect(
      elapsedFraction(shippedAt, deliveredAt, shippedAt.add(span ~/ 2)),
      0.5,
    );
    expect(elapsedFraction(shippedAt, deliveredAt, deliveredAt), 1.0);
    expect(
      elapsedFraction(
        shippedAt,
        deliveredAt,
        deliveredAt.add(const Duration(days: 2)),
      ),
      1.0,
    );
  });

  test('AC-2 the fraction does not depend on the time zone of the inputs', () {
    expect(
      elapsedFraction(
        shippedAt.toLocal(),
        deliveredAt,
        shippedAt.add(span ~/ 2).toLocal(),
      ),
      0.5,
    );
  });

  test('AC-2 delivered_at not after shipped_at throws ArgumentError', () {
    expect(
      () => positionAt(origin, destination, shippedAt, shippedAt, shippedAt),
      throwsArgumentError,
    );
    expect(
      () => positionAt(origin, destination, deliveredAt, shippedAt, shippedAt),
      throwsArgumentError,
    );
    expect(
      () => elapsedFraction(deliveredAt, shippedAt, shippedAt),
      throwsArgumentError,
    );
  });

  test('AC-2 GeoPoint has value equality', () {
    expect(
      const GeoPoint(latitude: 1.5, longitude: 2.5),
      const GeoPoint(latitude: 1.5, longitude: 2.5),
    );
    expect(
      const GeoPoint(latitude: 1.5, longitude: 2.5).hashCode,
      const GeoPoint(latitude: 1.5, longitude: 2.5).hashCode,
    );
    expect(
      const GeoPoint(latitude: 1.5, longitude: 2.5),
      isNot(const GeoPoint(latitude: 2.5, longitude: 1.5)),
    );
  });
}

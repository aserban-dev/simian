// QA expansion for story 6-1 (Eufrosina (QA)): interior, monotonicity and
// cross-function cases beyond the developer's boundary tests. Every test
// name carries its acceptance criterion ID (T-1); `now` is always injected
// (T-5).
import 'package:flutter_test/flutter_test.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:simian/core/delivery/delivery_stage.dart';
import 'package:simian/core/delivery/delivery_window.dart';
import 'package:simian/core/delivery/parcel_position.dart';

void main() {
  final processingAt = DateTime.utc(2026, 12, 5, 10);
  final shippedAt = DateTime.utc(2026, 12, 6, 9);
  final outForDeliveryAt = DateTime.utc(2026, 12, 8, 7);
  final deliveredAt = DateTime.utc(2026, 12, 9, 15);
  final timestamps = DeliveryTimestamps(
    processingAt: processingAt,
    shippedAt: shippedAt,
    outForDeliveryAt: outForDeliveryAt,
    deliveredAt: deliveredAt,
  );
  const origin = GeoPoint(latitude: 51.5, longitude: -0.1);
  const destination = GeoPoint(latitude: 48.9, longitude: 2.35);

  DateTime midpoint(DateTime a, DateTime b) => a.add(b.difference(a) ~/ 2);

  GeoPoint at(DateTime now) =>
      positionAt(origin, destination, shippedAt, deliveredAt, now);

  group('AC-1 stage_at inside each interval', () {
    final cases = <String, (DateTime, DeliveryStage)>{
      'order placed': (
        processingAt.subtract(const Duration(hours: 1)),
        DeliveryStage.orderPlaced,
      ),
      'processing': (
        midpoint(processingAt, shippedAt),
        DeliveryStage.processing,
      ),
      'shipped': (midpoint(shippedAt, outForDeliveryAt), DeliveryStage.shipped),
      'out for delivery': (
        midpoint(outForDeliveryAt, deliveredAt),
        DeliveryStage.outForDelivery,
      ),
      'delivered': (
        deliveredAt.add(const Duration(hours: 1)),
        DeliveryStage.delivered,
      ),
    };
    cases.forEach((name, c) {
      test('AC-1 midway through $name', () {
        expect(stageAt(timestamps, c.$1), c.$2);
      });
    });
  });

  test('AC-1 stage never goes backwards as now advances', () {
    final start = processingAt.subtract(const Duration(hours: 2));
    final end = deliveredAt.add(const Duration(hours: 2));
    final step = const Duration(minutes: 30);
    var previous = stageAt(timestamps, start);
    final seen = <DeliveryStage>{previous};
    for (var now = start.add(step); !now.isAfter(end); now = now.add(step)) {
      final stage = stageAt(timestamps, now);
      expect(
        stage.index,
        greaterThanOrEqualTo(previous.index),
        reason: 'stage went from $previous to $stage at $now',
      );
      previous = stage;
      seen.add(stage);
    }
    expect(seen, DeliveryStage.values.toSet());
  });

  test('AC-1 stage_at gives the same answer when called twice (pure)', () {
    final now = midpoint(shippedAt, outForDeliveryAt);
    expect(stageAt(timestamps, now), stageAt(timestamps, now));
  });

  test('AC-1 out-of-order timestamps given in local time also throw', () {
    expect(
      () => DeliveryTimestamps(
        processingAt: processingAt.toLocal(),
        shippedAt: outForDeliveryAt.toLocal(),
        outForDeliveryAt: shippedAt,
        deliveredAt: deliveredAt,
      ),
      throwsArgumentError,
    );
  });

  test('AC-2 the parcel stays at the origin in every pre-shipping stage', () {
    final placed = processingAt.subtract(const Duration(hours: 1));
    final processing = midpoint(processingAt, shippedAt);
    expect(stageAt(timestamps, placed), DeliveryStage.orderPlaced);
    expect(stageAt(timestamps, processing), DeliveryStage.processing);
    expect(at(placed), origin);
    expect(at(processing), origin);
  });

  test('AC-2 the parcel moves during shipped and out for delivery', () {
    final shipped = midpoint(shippedAt, outForDeliveryAt);
    final outForDelivery = midpoint(outForDeliveryAt, deliveredAt);
    expect(at(shipped), isNot(origin));
    expect(at(shipped), isNot(destination));
    expect(at(outForDelivery), isNot(origin));
    expect(at(outForDelivery), isNot(destination));
  });

  test('AC-2 the parcel is at the destination once delivered', () {
    expect(stageAt(timestamps, deliveredAt), DeliveryStage.delivered);
    expect(at(deliveredAt), destination);
  });

  test('AC-2 every position lies on the straight line, moving forward', () {
    final span = deliveredAt.difference(shippedAt);
    var previousFraction = 0.0;
    for (var i = 0; i <= 20; i++) {
      final now = shippedAt.add(span * (i / 20));
      final fraction = elapsedFraction(shippedAt, deliveredAt, now);
      expect(fraction, inInclusiveRange(0.0, 1.0));
      expect(fraction, greaterThanOrEqualTo(previousFraction));
      previousFraction = fraction;
      final p = at(now);
      expect(
        p.latitude,
        closeTo(
          origin.latitude + (destination.latitude - origin.latitude) * fraction,
          1e-9,
        ),
      );
      expect(
        p.longitude,
        closeTo(
          origin.longitude +
              (destination.longitude - origin.longitude) * fraction,
          1e-9,
        ),
      );
    }
  });

  test('AC-2 the fraction is exact at the microsecond level', () {
    final oneMicro = shippedAt.add(const Duration(microseconds: 1));
    final fraction = elapsedFraction(shippedAt, deliveredAt, oneMicro);
    expect(fraction, greaterThan(0.0));
    expect(fraction, lessThan(1e-9));
    final lastMicro = deliveredAt.subtract(const Duration(microseconds: 1));
    final last = elapsedFraction(shippedAt, deliveredAt, lastMicro);
    expect(last, lessThan(1.0));
    expect(last, greaterThan(1.0 - 1e-9));
  });

  test('AC-2 the same origin and destination give that point throughout', () {
    expect(
      positionAt(
        origin,
        origin,
        shippedAt,
        deliveredAt,
        midpoint(shippedAt, deliveredAt),
      ),
      origin,
    );
  });

  group('AC-3 delivery window', () {
    setUpAll(() async {
      await initializeDateFormatting();
    });

    DateTime local(int y, int m, int d, int h) => DateTime(y, m, d, h).toUtc();

    test('AC-3 a window across two months of the same year', () {
      expect(
        formatDeliveryWindow(
          local(2026, 11, 30, 9),
          local(2026, 12, 1, 17),
          'en',
        ),
        'Mon 30 Nov – Tue 1 Dec',
      );
    });

    test('AC-3 a window spanning several days in one month', () {
      expect(
        formatDeliveryWindow(
          local(2026, 12, 7, 9),
          local(2026, 12, 10, 17),
          'en',
        ),
        'Mon 7 – Thu 10 Dec',
      );
    });

    test('AC-3 equal instants are allowed and show a single day', () {
      final t = local(2026, 12, 8, 12);
      expect(formatDeliveryWindow(t, t, 'en'), 'Tue 8 Dec');
    });

    test('AC-3 local and UTC inputs for the same instants agree', () {
      final start = local(2026, 12, 8, 9);
      final end = local(2026, 12, 9, 17);
      expect(
        formatDeliveryWindow(start.toLocal(), end.toLocal(), 'en'),
        formatDeliveryWindow(start, end, 'en'),
      );
    });

    test('AC-3 the window is built from the order timestamps', () {
      // The fixture's out_for_delivery_at and delivered_at, read in the
      // device time zone, give the expected local dates.
      final start = outForDeliveryAt.toLocal();
      final end = deliveredAt.toLocal();
      final text = formatDeliveryWindow(outForDeliveryAt, deliveredAt, 'en');
      expect(text, contains('${start.day}'));
      expect(text, contains('${end.day}'));
    });
  });
}

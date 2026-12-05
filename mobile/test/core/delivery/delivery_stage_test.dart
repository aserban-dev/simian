import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/delivery/delivery_stage.dart';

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
  const microsecond = Duration(microseconds: 1);

  test('AC-1 before processing_at the order is placed', () {
    expect(
      stageAt(timestamps, processingAt.subtract(const Duration(days: 1))),
      DeliveryStage.orderPlaced,
    );
  });

  test('AC-1 each boundary instant belongs to the later stage', () {
    expect(stageAt(timestamps, processingAt), DeliveryStage.processing);
    expect(stageAt(timestamps, shippedAt), DeliveryStage.shipped);
    expect(stageAt(timestamps, outForDeliveryAt), DeliveryStage.outForDelivery);
    expect(stageAt(timestamps, deliveredAt), DeliveryStage.delivered);
  });

  test('AC-1 one microsecond before a boundary is the previous stage', () {
    expect(
      stageAt(timestamps, processingAt.subtract(microsecond)),
      DeliveryStage.orderPlaced,
    );
    expect(
      stageAt(timestamps, shippedAt.subtract(microsecond)),
      DeliveryStage.processing,
    );
    expect(
      stageAt(timestamps, outForDeliveryAt.subtract(microsecond)),
      DeliveryStage.shipped,
    );
    expect(
      stageAt(timestamps, deliveredAt.subtract(microsecond)),
      DeliveryStage.outForDelivery,
    );
  });

  test('AC-1 one microsecond after a boundary is still the later stage', () {
    expect(
      stageAt(timestamps, processingAt.add(microsecond)),
      DeliveryStage.processing,
    );
    expect(
      stageAt(timestamps, shippedAt.add(microsecond)),
      DeliveryStage.shipped,
    );
    expect(
      stageAt(timestamps, outForDeliveryAt.add(microsecond)),
      DeliveryStage.outForDelivery,
    );
    expect(
      stageAt(timestamps, deliveredAt.add(microsecond)),
      DeliveryStage.delivered,
    );
  });

  test('AC-1 long after delivered_at the order stays delivered', () {
    expect(
      stageAt(timestamps, deliveredAt.add(const Duration(days: 3650))),
      DeliveryStage.delivered,
    );
  });

  test('AC-1 the same instant in another time zone gives the same stage', () {
    expect(stageAt(timestamps, shippedAt.toLocal()), DeliveryStage.shipped);
    expect(
      stageAt(timestamps, shippedAt.subtract(microsecond).toLocal()),
      DeliveryStage.processing,
    );
  });

  test('AC-1 stages are declared in delivery order', () {
    expect(DeliveryStage.values, [
      DeliveryStage.orderPlaced,
      DeliveryStage.processing,
      DeliveryStage.shipped,
      DeliveryStage.outForDelivery,
      DeliveryStage.delivered,
    ]);
  });

  group('AC-1 timestamps out of order throw ArgumentError', () {
    DeliveryTimestamps build({
      DateTime? processing,
      DateTime? shipped,
      DateTime? outForDelivery,
      DateTime? delivered,
    }) => DeliveryTimestamps(
      processingAt: processing ?? processingAt,
      shippedAt: shipped ?? shippedAt,
      outForDeliveryAt: outForDelivery ?? outForDeliveryAt,
      deliveredAt: delivered ?? deliveredAt,
    );

    test('shipped_at equal to processing_at', () {
      expect(() => build(shipped: processingAt), throwsArgumentError);
    });

    test('shipped_at before processing_at', () {
      expect(
        () => build(shipped: processingAt.subtract(microsecond)),
        throwsArgumentError,
      );
    });

    test('out_for_delivery_at equal to shipped_at', () {
      expect(() => build(outForDelivery: shippedAt), throwsArgumentError);
    });

    test('delivered_at equal to out_for_delivery_at', () {
      expect(() => build(delivered: outForDeliveryAt), throwsArgumentError);
    });

    test('delivered_at before processing_at', () {
      expect(
        () => build(delivered: processingAt.subtract(microsecond)),
        throwsArgumentError,
      );
    });
  });
}

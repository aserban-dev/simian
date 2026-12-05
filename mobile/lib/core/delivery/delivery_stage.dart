/// The five delivery stages, in order (FR-26.AC-1, AD-8).
///
/// The stage is never stored; it is derived on the device from the order's
/// four stage timestamps and the current time with [stageAt].
enum DeliveryStage {
  orderPlaced,
  processing,
  shipped,
  outForDelivery,
  delivered,
}

/// The four stage timestamps the backend fixes when the order is created.
///
/// The constructor rejects timestamps that are not strictly increasing
/// (`processingAt < shippedAt < outForDeliveryAt < deliveredAt`) with an
/// [ArgumentError] instead of coercing them (C-7).
class DeliveryTimestamps {
  DeliveryTimestamps({
    required this.processingAt,
    required this.shippedAt,
    required this.outForDeliveryAt,
    required this.deliveredAt,
  }) {
    if (!processingAt.isBefore(shippedAt)) {
      throw ArgumentError.value(
        shippedAt,
        'shippedAt',
        'must be after processingAt ($processingAt)',
      );
    }
    if (!shippedAt.isBefore(outForDeliveryAt)) {
      throw ArgumentError.value(
        outForDeliveryAt,
        'outForDeliveryAt',
        'must be after shippedAt ($shippedAt)',
      );
    }
    if (!outForDeliveryAt.isBefore(deliveredAt)) {
      throw ArgumentError.value(
        deliveredAt,
        'deliveredAt',
        'must be after outForDeliveryAt ($outForDeliveryAt)',
      );
    }
  }

  final DateTime processingAt;
  final DateTime shippedAt;
  final DateTime outForDeliveryAt;
  final DateTime deliveredAt;
}

/// The stage of an order at [now] (FR-26.AC-1).
///
/// Each boundary instant belongs to the later stage: at exactly
/// [DeliveryTimestamps.shippedAt] the order is [DeliveryStage.shipped].
/// Comparisons are between instants, so the result does not depend on the
/// time zone of [now] or of the timestamps.
DeliveryStage stageAt(DeliveryTimestamps timestamps, DateTime now) {
  if (!now.isBefore(timestamps.deliveredAt)) return DeliveryStage.delivered;
  if (!now.isBefore(timestamps.outForDeliveryAt)) {
    return DeliveryStage.outForDelivery;
  }
  if (!now.isBefore(timestamps.shippedAt)) return DeliveryStage.shipped;
  if (!now.isBefore(timestamps.processingAt)) return DeliveryStage.processing;
  return DeliveryStage.orderPlaced;
}

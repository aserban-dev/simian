/// A point on the map, in degrees.
class GeoPoint {
  const GeoPoint({required this.latitude, required this.longitude});

  final double latitude;
  final double longitude;

  @override
  bool operator ==(Object other) =>
      other is GeoPoint &&
      other.latitude == latitude &&
      other.longitude == longitude;

  @override
  int get hashCode => Object.hash(latitude, longitude);

  @override
  String toString() => 'GeoPoint($latitude, $longitude)';
}

/// The elapsed fraction of the time from [shippedAt] to [deliveredAt] at
/// [now], clamped to [0, 1] (FR-27.AC-2).
///
/// Throws [ArgumentError] when [deliveredAt] is not after [shippedAt] (C-7).
double elapsedFraction(DateTime shippedAt, DateTime deliveredAt, DateTime now) {
  if (!shippedAt.isBefore(deliveredAt)) {
    throw ArgumentError.value(
      deliveredAt,
      'deliveredAt',
      'must be after shippedAt ($shippedAt)',
    );
  }
  final total = deliveredAt.difference(shippedAt).inMicroseconds;
  final elapsed = now.difference(shippedAt).inMicroseconds;
  return (elapsed / total).clamp(0.0, 1.0);
}

/// The parcel's position at [now]: the straight-line interpolation from
/// [origin] to [destination] by [elapsedFraction] (FR-27.AC-2, AD-8).
///
/// Before [shippedAt] the parcel is at [origin]; at or after [deliveredAt]
/// it is at [destination]. Throws [ArgumentError] when [deliveredAt] is not
/// after [shippedAt] (C-7).
GeoPoint positionAt(
  GeoPoint origin,
  GeoPoint destination,
  DateTime shippedAt,
  DateTime deliveredAt,
  DateTime now,
) {
  final fraction = elapsedFraction(shippedAt, deliveredAt, now);
  if (fraction == 0.0) return origin;
  if (fraction == 1.0) return destination;
  return GeoPoint(
    latitude:
        origin.latitude + (destination.latitude - origin.latitude) * fraction,
    longitude:
        origin.longitude +
        (destination.longitude - origin.longitude) * fraction,
  );
}

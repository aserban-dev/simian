import 'package:intl/intl.dart';

/// The delivery window from [outForDeliveryAt] to [deliveredAt] as dates in
/// the device time zone, formatted for [locale] (FR-26.AC-4), for example
/// `Tue 8 – Wed 9 Dec`.
///
/// Both instants are converted with [DateTime.toLocal] first. The year is
/// left out because a window spans at most a few days. The spaced en dash is
/// a locale-neutral range separator, not translatable copy. Locale data must
/// be loaded (in the app `flutter_localizations` does this). Throws
/// [ArgumentError] when [deliveredAt] is before [outForDeliveryAt] (C-7).
String formatDeliveryWindow(
  DateTime outForDeliveryAt,
  DateTime deliveredAt,
  String locale,
) {
  if (deliveredAt.isBefore(outForDeliveryAt)) {
    throw ArgumentError.value(
      deliveredAt,
      'deliveredAt',
      'must not be before outForDeliveryAt ($outForDeliveryAt)',
    );
  }
  final start = outForDeliveryAt.toLocal();
  final end = deliveredAt.toLocal();
  final full = DateFormat('EEE d MMM', locale);
  final sameYear = start.year == end.year;
  final sameMonth = sameYear && start.month == end.month;
  if (sameMonth && start.day == end.day) return full.format(start);
  final from = sameMonth
      ? DateFormat('EEE d', locale).format(start)
      : full.format(start);
  return '$from – ${full.format(end)}';
}

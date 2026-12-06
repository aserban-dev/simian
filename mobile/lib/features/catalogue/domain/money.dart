import 'package:intl/intl.dart';

/// Formats an amount in euro minor units (cents) for display in [locale],
/// for example `1999` as `€19.99` in `en` and `19,99 €` in `es`.
///
/// Money stays an `int` of minor units everywhere else; this is the only
/// place it becomes a decimal, and only for display.
String formatEurMinor(int minor, String locale) => NumberFormat.currency(
  locale: locale,
  symbol: '€',
  decimalDigits: 2,
).format(minor / 100);

/// Formats a rating average with one decimal in [locale] (`4.5`, `4,5`).
String formatRatingAverage(double average, String locale) =>
    NumberFormat('0.0', locale).format(average);

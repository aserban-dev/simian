import 'package:intl/intl.dart';

/// Formats a rating average with one decimal in [locale] (`4.5`, `4,5`).
String formatRatingAverage(double average, String locale) =>
    NumberFormat('0.0', locale).format(average);

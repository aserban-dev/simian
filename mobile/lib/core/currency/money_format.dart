import 'package:intl/intl.dart';

import 'currency.dart';

/// Converts [eurMinor] to [currency] and formats it for [locale], for example
/// `1999` as `$21.99` in `en` with USD. Money stays an `int` of minor units
/// until this point (C-6).
String formatPrice(
  int eurMinor,
  DisplayCurrency currency,
  CurrencyService service,
  String locale,
) => formatMinorIn(
  service.convertUnit(eurMinor, currency),
  currency,
  service,
  locale,
);

/// Formats [minor] units that are already in [currency] for [locale], with
/// no conversion, for example a filter bound the user typed in USD.
String formatMinorIn(
  int minor,
  DisplayCurrency currency,
  CurrencyService service,
  String locale,
) {
  final digits = service.source.rate(currency).minorDigits;
  var divisor = 1;
  for (var i = 0; i < digits; i++) {
    divisor *= 10;
  }
  return NumberFormat.simpleCurrency(
    locale: locale,
    name: currency.code,
    decimalDigits: digits,
  ).format(minor / divisor);
}

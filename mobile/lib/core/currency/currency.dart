/// Display currencies and the one money conversion rule (AD-4, ADR 0030, FR-30,
/// FR-31), the Dart mirror of the backend's `domain::currency`.
///
/// Money is integer EUR minor units. A rate is `ratePpm`: target-currency minor
/// units per EUR minor unit, times 1 000 000. This directory is the only place in
/// `lib/` that may multiply by a rate (`test/core/currency/rate_use_lint_test.dart`).
/// Callers take a [CurrencyService] over a [RateSource], never the phase-1
/// constants (FR-31.AC-3).
///
/// Range: Dart `int` is 64-bit on iOS and Android, so `eurMinor * ratePpm` must
/// fit a signed 64-bit integer; `backend/openapi/currency-vectors.json` checks
/// values up to 999 999 999 999 EUR-minor at 1 100 000 ppm. Outside that range
/// the result wraps silently, unlike Rust, which reports the overflow.
library;

const int _ppm = 1000000;

/// A display currency (the contract's `Currency` enum).
enum DisplayCurrency {
  eur('EUR'),
  usd('USD'),
  gbp('GBP');

  const DisplayCurrency(this.code);

  /// ISO 4217 code as used on the wire.
  final String code;

  /// The currency for a wire [code], or `null`.
  static DisplayCurrency? parse(String code) {
    for (final c in values) {
      if (c.code == code) return c;
    }
    return null;
  }
}

/// Exchange rate of one display currency.
class CurrencyRate {
  const CurrencyRate({
    required this.currency,
    required this.ratePpm,
    required this.minorDigits,
  });

  final DisplayCurrency currency;
  final int ratePpm;
  final int minorDigits;
}

/// Where rates come from. Phase 1 is [FixedRateSource]; a live source replaces
/// it without changing callers (FR-31.AC-3, NFR-M2).
abstract interface class RateSource {
  CurrencyRate rate(DisplayCurrency currency);
}

/// Phase-1 hardcoded rates; the only place the constants exist in the app.
class FixedRateSource implements RateSource {
  const FixedRateSource();

  @override
  CurrencyRate rate(DisplayCurrency currency) => CurrencyRate(
    currency: currency,
    ratePpm: switch (currency) {
      DisplayCurrency.eur => 1000000,
      DisplayCurrency.usd => 1100000,
      DisplayCurrency.gbp => 850000,
    },
    minorDigits: 2,
  );
}

/// One cart line: a unit price in EUR minor units and a quantity.
typedef EurLine = ({int eurMinor, int quantity});

/// Converts EUR minor amounts to a display currency with integer arithmetic only.
class CurrencyService {
  const CurrencyService(this.source);

  final RateSource source;

  /// Every display currency's rate, in [DisplayCurrency.values] order.
  List<CurrencyRate> rates() => [
    for (final c in DisplayCurrency.values) source.rate(c),
  ];

  /// `round_half_away_from_zero(eurMinor * ratePpm / 1e6)`; no charm ending is
  /// re-applied (FR-30.AC-5).
  int convertUnit(int eurMinor, DisplayCurrency to) =>
      convertUnitAt(eurMinor, source.rate(to).ratePpm);

  /// A line is the converted unit price times the quantity.
  int convertLine(int eurMinor, int quantity, DisplayCurrency to) =>
      convertLineAt(eurMinor, quantity, source.rate(to).ratePpm);

  /// A total is the sum of converted lines.
  int convertTotal(Iterable<EurLine> lines, DisplayCurrency to) =>
      convertTotalAt(lines, source.rate(to).ratePpm);

  /// Display-currency filter bounds back to EUR minor units, widened
  /// (floor of the minimum, ceiling of the maximum).
  ({int eurMin, int eurMax}) filterBoundsToEur(
    int minMinor,
    int maxMinor,
    DisplayCurrency from,
  ) => filterBoundsToEurAt(minMinor, maxMinor, source.rate(from).ratePpm);
}

/// [CurrencyService.convertUnit] for an explicit `ratePpm`; throws
/// [ArgumentError] when `ratePpm` is below the contract's minimum of 1 (C-7).
int convertUnitAt(int eurMinor, int ratePpm) {
  if (ratePpm < 1) throw ArgumentError.value(ratePpm, 'ratePpm');
  final n = eurMinor * ratePpm;
  final q = n ~/ _ppm;
  final r = n.remainder(_ppm);
  return r.abs() * 2 >= _ppm ? q + n.sign : q;
}

/// [CurrencyService.convertLine] for an explicit `ratePpm`.
int convertLineAt(int eurMinor, int quantity, int ratePpm) =>
    convertUnitAt(eurMinor, ratePpm) * quantity;

/// [CurrencyService.convertTotal] for an explicit `ratePpm`.
int convertTotalAt(Iterable<EurLine> lines, int ratePpm) => lines.fold(
  0,
  (sum, l) => sum + convertLineAt(l.eurMinor, l.quantity, ratePpm),
);

/// [CurrencyService.filterBoundsToEur] for an explicit `ratePpm`; throws
/// [ArgumentError] when `ratePpm` is not positive.
({int eurMin, int eurMax}) filterBoundsToEurAt(
  int minMinor,
  int maxMinor,
  int ratePpm,
) {
  if (ratePpm <= 0) throw ArgumentError.value(ratePpm, 'ratePpm');
  int floorDiv(int a) {
    final q = a ~/ ratePpm;
    return (a.remainder(ratePpm) != 0 && a < 0) ? q - 1 : q;
  }

  int ceilDiv(int a) {
    final q = a ~/ ratePpm;
    return (a.remainder(ratePpm) != 0 && a > 0) ? q + 1 : q;
  }

  return (eurMin: floorDiv(minMinor * _ppm), eurMax: ceilDiv(maxMinor * _ppm));
}

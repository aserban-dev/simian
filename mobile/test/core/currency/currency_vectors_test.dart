import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';

/// Story 3-3 AC-1 and AC-4: the shared AD-4 vectors, run against core/currency.
void main() {
  final vectors =
      jsonDecode(
            File('../backend/openapi/currency-vectors.json').readAsStringSync(),
          )
          as Map<String, dynamic>;
  List<Map<String, dynamic>> list(String key) =>
      (vectors[key] as List).cast<Map<String, dynamic>>();

  const service = CurrencyService(FixedRateSource());

  test('AC-1 phase-1 rates are EUR, USD and GBP constants', () {
    expect(
      [
        for (final r in service.rates())
          (r.currency.code, r.ratePpm, r.minorDigits),
      ],
      [('EUR', 1000000, 2), ('USD', 1100000, 2), ('GBP', 850000, 2)],
    );
    for (final c in DisplayCurrency.values) {
      expect(DisplayCurrency.parse(c.code), c);
    }
    expect(DisplayCurrency.parse('eur'), isNull);
  });

  test('AC-1 every unit vector matches', () {
    for (final v in list('unit')) {
      expect(
        convertUnitAt(v['eur_minor'] as int, v['rate_ppm'] as int),
        v['expected'],
        reason: v['name'] as String,
      );
    }
  });

  test('AC-1 every line vector matches', () {
    for (final v in list('line')) {
      expect(
        convertLineAt(
          v['eur_minor'] as int,
          v['quantity'] as int,
          v['rate_ppm'] as int,
        ),
        v['expected'],
        reason: v['name'] as String,
      );
    }
  });

  test('AC-1 every total vector matches', () {
    for (final v in list('total')) {
      final lines = [
        for (final l in (v['lines'] as List).cast<Map<String, dynamic>>())
          (eurMinor: l['eur_minor'] as int, quantity: l['quantity'] as int),
      ];
      expect(
        convertTotalAt(lines, v['rate_ppm'] as int),
        v['expected'],
        reason: v['name'] as String,
      );
    }
  });

  test('AC-1 every filter-bound vector matches', () {
    for (final v in list('filter_bounds')) {
      expect(
        filterBoundsToEurAt(
          v['min_minor'] as int,
          v['max_minor'] as int,
          v['rate_ppm'] as int,
        ),
        (eurMin: v['eur_min'] as int, eurMax: v['eur_max'] as int),
        reason: v['name'] as String,
      );
    }
  });

  test('AC-4 rounds half away from zero and never re-applies a charm', () {
    expect(service.convertUnit(199, DisplayCurrency.gbp), 169);
    expect(service.convertUnit(5, DisplayCurrency.usd), 6);
    expect(service.convertUnit(-5, DisplayCurrency.usd), -6);
    expect(service.convertUnit(4, DisplayCurrency.usd), 4);
    expect(service.convertLine(199, 3, DisplayCurrency.usd), 657);
    expect(
      service.convertTotal([
        (eurMinor: 199, quantity: 3),
        (eurMinor: 5, quantity: 2),
      ], DisplayCurrency.usd),
      669,
    );
    expect(service.filterBoundsToEur(1000, 5000, DisplayCurrency.usd), (
      eurMin: 909,
      eurMax: 4546,
    ));
  });

  test('AC-4 a rate below 1 ppm is rejected, not used', () {
    for (final rate in [0, -1, -1100000]) {
      expect(() => convertUnitAt(199, rate), throwsArgumentError);
      expect(() => convertLineAt(199, 2, rate), throwsArgumentError);
      expect(
        () => convertTotalAt([(eurMinor: 199, quantity: 1)], rate),
        throwsArgumentError,
      );
      expect(() => filterBoundsToEurAt(0, 100, rate), throwsArgumentError);
    }
    expect(convertUnitAt(1000000, 1), 1);
  });

  test('AC-3 the service takes any RateSource', () {
    const live = CurrencyService(_LiveRates());
    expect(live.convertUnit(100, DisplayCurrency.usd), 200);
    expect(live.rates().map((r) => r.ratePpm), everyElement(2000000));
  });
}

class _LiveRates implements RateSource {
  const _LiveRates();

  @override
  CurrencyRate rate(DisplayCurrency currency) =>
      CurrencyRate(currency: currency, ratePpm: 2000000, minorDigits: 2);
}

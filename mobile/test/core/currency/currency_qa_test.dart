import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';

/// Story 3-3 QA expansion (T-1): guards that the shared vectors cannot pass
/// vacuously, an independent reference check of the AD-4 per-unit rule, and
/// the no-charm rule over every `.99` price (FR-30.AC-5, FR-31.AC-2/AC-3).
void main() {
  final vectors =
      jsonDecode(
            File('../backend/openapi/currency-vectors.json').readAsStringSync(),
          )
          as Map<String, dynamic>;

  const service = CurrencyService(FixedRateSource());

  // Round half up of n / 1e6 for non-negative n is floor((2n + 1e6) / 2e6).
  int referenceUnit(int eurMinor, int ratePpm) =>
      (2 * eurMinor * ratePpm + 1000000) ~/ 2000000;

  test('AC-1 vectors file has every section and none is empty', () {
    expect(vectors['version'], 1);
    const sections = {
      'unit': ['name', 'eur_minor', 'rate_ppm', 'expected'],
      'line': ['name', 'eur_minor', 'quantity', 'rate_ppm', 'expected'],
      'total': ['name', 'lines', 'rate_ppm', 'expected'],
      'filter_bounds': [
        'name',
        'min_minor',
        'max_minor',
        'rate_ppm',
        'eur_min',
        'eur_max',
      ],
    };
    sections.forEach((section, keys) {
      final list = vectors[section] as List;
      expect(list, isNotEmpty, reason: section);
      for (final item in list.cast<Map<String, dynamic>>()) {
        for (final key in keys) {
          expect(item[key], isNotNull, reason: '$section lacks $key: $item');
        }
      }
    });
  });

  test('AC-1 vectors cover every phase-1 rate', () {
    final used = {
      for (final s in ['unit', 'line', 'total', 'filter_bounds'])
        for (final item in (vectors[s] as List).cast<Map<String, dynamic>>())
          item['rate_ppm'] as int,
    };
    for (final r in service.rates()) {
      expect(used, contains(r.ratePpm), reason: r.currency.code);
    }
  });

  test('AC-1 unit rule matches an independent reference', () {
    for (final c in DisplayCurrency.values) {
      final ppm = service.rates()[c.index].ratePpm;
      for (var eurMinor = 0; eurMinor <= 20000; eurMinor++) {
        expect(
          service.convertUnit(eurMinor, c),
          referenceUnit(eurMinor, ppm),
          reason: '${c.code} $eurMinor',
        );
      }
    }
  });

  test('AC-1 negative amounts mirror positive ones', () {
    for (final c in DisplayCurrency.values) {
      for (var eurMinor = 0; eurMinor <= 5000; eurMinor++) {
        expect(
          service.convertUnit(-eurMinor, c),
          -service.convertUnit(eurMinor, c),
          reason: '${c.code} $eurMinor',
        );
      }
    }
  });

  test('AC-1 EUR rate is the identity', () {
    for (final eurMinor in [0, 1, 99, 199, 1999, 999999999999]) {
      expect(service.convertUnit(eurMinor, DisplayCurrency.eur), eurMinor);
      expect(
        service.filterBoundsToEur(eurMinor, eurMinor, DisplayCurrency.eur),
        (eurMin: eurMinor, eurMax: eurMinor),
      );
    }
  });

  test('AC-1 filter bounds reject a non-positive rate', () {
    expect(() => filterBoundsToEurAt(0, 100, 0), throwsArgumentError);
    expect(() => filterBoundsToEurAt(0, 100, -1), throwsArgumentError);
  });

  test('AC-4 line rounds the unit before multiplying', () {
    // 5 EUR-minor -> 5.5 -> 6 USD-minor per unit; 10 units is 60, not 55.
    expect(service.convertLine(5, 10, DisplayCurrency.usd), 60);
    expect(
      service.convertTotal([
        (eurMinor: 5, quantity: 10),
        (eurMinor: 5, quantity: 10),
      ], DisplayCurrency.usd),
      120,
    );
    expect(service.convertTotal(const [], DisplayCurrency.usd), 0);
  });

  test('AC-4 no charm ending is re-applied to .99 prices', () {
    for (final c in [DisplayCurrency.usd, DisplayCurrency.gbp]) {
      final ppm = service.rates()[c.index].ratePpm;
      var nonCharm = 0;
      for (var euros = 0; euros < 100; euros++) {
        final eurMinor = euros * 100 + 99;
        final got = service.convertUnit(eurMinor, c);
        expect(
          got,
          referenceUnit(eurMinor, ppm),
          reason: '${c.code} $eurMinor',
        );
        if (got % 100 != 99) nonCharm++;
      }
      expect(nonCharm, greaterThan(0), reason: '${c.code} all end in .99');
    }
  });

  test(
    'AC-4 filter bounds widen so every displayed price in range matches',
    () {
      const min = 1000, max = 5000;
      for (final c in DisplayCurrency.values) {
        final b = service.filterBoundsToEur(min, max, c);
        for (var eurMinor = 0; eurMinor <= 10000; eurMinor++) {
          final shown = service.convertUnit(eurMinor, c);
          if (shown >= min && shown <= max) {
            expect(
              eurMinor >= b.eurMin && eurMinor <= b.eurMax,
              isTrue,
              reason: '${c.code} $eurMinor shows $shown outside $b',
            );
          }
        }
      }
    },
  );

  test(
    'AC-3 a live source replaces the constants without changing callers',
    () {
      int priceIn(CurrencyService s) => s.convertUnit(100, DisplayCurrency.usd);
      expect(priceIn(service), 110);
      expect(priceIn(const CurrencyService(_LiveRates())), 200);
      expect(
        const CurrencyService(_LiveRates()).rates().map((r) => r.currency.code),
        ['EUR', 'USD', 'GBP'],
      );
    },
  );
}

class _LiveRates implements RateSource {
  const _LiveRates();

  @override
  CurrencyRate rate(DisplayCurrency currency) =>
      CurrencyRate(currency: currency, ratePpm: 2000000, minorDigits: 2);
}

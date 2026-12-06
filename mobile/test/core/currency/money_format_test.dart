import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/currency/money_format.dart';

void main() {
  const service = CurrencyService(FixedRateSource());

  test('AC-2 region ES is EUR, US and others USD', () {
    expect(currencyForRegion('ES'), DisplayCurrency.eur);
    expect(currencyForRegion('US'), DisplayCurrency.usd);
    expect(currencyForRegion('FR'), DisplayCurrency.usd);
    expect(currencyForRegion(null), DisplayCurrency.usd);
  });

  test('AC-3 1999 EUR-minor formats per currency and locale', () {
    String f(DisplayCurrency c, String l) => formatPrice(1999, c, service, l);
    expect(f(DisplayCurrency.eur, 'en'), '€19.99');
    expect(f(DisplayCurrency.eur, 'es'), '19,99\u00A0€');
    expect(f(DisplayCurrency.usd, 'en'), '\$21.99');
    expect(f(DisplayCurrency.gbp, 'en'), '£16.99');
  });

  test('AC-3 small and whole amounts keep two decimals', () {
    expect(formatPrice(500, DisplayCurrency.eur, service, 'en'), '€5.00');
    expect(formatPrice(5, DisplayCurrency.eur, service, 'en'), '€0.05');
  });

  test(
    'story 3-4 AC-2 a filter bound in its own currency is not converted',
    () {
      expect(
        formatMinorIn(2000, DisplayCurrency.usd, service, 'en'),
        '\$20.00',
      );
      expect(formatMinorIn(2000, DisplayCurrency.gbp, service, 'en'), '£20.00');
      expect(formatMinorIn(2000, DisplayCurrency.eur, service, 'en'), '€20.00');
    },
  );
}

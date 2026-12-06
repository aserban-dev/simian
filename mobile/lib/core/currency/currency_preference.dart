import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../l10n/language_preference.dart';
import '../store/preferences_store.dart';
import 'currency.dart';
import 'money_format.dart';

/// Default display currency for a device [region] (FR-30): ES is EUR, US and
/// every other or missing region USD.
DisplayCurrency currencyForRegion(String? region) =>
    region?.toUpperCase() == 'ES' ? DisplayCurrency.eur : DisplayCurrency.usd;

/// The device's region (country code of its first locale); tests override it.
final deviceRegionProvider = Provider<String?>((ref) {
  final locales = ref.watch(deviceLocalesProvider);
  return locales.isEmpty ? null : locales.first.countryCode;
});

const currencyPreferenceKey = 'pref.currency';

/// The guest's chosen currency, or `null` to follow the device region.
class CurrencyOverrideNotifier extends AsyncNotifier<DisplayCurrency?> {
  @override
  Future<DisplayCurrency?> build() async {
    final code = await ref
        .read(preferencesStoreProvider)
        .read(currencyPreferenceKey);
    return code == null ? null : DisplayCurrency.parse(code);
  }

  /// Persists [currency] (`null` clears it); a failed write becomes the error
  /// state and the previous value stays in effect.
  /// Saves the choice; returns whether it was saved.
  Future<bool> set(DisplayCurrency? currency) async {
    final store = ref.read(preferencesStoreProvider);
    final previous = state;
    final next = await AsyncValue.guard(() async {
      if (currency == null) {
        await store.delete(currencyPreferenceKey);
      } else {
        await store.write(currencyPreferenceKey, currency.code);
      }
      return currency;
    });
    // On failure the previous choice stays in effect beside the error.
    state = next.hasError ? next.copyWithPrevious(previous) : next;
    return !next.hasError;
  }
}

final currencyOverrideProvider =
    AsyncNotifierProvider<CurrencyOverrideNotifier, DisplayCurrency?>(
      CurrencyOverrideNotifier.new,
    );

/// The currency prices are shown in: the override, else the device default.
final displayCurrencyProvider = Provider<DisplayCurrency>(
  (ref) =>
      ref.watch(currencyOverrideProvider).valueOrNull ??
      currencyForRegion(ref.watch(deviceRegionProvider)),
);

final currencyServiceProvider = Provider<CurrencyService>(
  (ref) => const CurrencyService(FixedRateSource()),
);

/// Formats EUR minor units in the display currency; widgets watch it so a
/// currency change reprices them at once.
final priceFormatterProvider = Provider<String Function(int, String)>((ref) {
  final currency = ref.watch(displayCurrencyProvider);
  final service = ref.watch(currencyServiceProvider);
  return (eurMinor, locale) => formatPrice(eurMinor, currency, service, locale);
});

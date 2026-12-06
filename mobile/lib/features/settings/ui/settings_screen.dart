import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/currency/currency.dart';
import '../../../core/currency/currency_preference.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/l10n/language_preference.dart';

/// The name of [language] in the picker and on the Profile row.
String languageName(AppLocalizations l10n, AppLanguage language) =>
    switch (language) {
      AppLanguage.en => l10n.languageNameEn,
      AppLanguage.es => l10n.languageNameEs,
    };

/// The name of [currency] in the picker and on the Profile row.
String currencyName(AppLocalizations l10n, DisplayCurrency currency) =>
    switch (currency) {
      DisplayCurrency.eur => l10n.currencyNameEur,
      DisplayCurrency.usd => l10n.currencyNameUsd,
      DisplayCurrency.gbp => l10n.currencyNameGbp,
    };

class _Option<T> {
  const _Option(this.value, this.label);

  final T? value;
  final String label;
}

class _PickerScreen<T> extends StatelessWidget {
  const _PickerScreen({
    required this.title,
    required this.options,
    required this.selected,
    required this.onPick,
  });

  final String title;
  final List<_Option<T>> options;
  final T? selected;

  /// Saves the choice; true when it was saved.
  final Future<bool> Function(T?) onPick;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(title)),
      body: SafeArea(
        top: false,
        child: ListView(
          children: [
            for (final o in options)
              ListTile(
                title: Text(o.label),
                trailing: o.value == selected ? const Icon(Icons.check) : null,
                selected: o.value == selected,
                onTap: () async {
                  final messenger = ScaffoldMessenger.of(context);
                  final saved = await onPick(o.value);
                  if (!saved && context.mounted) {
                    messenger.showSnackBar(
                      SnackBar(content: Text(l10n.settingsSaveFailed)),
                    );
                  }
                },
              ),
          ],
        ),
      ),
    );
  }
}

/// Language picker: English, Español, or the device's.
class LanguagePickerScreen extends ConsumerWidget {
  const LanguagePickerScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final override = ref.watch(languageOverrideProvider);
    return _PickerScreen<AppLanguage>(
      title: l10n.settingsLanguage,
      options: [
        _Option(null, l10n.useDeviceSetting),
        for (final l in AppLanguage.values) _Option(l, languageName(l10n, l)),
      ],
      selected: override.valueOrNull,
      // The notifier is read before the await: the picker may be popped
      // while the write runs, and ref is unusable after that.
      onPick: ref.read(languageOverrideProvider.notifier).set,
    );
  }
}

/// Currency picker: EUR, USD, GBP, or the device region's.
class CurrencyPickerScreen extends ConsumerWidget {
  const CurrencyPickerScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final override = ref.watch(currencyOverrideProvider);
    return _PickerScreen<DisplayCurrency>(
      title: l10n.settingsCurrency,
      options: [
        _Option(null, l10n.useDeviceSetting),
        for (final c in DisplayCurrency.values)
          _Option(c, currencyName(l10n, c)),
      ],
      selected: override.valueOrNull,
      // The notifier is read before the await: the picker may be popped
      // while the write runs, and ref is unusable after that.
      onPick: ref.read(currencyOverrideProvider.notifier).set,
    );
  }
}

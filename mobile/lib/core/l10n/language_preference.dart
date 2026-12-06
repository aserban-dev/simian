import 'dart:ui';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../store/preferences_store.dart';

/// The languages the app ships (FR-29).
enum AppLanguage {
  en('en'),
  es('es');

  const AppLanguage(this.code);

  final String code;

  Locale get locale => Locale(code);

  /// The language for a stored [code], or `null` (C-7: never coerced).
  static AppLanguage? parse(String? code) {
    for (final l in values) {
      if (l.code == code) return l;
    }
    return null;
  }
}

/// The first supported language among the device's [locales], else English.
AppLanguage resolveLanguage(List<Locale> locales) {
  for (final locale in locales) {
    final language = AppLanguage.parse(locale.languageCode);
    if (language != null) return language;
  }
  return AppLanguage.en;
}

/// The device's preferred locales; tests override it.
final deviceLocalesProvider = Provider<List<Locale>>(
  (ref) => PlatformDispatcher.instance.locales,
);

const languagePreferenceKey = 'pref.language';

/// The guest's chosen language, or `null` to follow the device.
class LanguageOverrideNotifier extends AsyncNotifier<AppLanguage?> {
  @override
  Future<AppLanguage?> build() async => AppLanguage.parse(
    await ref.read(preferencesStoreProvider).read(languagePreferenceKey),
  );

  /// Persists [language] (`null` clears it); a failed write becomes the error
  /// state and the previous value stays in effect.
  /// Saves the choice; returns whether it was saved.
  Future<bool> set(AppLanguage? language) async {
    final store = ref.read(preferencesStoreProvider);
    final previous = state;
    final next = await AsyncValue.guard(() async {
      if (language == null) {
        await store.delete(languagePreferenceKey);
      } else {
        await store.write(languagePreferenceKey, language.code);
      }
      return language;
    });
    // On failure the previous choice stays in effect beside the error.
    state = next.hasError ? next.copyWithPrevious(previous) : next;
    return !next.hasError;
  }
}

final languageOverrideProvider =
    AsyncNotifierProvider<LanguageOverrideNotifier, AppLanguage?>(
      LanguageOverrideNotifier.new,
    );

/// The language in effect: the override, else the device's.
final appLanguageProvider = Provider<AppLanguage>(
  (ref) =>
      ref.watch(languageOverrideProvider).valueOrNull ??
      resolveLanguage(ref.watch(deviceLocalesProvider)),
);

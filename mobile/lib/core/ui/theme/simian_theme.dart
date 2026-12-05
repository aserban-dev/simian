import 'package:flutter/material.dart';

import 'simian_palette.dart';
import 'simian_tokens.dart';

/// Bundled font families (`pubspec.yaml`, `assets/fonts/`).
const fredoka = 'Fredoka';
const nunito = 'Nunito';

/// The one app theme, built from the DESIGN.md tokens.
///
/// Text roles set only family and weight: sizes stay Material's defaults so
/// they scale with the OS text size (NFR-A2).
abstract final class SimianTheme {
  static ThemeData light() => _build(SimianPalette.light);

  static ThemeData dark() => _build(SimianPalette.dark);

  static const _display = TextStyle(
    fontFamily: fredoka,
    fontWeight: FontWeight.w600,
  );
  static const _title = TextStyle(
    fontFamily: fredoka,
    fontWeight: FontWeight.w500,
  );
  static const _body = TextStyle(
    fontFamily: nunito,
    fontWeight: FontWeight.w400,
  );
  static const _label = TextStyle(
    fontFamily: nunito,
    fontWeight: FontWeight.w700,
  );

  /// DESIGN.md roles: display (display*, headline*), title (title*), body and
  /// meta (body*), label (label*).
  static const textTheme = TextTheme(
    displayLarge: _display,
    displayMedium: _display,
    displaySmall: _display,
    headlineLarge: _display,
    headlineMedium: _display,
    headlineSmall: _display,
    titleLarge: _title,
    titleMedium: _title,
    titleSmall: _title,
    bodyLarge: _body,
    bodyMedium: _body,
    bodySmall: _body,
    labelLarge: _label,
    labelMedium: _label,
    labelSmall: _label,
  );

  /// Light `ink-primary`, used for shadows and scrims in both themes.
  static final _shade = SimianPalette.light.inkPrimary;

  static ThemeData _build(SimianPalette p) {
    final scheme = ColorScheme(
      brightness: p.brightness,
      primary: p.primary,
      onPrimary: p.onPrimary,
      secondary: p.banana,
      onSecondary: p.onBanana,
      secondaryContainer: p.surfaceSunken,
      onSecondaryContainer: p.primary,
      error: p.danger,
      onError: p.onDanger,
      surface: p.surfaceBase,
      onSurface: p.inkPrimary,
      onSurfaceVariant: p.inkSecondary,
      surfaceContainerLowest: p.surfaceRaised,
      surfaceContainerLow: p.surfaceRaised,
      surfaceContainer: p.surfaceRaised,
      surfaceContainerHigh: p.surfaceSunken,
      surfaceContainerHighest: p.surfaceSunken,
      outline: p.borderHairline,
      outlineVariant: p.borderHairline,
      // Shadows and scrims darken in both themes (dark ink-primary is cream).
      shadow: _shade,
      scrim: _shade,
    );
    const mdShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.all(Radius.circular(SimianRadii.md)),
    );
    const pill = StadiumBorder();
    const minButton = Size(48, 48);
    return ThemeData(
      useMaterial3: true,
      brightness: p.brightness,
      colorScheme: scheme,
      scaffoldBackgroundColor: p.surfaceBase,
      fontFamily: nunito,
      textTheme: textTheme,
      extensions: [p],
      cardTheme: CardThemeData(
        color: p.surfaceRaised,
        shape: mdShape,
        elevation: p.brightness == Brightness.dark ? 0 : 1,
        shadowColor: p.inkPrimary.withValues(alpha: 0.08),
        surfaceTintColor: Colors.transparent,
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: p.primary,
          foregroundColor: p.onPrimary,
          shape: pill,
          minimumSize: minButton,
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: p.primary,
          side: BorderSide(color: p.primary, width: 1.5),
          shape: pill,
          minimumSize: minButton,
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          foregroundColor: p.primary,
          minimumSize: minButton,
        ),
      ),
      chipTheme: const ChipThemeData(shape: pill),
      inputDecorationTheme: const InputDecorationTheme(
        border: OutlineInputBorder(
          borderRadius: BorderRadius.all(Radius.circular(SimianRadii.md)),
        ),
      ),
      bottomSheetTheme: BottomSheetThemeData(
        backgroundColor: p.surfaceRaised,
        modalBarrierColor: SimianElevation.scrim(_shade),
        shape: const RoundedRectangleBorder(
          borderRadius: BorderRadius.vertical(
            top: Radius.circular(SimianRadii.md),
          ),
        ),
      ),
      dividerTheme: DividerThemeData(color: p.borderHairline),
    );
  }
}

/// DESIGN.md roles that are not a Material text-theme slot.
extension SimianTextRoles on TextTheme {
  /// Prices and totals: Nunito 800 with tabular figures, body size.
  TextStyle get price => (bodyLarge ?? const TextStyle()).copyWith(
    fontFamily: nunito,
    fontWeight: FontWeight.w800,
    fontFeatures: const [FontFeature.tabularFigures()],
  );

  /// Ratings count, dates, captions.
  TextStyle get meta => bodySmall ?? const TextStyle();
}

/// The palette of the current theme.
extension SimianPaletteOf on BuildContext {
  SimianPalette get palette =>
      Theme.of(this).extension<SimianPalette>() ?? SimianPalette.light;
}

import 'package:flutter/widgets.dart';

/// DESIGN.md `spacing` scale in logical pixels (dp / pt).
abstract final class SimianSpacing {
  static const s1 = 4.0;
  static const s2 = 8.0;
  static const s3 = 12.0;
  static const s4 = 16.0;
  static const s5 = 24.0;
  static const s6 = 32.0;
  static const s7 = 48.0;

  /// Keyed as in DESIGN.md (`'1'` .. `'7'`).
  static const scale = {
    '1': s1,
    '2': s2,
    '3': s3,
    '4': s4,
    '5': s5,
    '6': s6,
    '7': s7,
  };
}

/// DESIGN.md `rounded` corner radii.
abstract final class SimianRadii {
  static const sm = 8.0;
  static const md = 14.0;
  static const lg = 22.0;
  static const full = 9999.0;

  static const scale = {'sm': sm, 'md': md, 'lg': lg, 'full': full};
}

/// DESIGN.md "Elevation & Depth".
abstract final class SimianElevation {
  /// Card shadow: y 1, blur 3, 8% ink in light mode; tone only in dark mode.
  static List<BoxShadow> card(Brightness brightness, Color ink) =>
      brightness == Brightness.dark
      ? const []
      : [
          BoxShadow(
            offset: const Offset(0, 1),
            blurRadius: 3,
            color: ink.withValues(alpha: 0.08),
          ),
        ];

  /// Play card shadow: y 6, blur 16, 18% ink.
  static List<BoxShadow> playCard(Color ink) => [
    BoxShadow(
      offset: const Offset(0, 6),
      blurRadius: 16,
      color: ink.withValues(alpha: 0.18),
    ),
  ];

  /// Scrim behind bottom sheets: 40% ink.
  static Color scrim(Color ink) => ink.withValues(alpha: 0.4);
}

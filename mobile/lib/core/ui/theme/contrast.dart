import 'dart:math' as math;
import 'dart:ui' show Color;

import 'simian_palette.dart';

/// WCAG AA minimum for normal text.
const wcagAaRatio = 4.5;

double _channel(double c) =>
    c <= 0.03928 ? c / 12.92 : math.pow((c + 0.055) / 1.055, 2.4).toDouble();

/// WCAG 2.x relative luminance of an opaque [color].
double relativeLuminance(Color color) =>
    0.2126 * _channel(color.r) +
    0.7152 * _channel(color.g) +
    0.0722 * _channel(color.b);

/// WCAG 2.x contrast ratio between two opaque colours (1..21).
double contrastRatio(Color a, Color b) {
  final la = relativeLuminance(a);
  final lb = relativeLuminance(b);
  return (math.max(la, lb) + 0.05) / (math.min(la, lb) + 0.05);
}

/// Describes every pair in [pairs] whose ratio in [palette] is below
/// [minimum], naming the theme, the pair and the ratio.
List<String> contrastFailures(
  String theme,
  SimianPalette palette,
  Iterable<TextPair> pairs, {
  double minimum = wcagAaRatio,
}) => [
  for (final p in pairs)
    if (contrastRatio(
          palette.tokens[p.foreground]!,
          palette.tokens[p.background]!,
        )
        case final r when r < minimum)
      '$theme ${p.foreground} on ${p.background}: '
          '${r.toStringAsFixed(2)} < $minimum',
];

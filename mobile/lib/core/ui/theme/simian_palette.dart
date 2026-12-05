import 'package:flutter/material.dart';

/// A foreground token drawn on a background token; both are DESIGN.md token
/// names (without the `-dark` suffix).
typedef TextPair = ({String foreground, String background});

/// The DESIGN.md colour tokens for one theme (light or dark).
///
/// [tokens] is keyed by the DESIGN.md token name; dark values are stored under
/// the same name without the `-dark` suffix. A test compares every value with
/// DESIGN.md's `colors:` frontmatter.
@immutable
class SimianPalette extends ThemeExtension<SimianPalette> {
  const SimianPalette._(this.brightness, this.tokens);

  final Brightness brightness;
  final Map<String, Color> tokens;

  static const light = SimianPalette._(Brightness.light, {
    'surface-base': Color(0xFFFFF8EE),
    'surface-raised': Color(0xFFFFFFFF),
    'surface-sunken': Color(0xFFF4ECDF),
    'ink-primary': Color(0xFF231C16),
    'ink-secondary': Color(0xFF5C5047),
    'border-hairline': Color(0xFFE6DCCB),
    'primary': Color(0xFF1D6B50),
    'on-primary': Color(0xFFFFFFFF),
    'banana': Color(0xFFF5C43A),
    'on-banana': Color(0xFF231C16),
    'danger': Color(0xFFB3261E),
    'on-danger': Color(0xFFFFFFFF),
    'price-sale': Color(0xFFB3261E),
    'rating-star': Color(0xFFF5C43A),
    'offline-banner': Color(0xFFFFE9B8),
    'on-offline-banner': Color(0xFF231C16),
    'play-violet': Color(0xFF6A3FD0),
    'play-tangerine': Color(0xFFFFB547),
    'on-play-violet': Color(0xFFFFFFFF),
    'on-play-tangerine': Color(0xFF231C16),
    'tip-surface': Color(0xFFFFFFFF),
    'tip-action': Color(0xFF231C16),
    'on-tip-action': Color(0xFFFFFFFF),
  });

  static const dark = SimianPalette._(Brightness.dark, {
    'surface-base': Color(0xFF17130F),
    'surface-raised': Color(0xFF221D18),
    'surface-sunken': Color(0xFF2C2620),
    'ink-primary': Color(0xFFF6EFE5),
    'ink-secondary': Color(0xFFBFB2A4),
    'border-hairline': Color(0xFF3A332B),
    'primary': Color(0xFF74D3AF),
    'on-primary': Color(0xFF0B2A1E),
    'banana': Color(0xFFF5C43A),
    'on-banana': Color(0xFF231C16),
    'danger': Color(0xFFFFB4AB),
    'on-danger': Color(0xFF410E0B),
    'price-sale': Color(0xFFFFB4AB),
    'rating-star': Color(0xFFF5C43A),
    'offline-banner': Color(0xFF4A3A14),
    'on-offline-banner': Color(0xFFF6EFE5),
    'play-violet': Color(0xFFB9A3FF),
    'play-tangerine': Color(0xFFFFB547),
    'on-play-violet': Color(0xFF1B0F3A),
    'on-play-tangerine': Color(0xFF231C16),
    'tip-surface': Color(0xFF221D18),
    'tip-action': Color(0xFFF6EFE5),
    'on-tip-action': Color(0xFF17130F),
  });

  Color _t(String name) => tokens[name]!;

  Color get surfaceBase => _t('surface-base');
  Color get surfaceRaised => _t('surface-raised');
  Color get surfaceSunken => _t('surface-sunken');
  Color get inkPrimary => _t('ink-primary');
  Color get inkSecondary => _t('ink-secondary');
  Color get borderHairline => _t('border-hairline');
  Color get primary => _t('primary');
  Color get onPrimary => _t('on-primary');
  Color get banana => _t('banana');
  Color get onBanana => _t('on-banana');
  Color get danger => _t('danger');
  Color get onDanger => _t('on-danger');
  Color get priceSale => _t('price-sale');
  Color get ratingStar => _t('rating-star');
  Color get offlineBanner => _t('offline-banner');
  Color get onOfflineBanner => _t('on-offline-banner');
  Color get playViolet => _t('play-violet');
  Color get playTangerine => _t('play-tangerine');
  Color get onPlayViolet => _t('on-play-violet');
  Color get onPlayTangerine => _t('on-play-tangerine');
  Color get tipSurface => _t('tip-surface');
  Color get tipAction => _t('tip-action');
  Color get onTipAction => _t('on-tip-action');

  /// Tokens used as text on the surface backgrounds.
  static const textTokens = [
    'ink-primary',
    'ink-secondary',
    'primary',
    'danger',
    'price-sale',
  ];

  /// Backgrounds that running text sits on.
  static const textBackgrounds = [
    'surface-base',
    'surface-raised',
    'surface-sunken',
    'tip-surface',
  ];

  /// Every text/background pair the UI may draw (NFR-A1): each text token on
  /// each surface, ink on the tip action, and each `on-X` token on `X`.
  static final List<TextPair> textPairs = [
    for (final fg in textTokens)
      for (final bg in textBackgrounds) (foreground: fg, background: bg),
    (foreground: 'on-tip-action', background: 'tip-action'),
    for (final name in light.tokens.keys)
      if (name.startsWith('on-'))
        (foreground: name, background: name.substring(3)),
  ];

  @override
  SimianPalette copyWith({Map<String, Color>? tokens}) =>
      SimianPalette._(brightness, {...this.tokens, ...?tokens});

  @override
  SimianPalette lerp(SimianPalette? other, double t) {
    if (other == null) return this;
    return SimianPalette._(t < 0.5 ? brightness : other.brightness, {
      for (final e in tokens.entries)
        e.key: Color.lerp(e.value, other.tokens[e.key] ?? e.value, t)!,
    });
  }
}

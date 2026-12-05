import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/ui/theme/contrast.dart';
import 'package:simian/core/ui/theme/simian_palette.dart';

void main() {
  group('AC-2 WCAG contrast', () {
    test('the formula gives the WCAG reference values', () {
      expect(
        contrastRatio(const Color(0xFF000000), const Color(0xFFFFFFFF)),
        closeTo(21, 0.001),
      );
      expect(
        contrastRatio(const Color(0xFFFFFFFF), const Color(0xFFFFFFFF)),
        1,
      );
      // DESIGN.md: primary on surface-sunken is about 5.5:1.
      expect(
        contrastRatio(
          SimianPalette.light.primary,
          SimianPalette.light.surfaceSunken,
        ),
        closeTo(5.5, 0.1),
      );
    });

    for (final (name, palette) in [
      ('light', SimianPalette.light),
      ('dark', SimianPalette.dark),
    ]) {
      test('every $name text/background pair is at least 4.5:1', () {
        expect(contrastFailures(name, palette, SimianPalette.textPairs), []);
      });
    }

    test('the pair list covers every on-* and text token', () {
      final foregrounds = {
        for (final p in SimianPalette.textPairs) p.foreground,
      };
      final required = {
        ...SimianPalette.light.tokens.keys.where(
          (k) => k.startsWith('on-') || k.startsWith('ink-'),
        ),
        ...SimianPalette.textTokens,
      };
      expect(foregrounds.containsAll(required), isTrue, reason: '$required');
      for (final p in SimianPalette.textPairs) {
        expect(SimianPalette.light.tokens, contains(p.foreground));
        expect(SimianPalette.light.tokens, contains(p.background));
      }
    });

    test('a pair below AA fails naming theme, pair and ratio', () {
      final low = SimianPalette.light.copyWith(
        tokens: {'ink-secondary': const Color(0xFFBBBBBB)},
      );
      final failures = contrastFailures('light', low, SimianPalette.textPairs);
      expect(failures, isNotEmpty);
      expect(
        failures.first,
        matches(r'^light ink-secondary on surface-base: \d+\.\d\d < 4\.5$'),
      );
    });
  });
}

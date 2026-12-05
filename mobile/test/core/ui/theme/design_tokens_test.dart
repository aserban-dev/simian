// AC-1: the theme tokens equal DESIGN.md and the app uses them. DESIGN.md is
// read from the repository (the working directory of `flutter test` is
// `mobile/`), so a token changed on one side only fails here.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/app.dart';
import 'package:simian/core/ui/adaptive/adaptive_shell.dart';
import 'package:simian/core/ui/theme/simian_palette.dart';
import 'package:simian/core/ui/theme/simian_theme.dart';
import 'package:simian/core/ui/theme/simian_tokens.dart';

const designPath =
    '../_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md';

/// The lines of the top-level frontmatter [section] of DESIGN.md.
List<String> _section(String section) {
  final lines = File(designPath).readAsLinesSync();
  final start = lines.indexOf('$section:');
  if (start == -1) throw StateError('DESIGN.md has no $section:');
  return [
    for (final l in lines.skip(start + 1).takeWhile((l) => l.startsWith(' ')))
      l,
  ];
}

Map<String, String> _pairs(String section, RegExp entry) => {
  for (final l in _section(section))
    if (entry.firstMatch(l) case final m?) m[1]!: m[2]!,
};

Color _hex(String hex) => Color(int.parse('FF$hex', radix: 16));

void main() {
  group('AC-1 DESIGN.md tokens', () {
    final colors = _pairs(
      'colors',
      RegExp(r"^\s+([a-z-]+):\s*'#([0-9A-Fa-f]{6})'"),
    );

    test('DESIGN.md declares light and dark colours', () {
      expect(colors.length, greaterThan(40));
    });

    test('every colour token equals the palette value', () {
      final light = <String, Color>{};
      final dark = <String, Color>{};
      for (final MapEntry(:key, :value) in colors.entries) {
        if (key.endsWith('-dark')) {
          dark[key.substring(0, key.length - 5)] = _hex(value);
        } else {
          light[key] = _hex(value);
        }
      }
      expect(SimianPalette.light.tokens, light);
      expect(SimianPalette.dark.tokens, dark);
    });

    test('spacing matches', () {
      final spacing = _pairs('spacing', RegExp(r"^\s+'(\d+)':\s*(\d+)px"));
      expect(spacing, isNotEmpty);
      expect(SimianSpacing.scale, {
        for (final e in spacing.entries) e.key: double.parse(e.value),
      });
    });

    test('radii match', () {
      final rounded = _pairs('rounded', RegExp(r'^\s+(\w+):\s*(\d+)px'));
      expect(rounded, isNotEmpty);
      expect(SimianRadii.scale, {
        for (final e in rounded.entries) e.key: double.parse(e.value),
      });
    });

    test('card shadow in light only; play card shadow is deeper', () {
      final ink = SimianPalette.light.inkPrimary;
      final card = SimianElevation.card(Brightness.light, ink).single;
      expect(card.offset, const Offset(0, 1));
      expect(card.blurRadius, 3);
      expect(card.color.a, closeTo(0.08, 0.005));
      expect(SimianElevation.card(Brightness.dark, ink), isEmpty);
      final play = SimianElevation.playCard(ink).single;
      expect(play.offset, const Offset(0, 6));
      expect(play.blurRadius, 16);
      expect(play.color.a, closeTo(0.18, 0.005));
    });
  });

  group('AC-1 ThemeData', () {
    for (final (name, theme, palette) in [
      ('light', SimianTheme.light(), SimianPalette.light),
      ('dark', SimianTheme.dark(), SimianPalette.dark),
    ]) {
      test('$name theme uses the palette', () {
        expect(theme.brightness, palette.brightness);
        expect(theme.extension<SimianPalette>(), palette);
        expect(theme.scaffoldBackgroundColor, palette.surfaceBase);
        expect(theme.colorScheme.primary, palette.primary);
        expect(theme.colorScheme.onPrimary, palette.onPrimary);
        expect(theme.colorScheme.error, palette.danger);
        expect(theme.colorScheme.onSurface, palette.inkPrimary);
      });

      test('$name theme uses Fredoka and Nunito without fixed sizes', () {
        final t = theme.textTheme;
        for (final s in [t.displayLarge, t.headlineSmall]) {
          expect(s!.fontFamily, fredoka);
          expect(s.fontWeight, FontWeight.w600);
        }
        expect(t.titleLarge!.fontFamily, fredoka);
        expect(t.titleLarge!.fontWeight, FontWeight.w500);
        for (final s in [t.bodyLarge, t.bodySmall]) {
          expect(s!.fontFamily, nunito);
          expect(s.fontWeight, FontWeight.w400);
        }
        expect(t.labelLarge!.fontFamily, nunito);
        expect(t.labelLarge!.fontWeight, FontWeight.w700);
        expect(t.price.fontWeight, FontWeight.w800);
        expect(t.price.fontFeatures, [const FontFeature.tabularFigures()]);
        // Sizes come from Material's text geometry, not from the theme.
        for (final s in [...t.toStyles(), t.price]) {
          expect(s.fontSize, isNull);
        }
      });
    }
  });

  group('AC-1 SimianApp follows the OS brightness', () {
    Future<ThemeData> pump(WidgetTester tester, Brightness b) async {
      tester.platformDispatcher.platformBrightnessTestValue = b;
      addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
      await tester.pumpWidget(const ProviderScope(child: SimianApp()));
      await tester.pumpAndSettle();
      return Theme.of(tester.element(find.byType(AdaptiveShell)));
    }

    testWidgets('light: cream scaffold and jungle primary', (tester) async {
      final theme = await pump(tester, Brightness.light);
      expect(theme.scaffoldBackgroundColor, const Color(0xFFFFF8EE));
      expect(theme.colorScheme.primary, const Color(0xFF1D6B50));
      final scaffold = tester.widget<Scaffold>(find.byType(Scaffold).first);
      expect(
        scaffold.backgroundColor ?? theme.scaffoldBackgroundColor,
        const Color(0xFFFFF8EE),
      );
    });

    testWidgets('dark: dark scaffold and light jungle primary', (tester) async {
      final theme = await pump(tester, Brightness.dark);
      expect(theme.scaffoldBackgroundColor, const Color(0xFF17130F));
      expect(theme.colorScheme.primary, const Color(0xFF74D3AF));
    });
  });

  group('AC-1 text scales with the OS setting', () {
    Future<double> height(WidgetTester tester, double scale) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: SimianTheme.light(),
          home: MediaQuery(
            data: MediaQueryData(textScaler: TextScaler.linear(scale)),
            child: Center(
              child: Builder(
                builder: (context) {
                  final body = Theme.of(context).textTheme.bodyLarge!;
                  // Material's default body size, not a theme override.
                  expect(
                    body.fontSize,
                    Typography.englishLike2021.bodyLarge!.fontSize,
                  );
                  return Text('Aa', style: body);
                },
              ),
            ),
          ),
        ),
      );
      return tester.getSize(find.byType(Text)).height;
    }

    testWidgets('200% text doubles the rendered body size', (tester) async {
      final normal = await height(tester, 1);
      final doubled = await height(tester, 2);
      expect(doubled, closeTo(normal * 2, 1));
    });
  });
}

extension on TextTheme {
  List<TextStyle> toStyles() => [
    displayLarge!,
    displayMedium!,
    displaySmall!,
    headlineLarge!,
    headlineMedium!,
    headlineSmall!,
    titleLarge!,
    titleMedium!,
    titleSmall!,
    bodyLarge!,
    bodyMedium!,
    bodySmall!,
    labelLarge!,
    labelMedium!,
    labelSmall!,
  ];
}

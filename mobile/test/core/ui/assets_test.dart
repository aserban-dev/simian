// AC-3 and AC-4: bundled fonts carry their licence, brand artwork exists.
// Reads files from `mobile/` (the working directory of `flutter test`).
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

void main() {
  final pubspec = File('pubspec.yaml').readAsStringSync();
  final declaredFonts = {
    for (final m in RegExp(
      r'asset:\s*(assets/fonts/\S+\.ttf)',
    ).allMatches(pubspec))
      m[1]!,
  };

  group('AC-3 bundled fonts', () {
    test('pubspec declares Fredoka and Nunito from assets/fonts', () {
      expect(pubspec, contains('family: Fredoka'));
      expect(pubspec, contains('family: Nunito'));
      expect(declaredFonts, hasLength(5));
    });

    test('every TTF in pubspec.yaml exists', () {
      for (final path in declaredFonts) {
        expect(File(path).existsSync(), isTrue, reason: path);
      }
    });

    test('every bundled TTF is declared and has OFL.txt and SOURCE.md', () {
      final ttfs = Directory('assets/fonts')
          .listSync(recursive: true)
          .whereType<File>()
          .where((f) => f.path.endsWith('.ttf'));
      expect(ttfs, isNotEmpty);
      for (final f in ttfs) {
        final dir = f.parent.path;
        final name = f.uri.pathSegments.last;
        expect(declaredFonts, contains(f.path), reason: f.path);
        expect(File('$dir/OFL.txt').existsSync(), isTrue, reason: dir);
        final source = File('$dir/SOURCE.md');
        expect(source.existsSync(), isTrue, reason: dir);
        final text = source.readAsStringSync();
        expect(text, contains(name), reason: '${source.path} names $name');
        expect(text, contains('github.com/google/fonts'));
        expect(text, contains('sha256'));
      }
    });

    test('each family folder has OFL.txt and SOURCE.md', () {
      for (final family in ['fredoka', 'nunito']) {
        final ofl = File('assets/fonts/$family/OFL.txt');
        expect(ofl.readAsStringSync(), contains('SIL OPEN FONT LICENSE'));
        expect(File('assets/fonts/$family/SOURCE.md').existsSync(), isTrue);
      }
    });

    test('no runtime font fetching package', () {
      expect(pubspec, isNot(contains('google_fonts')));
    });
  });

  group('AC-4 brand assets', () {
    test('peek.svg and the OD-1 README exist', () {
      final svg = File('assets/brand/peek.svg');
      expect(svg.readAsStringSync(), startsWith('<svg'));
      final readme = File('assets/brand/README.md').readAsStringSync();
      expect(readme, contains('OD-1'));
      expect(readme, contains('Peek'));
    });
  });

  group('FR-43.AC-1 mascot artwork', () {
    test('each pose has an SVG source and the README exists', () {
      for (final pose in ['basket', 'parcel', 'binoculars', 'map-pin']) {
        final svg = File('assets/mascot/$pose.svg').readAsStringSync();
        expect(svg, startsWith('<svg'), reason: pose);
        expect(svg, contains('viewBox="0 0 100 100"'), reason: pose);
      }
      final readme = File('assets/mascot/README.md').readAsStringSync();
      expect(readme, contains('MascotPainter'));
      expect(readme, contains('original artwork'));
    });

    test('no SVG package is used', () {
      expect(pubspec, isNot(contains('flutter_svg')));
    });
  });
}

import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

void main() {
  test('AC-5 Flutter and packages are pinned', () {
    expect(File('.fvmrc').readAsStringSync(), contains('"flutter": "3.35.7"'));
    expect(File('pubspec.lock').existsSync(), isTrue);
  });

  test('AC-5 CLAUDE.md lists build, analyze and test commands', () {
    final doc = File('CLAUDE.md').readAsStringSync();
    expect(doc, contains('flutter analyze'));
    expect(doc, contains('flutter test'));
    expect(doc, contains('flutter build apk'));
    expect(doc, contains('flutter build ios'));
  });
}

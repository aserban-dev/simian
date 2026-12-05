import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// A string literal passed to `Text` or to a user-facing named parameter.
final _hardCoded = RegExp(
  r'''\b(?:Text(?:\.rich)?\(\s*|(?:label|tooltip|title|semanticLabel|semanticsLabel|hintText|labelText|helperText|errorText|message|content)\s*:\s*(?:const\s+)?)r?['"]''',
);

/// Returns the matches in [source] that pass a hard-coded string to the UI.
/// Matches across line breaks, so formatted multi-line calls are caught.
List<String> findHardCodedStrings(String source) => [
  for (final m in _hardCoded.allMatches(source))
    'line ${'\n'.allMatches(source.substring(0, m.start)).length + 1}: '
        '${m[0]!.replaceAll(RegExp(r'\s+'), ' ').trim()}',
];

bool _isGenerated(String path) =>
    path.endsWith('.g.dart') || path.contains('/l10n/app_localizations');

void main() {
  test('AC-3 lib/ passes no hard-coded string to the UI', () {
    final violations = <String>[];
    for (final file in Directory('lib').listSync(recursive: true)) {
      if (file is! File || !file.path.endsWith('.dart')) continue;
      if (_isGenerated(file.path)) continue;
      for (final line in findHardCodedStrings(file.readAsStringSync())) {
        violations.add('${file.path}: $line');
      }
    }
    expect(violations, isEmpty);
  });

  test('AC-3 a planted violation is detected', () {
    expect(findHardCodedStrings("child: Text('Hello'),"), hasLength(1));
    expect(findHardCodedStrings('const Text("Hello")'), hasLength(1));
    expect(findHardCodedStrings("tooltip: 'Back',"), hasLength(1));
    expect(findHardCodedStrings("label: const Text('x'),"), hasLength(1));
    expect(findHardCodedStrings("Text(\n  'Hello',\n)"), hasLength(1));
    expect(findHardCodedStrings("label:\n    'Shop',"), hasLength(1));
    expect(findHardCodedStrings('child: Text(l10n.tabShop),'), isEmpty);
  });
}

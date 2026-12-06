import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Story 3-3 AC-2 (FR-31.AC-1, ADR 0030): only `lib/core/currency/` may multiply
/// by a rate. Scans every `lib/**.dart` outside it and fails on a multiplication
/// (`*`, `*=`, `mul`, `checkedMul`, `saturatingMul`, `wrappingMul`) whose operand
/// names a `rate`/`rates` word segment. Mirrors the backend's `rate_use_lint.rs`.
const _mulMethods = ['mul', 'checkedMul', 'saturatingMul', 'wrappingMul'];

/// The line with string literal contents blanked and any `//` comment removed.
String _codeOnly(String line) {
  final out = StringBuffer();
  String? quote;
  for (var i = 0; i < line.length; i++) {
    final c = line[i];
    if (quote != null) {
      if (c == r'\') {
        out.write('  ');
        i++;
      } else if (c == quote) {
        quote = null;
        out.write(c);
      } else {
        out.write(' ');
      }
    } else if (c == '"' || c == "'") {
      quote = c;
      out.write(c);
    } else if (c == '/' && i + 1 < line.length && line[i + 1] == '/') {
      break;
    } else {
      out.write(c);
    }
  }
  return out.toString();
}

/// True when [text] has a `rate` or `rates` word segment (snake or camel case).
bool _namesRate(String text) {
  final spaced = text
      .replaceAllMapped(RegExp('([a-z0-9])([A-Z])'), (m) => '${m[1]} ${m[2]}')
      .toLowerCase();
  return spaced
      .split(RegExp('[^a-z0-9]+'))
      .any((w) => w == 'rate' || w == 'rates');
}

bool _isIdent(String c) => RegExp(r'[A-Za-z0-9_$]').hasMatch(c);

bool _isChain(String c) => _isIdent(c) || c == '.' || c == '?' || c == '!';

/// The operand that ends just before [end]: a chain, or a bracketed group with
/// the chain before it.
String _leftOperand(String s, int end) {
  var i = end;
  while (i > 0 && s[i - 1] == ' ') {
    i--;
  }
  final stop = i;
  while (true) {
    if (i > 0 && (s[i - 1] == ')' || s[i - 1] == ']')) {
      var depth = 0;
      while (i > 0) {
        i--;
        final c = s[i];
        if (c == ')' || c == ']') depth++;
        if (c == '(' || c == '[') {
          depth--;
          if (depth == 0) break;
        }
      }
    }
    final before = i;
    while (i > 0 && _isChain(s[i - 1])) {
      i--;
    }
    if (i == before || !(i > 0 && (s[i - 1] == ')' || s[i - 1] == ']'))) {
      break;
    }
  }
  return s.substring(i, stop);
}

/// The operand that starts at [start]: unary prefixes, then a chain or group.
String _rightOperand(String s, int start) {
  var i = start;
  while (i < s.length && ' -!'.contains(s[i])) {
    i++;
  }
  final begin = i;
  while (true) {
    while (i < s.length && _isChain(s[i])) {
      i++;
    }
    if (i < s.length && (s[i] == '(' || s[i] == '[')) {
      var depth = 0;
      while (i < s.length) {
        final c = s[i];
        if (c == '(' || c == '[') depth++;
        if (c == ')' || c == ']') {
          depth--;
          if (depth == 0) {
            i++;
            break;
          }
        }
        i++;
      }
      continue;
    }
    break;
  }
  return s.substring(begin, i);
}

/// True when [line] multiplies by something named like a rate.
bool multipliesByRate(String line) {
  final s = _codeOnly(line);
  for (var i = 0; i < s.length; i++) {
    if (s[i] != '*') continue;
    var p = i;
    while (p > 0 && s[p - 1] == ' ') {
      p--;
    }
    final binary = p > 0 && (_isIdent(s[p - 1]) || ')]'.contains(s[p - 1]));
    if (!binary) continue;
    final next = (i + 1 < s.length && s[i + 1] == '=') ? i + 2 : i + 1;
    if (_namesRate(_leftOperand(s, i)) || _namesRate(_rightOperand(s, next))) {
      return true;
    }
  }
  for (final method in _mulMethods) {
    final needle = '.$method(';
    var from = 0;
    while (true) {
      final at = s.indexOf(needle, from);
      if (at < 0) break;
      final argStart = at + needle.length - 1;
      if (_namesRate(_leftOperand(s, at)) ||
          _namesRate(_rightOperand(s, argStart))) {
        return true;
      }
      from = at + needle.length;
    }
  }
  return false;
}

void main() {
  test('AC-2 no rate multiplication outside lib/core/currency', () {
    final files = Directory('lib')
        .listSync(recursive: true)
        .whereType<File>()
        .where((f) => f.path.endsWith('.dart'))
        .where((f) => !f.path.startsWith('lib/core/currency/'))
        .toList();
    expect(files.length, greaterThan(5), reason: 'scanned lib/');
    final found = <String>[];
    for (final f in files) {
      final lines = f.readAsLinesSync();
      for (var n = 0; n < lines.length; n++) {
        if (multipliesByRate(lines[n])) found.add('${f.path}:${n + 1}');
      }
    }
    expect(
      found,
      isEmpty,
      reason: 'only core/currency may multiply by a rate (FR-31.AC-1)',
    );
  });

  test('AC-2 detector flags rate multiplication', () {
    for (final line in [
      'final p = price * ratePpm;',
      'final p = price * rate_ppm;',
      'final p = x.checkedMul(rate.ratePpm);',
      'total *= rates[1];',
      'final p = (price + 1) * RATE_PPM;',
      'final p = source.rate(c).ratePpm * price;',
      'final p = usdRate * 2;',
      'final p = price * exchangeRate!;',
    ]) {
      expect(multipliesByRate(line), isTrue, reason: line);
    }
  });

  test('AC-2 detector ignores other code', () {
    for (final line in [
      'final g = generate(x) * 2;',
      'final r = rating * 2;',
      "final s = 'price * rate';",
      'final a = price * 2; // times ratePpm',
      'final r = ratePpm + price;',
      'final w = migrate(pool) * separateCount;',
      "import 'package:x/rates.dart';",
    ]) {
      expect(multipliesByRate(line), isFalse, reason: line);
    }
  });
}

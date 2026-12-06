import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Android meta-data that must be `false` so no SDK starts itself (NFR-P6).
const _androidOff = [
  'firebase_messaging_auto_init_enabled',
  'com.facebook.sdk.AutoInitEnabled',
  'com.facebook.sdk.AutoLogAppEventsEnabled',
  'com.facebook.sdk.AdvertiserIDCollectionEnabled',
];

/// iOS Info.plist keys that must be `false`.
const _iosOff = [
  'FirebaseMessagingAutoInitEnabled',
  'FacebookAutoInitEnabled',
  'FacebookAutoLogAppEventsEnabled',
  'FacebookAdvertiserIDCollectionEnabled',
];

/// Every `<tag .../>` or `<tag ...>` element of [tag] in [xml].
Iterable<String> _elements(String xml, String tag) =>
    RegExp('<$tag\\b[^>]*>').allMatches(xml).map((m) => m.group(0)!);

String? _attr(String element, String name) =>
    RegExp('$name="([^"]*)"').firstMatch(element)?.group(1);

void main() {
  final manifests = Directory('android/app/src')
      .listSync(recursive: true)
      .whereType<File>()
      .where((f) => f.path.endsWith('AndroidManifest.xml'))
      .toList();

  test('AC-4 the main manifest switches every SDK auto-start off', () {
    final main = File(
      'android/app/src/main/AndroidManifest.xml',
    ).readAsStringSync();
    final meta = {
      for (final e in _elements(main, 'meta-data'))
        _attr(e, 'android:name'): _attr(e, 'android:value'),
    };
    for (final name in _androidOff) {
      expect(meta[name], 'false', reason: name);
    }
    final init = _elements(main, 'provider').where(
      (e) =>
          _attr(e, 'android:name') ==
          'com.google.firebase.provider.FirebaseInitProvider',
    );
    expect(init, hasLength(1));
    expect(_attr(init.single, 'tools:node'), 'remove');
    expect(main, contains('xmlns:tools="http://schemas.android.com/tools"'));
  });

  test('AC-4 no source set re-enables an SDK auto-start', () {
    expect(manifests.length, greaterThanOrEqualTo(3));
    for (final f in manifests) {
      final xml = f.readAsStringSync();
      for (final e in _elements(xml, 'meta-data')) {
        if (_androidOff.contains(_attr(e, 'android:name'))) {
          expect(_attr(e, 'android:value'), 'false', reason: f.path);
        }
      }
      for (final e in _elements(xml, 'provider')) {
        if ((_attr(e, 'android:name') ?? '').contains('FirebaseInitProvider')) {
          expect(_attr(e, 'tools:node'), 'remove', reason: f.path);
        }
      }
    }
  });

  test('AC-4 the single iOS Info.plist switches every SDK auto-start off', () {
    final pbx = File('ios/Runner.xcodeproj/project.pbxproj').readAsStringSync();
    final plists = RegExp(r'\bINFOPLIST_FILE = ([^;]+);')
        .allMatches(pbx)
        .map((m) => m.group(1)!.trim())
        .where((p) => p.startsWith('Runner/'))
        .toSet();
    expect(plists, {'Runner/Info.plist'});

    final plist = File('ios/Runner/Info.plist').readAsStringSync();
    for (final key in _iosOff) {
      expect(
        RegExp('<key>$key</key>\\s*<false/>').hasMatch(plist),
        isTrue,
        reason: key,
      );
      expect(RegExp('<key>$key</key>').allMatches(plist), hasLength(1));
    }
  });
}

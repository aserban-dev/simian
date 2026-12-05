// Structural checks for story 1-2 (mobile scaffold). They read the project
// files from `mobile/` (the working directory of `flutter test`), so they need
// no device, network or build (T-3, T-5).
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

const envs = ['dev', 'staging', 'prod'];

Map<String, Object?> _json(String path) =>
    jsonDecode(File(path).readAsStringSync()) as Map<String, Object?>;

Iterable<File> _files(String dir, bool Function(String) keep) => Directory(
  dir,
).listSync(recursive: true).whereType<File>().where((f) => keep(f.path));

void main() {
  group('AC-1 native flavors', () {
    test('Android declares one product flavor per env in dimension env', () {
      final gradle = File('android/app/build.gradle.kts').readAsStringSync();
      expect(gradle, contains('flavorDimensions += "env"'));
      for (final env in envs) {
        final block = RegExp('create\\("$env"\\)\\s*\\{[^}]*dimension = "env"');
        expect(block.hasMatch(gradle), isTrue, reason: 'flavor $env');
      }
    });

    test('Android flavors install side by side (distinct application ids)', () {
      final gradle = File('android/app/build.gradle.kts').readAsStringSync();
      expect(gradle, contains('applicationIdSuffix = ".dev"'));
      expect(gradle, contains('applicationIdSuffix = ".staging"'));
    });

    test('iOS has a scheme per env built with that env\'s configurations', () {
      for (final env in envs) {
        final scheme = File(
          'ios/Runner.xcodeproj/xcshareddata/xcschemes/$env.xcscheme',
        );
        expect(scheme.existsSync(), isTrue, reason: 'scheme $env');
        final configs = RegExp(
          r'buildConfiguration = "([^"]+)"',
        ).allMatches(scheme.readAsStringSync()).map((m) => m.group(1)!).toSet();
        expect(configs, isNotEmpty, reason: 'scheme $env');
        for (final c in configs) {
          expect(c, endsWith('-$env'), reason: 'scheme $env uses $c');
        }
      }
    });

    test('iOS has a Debug, Release and Profile xcconfig per env', () {
      final pbx = File(
        'ios/Runner.xcodeproj/project.pbxproj',
      ).readAsStringSync();
      for (final env in envs) {
        for (final mode in ['Debug', 'Release', 'Profile']) {
          final file = File('ios/Flutter/$mode-$env.xcconfig');
          expect(file.existsSync(), isTrue, reason: file.path);
          expect(file.readAsStringSync(), contains('Generated.xcconfig'));
          expect(pbx, contains('$mode-$env'), reason: 'pbxproj $mode-$env');
        }
      }
    });

    test('no environment value is committed in the native projects', () {
      final values = <String>{
        for (final env in envs)
          ..._json('config/$env.json').entries
              .where((e) => e.key != 'SIMIAN_ENV')
              .map((e) => e.value! as String),
      };
      expect(values, isNotEmpty);
      final native = [
        ..._files(
          'android',
          (p) =>
              !p.contains('/build/') &&
              !p.contains('/.gradle/') &&
              !p.endsWith('local.properties') &&
              !p.endsWith('.png') &&
              !p.endsWith('.jar'),
        ),
        ..._files(
          'ios',
          (p) =>
              !p.contains('/Pods/') &&
              !p.contains('/build/') &&
              !p.contains('/ephemeral/') &&
              // Written by `flutter build` from the chosen config file; ignored
              // by git (ios/.gitignore), so it never reaches another build.
              !p.endsWith('Generated.xcconfig') &&
              !p.endsWith('flutter_export_environment.sh') &&
              !p.endsWith('.png'),
        ),
      ];
      for (final f in native) {
        final text = f.readAsStringSync();
        for (final v in values) {
          expect(text.contains(v), isFalse, reason: '${f.path} holds $v');
        }
      }
    });

    test('documented builds pair --flavor <env> with config/<env>.json', () {
      final doc = File('CLAUDE.md').readAsStringSync();
      final builds = RegExp(r'`flutter (?:build|run)[^`]*`').allMatches(doc);
      expect(builds, isNotEmpty);
      for (final m in builds) {
        final cmd = m.group(0)!;
        final flavor = RegExp(r'--flavor (\w+)').firstMatch(cmd)?.group(1);
        final file = RegExp(
          r'--dart-define-from-file=config/(\w+)\.json',
        ).firstMatch(cmd)?.group(1);
        expect(flavor, isNotNull, reason: cmd);
        expect(file, flavor, reason: cmd);
      }
    });
  });

  group('AC-2 core layers', () {
    test('core/ holds api, store, config, errors, l10n and ui/adaptive', () {
      for (final dir in [
        'api',
        'store',
        'config',
        'errors',
        'l10n',
        'router',
        'ui/adaptive',
      ]) {
        final d = Directory('lib/core/$dir');
        expect(d.existsSync(), isTrue, reason: d.path);
        expect(
          d.listSync().whereType<File>().any((f) => f.path.endsWith('.dart')),
          isTrue,
          reason: '${d.path} has Dart code',
        );
      }
    });

    test(
      'go_router owns navigation: no imperative Navigator routes in lib/',
      () {
        final pubspec = File('pubspec.yaml').readAsStringSync();
        expect(pubspec, contains('go_router:'));
        final router = File(
          'lib/core/router/app_router.dart',
        ).readAsStringSync();
        expect(router, contains('GoRouter('));
        for (final f in _files('lib', (p) => p.endsWith('.dart'))) {
          final text = f.readAsStringSync();
          expect(
            RegExp(r'Navigator\.(of|push|pop)').hasMatch(text),
            isFalse,
            reason: f.path,
          );
        }
      },
    );

    test('Riverpod holds state: main wraps the app in a ProviderScope', () {
      expect(
        File('pubspec.yaml').readAsStringSync(),
        contains('flutter_riverpod:'),
      );
      expect(
        File('lib/main.dart').readAsStringSync(),
        contains('ProviderScope('),
      );
    });
  });

  group('AC-3 ARB files', () {
    Map<String, Object?> arb(String lang) =>
        _json('lib/core/l10n/app_$lang.arb');
    Set<String> messages(Map<String, Object?> m) =>
        m.keys.where((k) => !k.startsWith('@')).toSet();

    test('English is the template and Spanish translates every message', () {
      expect(
        File('l10n.yaml').readAsStringSync(),
        contains('template-arb-file: app_en.arb'),
      );
      final en = arb('en');
      final es = arb('es');
      expect(en['@@locale'], 'en');
      expect(es['@@locale'], 'es');
      expect(messages(en), isNotEmpty);
      expect(messages(es), messages(en));
      for (final k in messages(es)) {
        expect((es[k]! as String).trim(), isNotEmpty, reason: 'es $k');
      }
    });

    test('only English and Spanish ARB files exist', () {
      final langs = _files(
        'lib/core/l10n',
        (p) => p.endsWith('.arb'),
      ).map((f) => f.uri.pathSegments.last).toSet();
      expect(langs, {'app_en.arb', 'app_es.arb'});
    });
  });
}

import 'dart:convert';
import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/api_base_url.dart';
import 'package:simian/core/config/app_config.dart';

const _dev = {
  'SIMIAN_ENV': 'dev',
  'SIMIAN_API_BASE_URL': 'https://api.test',
  'SIMIAN_CDN_BASE_URL': 'https://cdn.test',
};

Map<String, Map<String, dynamic>> _configFiles() => {
  for (final env in ['dev', 'staging', 'prod'])
    env:
        jsonDecode(File('config/$env.json').readAsStringSync())
            as Map<String, dynamic>,
};

void main() {
  group('AC-1 AppConfig.parse', () {
    test('valid defines with matching flavor give the config', () {
      final config = AppConfig.parse(defines: _dev, flavor: 'dev');
      expect(config.env, AppEnv.dev);
      expect(config.apiBaseUrl, Uri.parse('https://api.test'));
      expect(config.cdnBaseUrl, Uri.parse('https://cdn.test'));
    });

    test('an empty key fails naming the key', () {
      expect(
        () => AppConfig.parse(
          defines: {..._dev, 'SIMIAN_API_BASE_URL': ''},
          flavor: 'dev',
        ),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            contains('SIMIAN_API_BASE_URL'),
          ),
        ),
      );
    });

    for (final bad in ['api.dev', 'http://[bad', 'ftp://api.test']) {
      test('a malformed URL "$bad" fails naming the key', () {
        expect(
          () => AppConfig.parse(
            defines: {..._dev, 'SIMIAN_API_BASE_URL': bad},
            flavor: 'dev',
          ),
          throwsA(
            isA<StateError>().having(
              (e) => e.message,
              'message',
              contains('SIMIAN_API_BASE_URL'),
            ),
          ),
        );
      });
    }

    test('a flavor/env mismatch fails naming both', () {
      expect(
        () => AppConfig.parse(defines: _dev, flavor: 'prod'),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            allOf(contains('prod'), contains('dev')),
          ),
        ),
      );
    });

    test('no flavor fails', () {
      expect(
        () => AppConfig.parse(defines: _dev, flavor: null),
        throwsStateError,
      );
    });

    test('an unknown env fails', () {
      expect(
        () => AppConfig.parse(
          defines: {..._dev, 'SIMIAN_ENV': 'qa'},
          flavor: 'qa',
        ),
        throwsStateError,
      );
    });

    test('without defines the startup config fails', () {
      expect(AppConfig.fromEnvironment, throwsStateError);
    });
  });

  group('AC-1 config files', () {
    final files = _configFiles();

    test('every file has the same keys, the ones AppConfig reads', () {
      for (final values in files.values) {
        expect(values.keys.toSet(), {
          AppConfig.envKey,
          AppConfig.apiBaseUrlKey,
          AppConfig.cdnBaseUrlKey,
        });
      }
    });

    test('SIMIAN_ENV equals the file name', () {
      files.forEach((env, values) => expect(values['SIMIAN_ENV'], env));
    });

    test('no value repeats across environments', () {
      final all = [for (final v in files.values) ...v.values];
      expect(all.toSet().length, all.length);
    });

    test('no config value appears in lib/', () {
      final sources = Directory('lib')
          .listSync(recursive: true)
          .whereType<File>()
          .where((f) => f.path.endsWith('.dart'))
          .map((f) => f.readAsStringSync())
          .join('\n');
      for (final values in files.values) {
        for (final entry in values.entries) {
          // Env names are also the `AppEnv` values, so they may appear.
          if (entry.key == AppConfig.envKey) continue;
          expect(sources, isNot(contains(entry.value as String)));
        }
      }
    });
  });

  test('AC-2 apiBaseUrlProvider exposes the configured API base URL', () {
    final container = ProviderContainer(
      overrides: [
        appConfigProvider.overrideWithValue(
          AppConfig.parse(defines: _dev, flavor: 'dev'),
        ),
      ],
    );
    addTearDown(container.dispose);
    expect(container.read(apiBaseUrlProvider), Uri.parse('https://api.test'));
  });
}

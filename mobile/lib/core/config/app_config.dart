import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

/// The environment a build talks to (AD-1).
enum AppEnv { dev, staging, prod }

/// Environment values, read only from `config/<env>.json` through
/// `--dart-define-from-file`. Nothing environment-specific lives in code.
class AppConfig {
  const AppConfig({
    required this.env,
    required this.apiBaseUrl,
    required this.cdnBaseUrl,
  });

  static const envKey = 'SIMIAN_ENV';
  static const apiBaseUrlKey = 'SIMIAN_API_BASE_URL';
  static const cdnBaseUrlKey = 'SIMIAN_CDN_BASE_URL';

  final AppEnv env;
  final Uri apiBaseUrl;
  final Uri cdnBaseUrl;

  /// Reads the compile-time defines and checks them against the build flavor.
  /// Throws [StateError] when a key is missing or the flavor does not match.
  static AppConfig fromEnvironment() => parse(
    defines: const {
      envKey: String.fromEnvironment(envKey),
      apiBaseUrlKey: String.fromEnvironment(apiBaseUrlKey),
      cdnBaseUrlKey: String.fromEnvironment(cdnBaseUrlKey),
    },
    flavor: appFlavor,
  );

  static AppConfig parse({
    required Map<String, String> defines,
    required String? flavor,
  }) {
    String require(String key) {
      final value = defines[key] ?? '';
      if (value.isEmpty) {
        throw StateError('Missing config value $key');
      }
      return value;
    }

    final envName = require(envKey);
    Uri requireUrl(String key) {
      final uri = Uri.tryParse(require(key));
      if (uri == null ||
          (uri.scheme != 'https' && uri.scheme != 'http') ||
          uri.host.isEmpty) {
        throw StateError('Invalid config value $key');
      }
      return uri;
    }

    final apiBaseUrl = requireUrl(apiBaseUrlKey);
    final cdnBaseUrl = requireUrl(cdnBaseUrlKey);
    final env = AppEnv.values.where((e) => e.name == envName).firstOrNull;
    if (env == null) {
      throw StateError('Unknown $envKey $envName');
    }
    if (flavor != envName) {
      throw StateError('Flavor $flavor does not match $envKey $envName');
    }
    return AppConfig(env: env, apiBaseUrl: apiBaseUrl, cdnBaseUrl: cdnBaseUrl);
  }
}

/// Overridden in `main.dart` with the validated startup config.
final appConfigProvider = Provider<AppConfig>(
  (ref) => throw StateError('appConfigProvider must be overridden'),
);

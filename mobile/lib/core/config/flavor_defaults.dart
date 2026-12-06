import 'app_config.dart';

/// The client switches (`GET /config` keys, AD-15) a build uses until it has
/// read `/config` once (story 2-6, AD-21). Every switch that reaches an
/// external system is off; `reviews.write_enabled` reaches none and is on.
/// [assumption] The same in every flavor.
Map<String, bool> flavorDefaults(AppEnv env) => switch (env) {
  AppEnv.dev || AppEnv.staging || AppEnv.prod => const {
    'auth.enabled': false,
    'auth.providers.apple': false,
    'auth.providers.facebook': false,
    'auth.providers.google': false,
    'images.enabled': false,
    'integrity.enabled': false,
    'maps.enabled': false,
    'push.enabled': false,
    'reviews.write_enabled': true,
    'tips.enabled': false,
  },
};

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../config/app_config.dart';
import '../config/client_config_repository.dart';
import '../config/flavor_defaults.dart';
import 'approvals.g.dart' as generated;

/// The provider adapters of AD-21; [key] is the adapter's name in
/// `contract/client-integrations.yaml`.
enum Adapter {
  firebaseCore('firebase_core'),
  auth('auth'),
  authGoogle('auth_google'),
  authFacebook('auth_facebook'),
  authApple('auth_apple'),
  push('push'),
  integrity('integrity'),
  maps('maps'),
  tipsApple('tips_apple'),
  tipsGoogle('tips_google'),
  images('images');

  const Adapter(this.key);

  final String key;
}

/// Decides whether a provider SDK may start (AD-21, NFR-S6). Approval in
/// `docs/source-register.md` is checked first and nothing overrides it;
/// a missing key, an unknown adapter or a missing switch is off.
class IntegrationGate {
  const IntegrationGate(
    this.switches, {
    this.approved = generated.approvedRows,
    this.adapterRows = generated.adapterRows,
    this.keyAdapters = generated.keyAdapters,
  });

  /// The client switches, keyed as in `/config` (`push.enabled`).
  final Map<String, bool> switches;
  final Set<String> approved;
  final Map<String, List<String>> adapterRows;
  final Map<String, List<String>> keyAdapters;

  bool _approved(String adapter) {
    final rows = adapterRows[adapter];
    return rows != null && rows.isNotEmpty && rows.every(approved.contains);
  }

  /// Every row of every adapter of [key] is approved and its switch is on.
  bool keyOn(String key) {
    final adapters = keyAdapters[key];
    if (adapters == null || !adapters.every(_approved)) return false;
    return switches[key] ?? false;
  }

  /// Every row of [adapter] is approved and some key listing it is on.
  bool enabled(Adapter adapter) {
    if (!_approved(adapter.key)) return false;
    return keyAdapters.entries.any(
      (e) => e.value.contains(adapter.key) && keyOn(e.key),
    );
  }
}

/// The gate over the current switches; the flavor defaults until `/config`
/// (or its cache) has been read.
final integrationGateProvider = Provider<IntegrationGate>((ref) {
  final switches =
      ref.watch(clientSwitchesProvider).valueOrNull ??
      flavorDefaults(ref.watch(appConfigProvider).env);
  return IntegrationGate(switches);
});

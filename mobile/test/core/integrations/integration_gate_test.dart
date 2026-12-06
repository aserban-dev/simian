import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/config/app_config.dart';
import 'package:simian/core/config/flavor_defaults.dart';
import 'package:simian/core/integrations/approvals.g.dart';
import 'package:simian/core/integrations/integration_gate.dart';

const _rows = {
  'firebase_core': ['firebase'],
  'push': ['fcm', 'firebase'],
  'maps': ['google_maps_sdk'],
};
const _keys = {
  'push.enabled': ['firebase_core', 'push'],
  'maps.enabled': ['maps'],
  'reviews.write_enabled': <String>[],
  'ghost.enabled': ['ghost'],
};

IntegrationGate _gate(Map<String, bool> switches, Set<String> approved) =>
    IntegrationGate(
      switches,
      approved: approved,
      adapterRows: _rows,
      keyAdapters: _keys,
    );

void main() {
  group('AC-2 matrix', () {
    test('approved and on is enabled', () {
      final g = _gate({'push.enabled': true}, {'firebase', 'fcm'});
      expect(g.keyOn('push.enabled'), isTrue);
      expect(g.enabled(Adapter.push), isTrue);
      expect(g.enabled(Adapter.firebaseCore), isTrue);
    });

    test('a row not approved keeps it off although the switch is on', () {
      final g = _gate({'push.enabled': true}, {'firebase'});
      expect(g.keyOn('push.enabled'), isFalse);
      expect(g.enabled(Adapter.push), isFalse);
      expect(g.enabled(Adapter.firebaseCore), isFalse);
    });

    test('approved but switched off is off', () {
      final g = _gate({'push.enabled': false}, {'firebase', 'fcm'});
      expect(g.enabled(Adapter.push), isFalse);
      expect(g.enabled(Adapter.firebaseCore), isFalse);
    });

    test('a missing switch, key or adapter fails closed', () {
      final g = _gate({}, {'firebase', 'fcm', 'google_maps_sdk', 'ghost'});
      expect(g.keyOn('push.enabled'), isFalse);
      expect(g.keyOn('nope.enabled'), isFalse);
      expect(_gate({'ghost.enabled': true}, {}).keyOn('ghost.enabled'), false);
      // auth has no rows in this contract.
      expect(_gate({'push.enabled': true}, {}).enabled(Adapter.auth), false);
    });

    test('a key with no external system follows its switch', () {
      expect(
        _gate({
          'reviews.write_enabled': true,
        }, {}).keyOn('reviews.write_enabled'),
        isTrue,
      );
    });
  });

  test('AC-2 with the committed register no adapter is enabled', () {
    final allOn = {for (final k in keyAdapters.keys) k: true};
    final g = IntegrationGate(allOn);
    for (final a in Adapter.values) {
      expect(
        g.enabled(a),
        approvedRows.containsAll(adapterRows[a.key]!),
        reason: a.key,
      );
    }
  });

  test('AC-2 every Adapter has rows and at least one key', () {
    expect(Adapter.values.map((a) => a.key).toSet(), adapterRows.keys.toSet());
    for (final a in Adapter.values) {
      expect(adapterRows[a.key], isNotEmpty, reason: a.key);
      expect(
        keyAdapters.values.any((l) => l.contains(a.key)),
        isTrue,
        reason: a.key,
      );
    }
  });

  test('AC-2 every flavor default that is on has only approved rows', () {
    for (final env in AppEnv.values) {
      final defaults = flavorDefaults(env);
      expect(defaults.keys.toSet(), keyAdapters.keys.toSet(), reason: '$env');
      defaults.forEach((key, on) {
        if (!on) return;
        for (final adapter in keyAdapters[key]!) {
          expect(
            approvedRows.containsAll(adapterRows[adapter]!),
            isTrue,
            reason: '$env $key $adapter',
          );
        }
      });
      expect(defaults['reviews.write_enabled'], isTrue);
    }
  });
}

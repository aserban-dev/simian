import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/integrations/integration_gate.dart';

import '../../../tool/gen_approvals.dart';

void main() {
  test('AC-2 an adapter with no register rows is never enabled', () {
    const gate = IntegrationGate(
      {'push.enabled': true},
      approved: {},
      adapterRows: {'push': []},
      keyAdapters: {
        'push.enabled': ['push'],
      },
    );
    expect(gate.enabled(Adapter.push), isFalse);
  });

  test('AC-1 the generator rejects an adapter with no rows', () {
    expect(
      () => generateApprovals('', 'adapters:\n  push: []\nkeys: {}\n'),
      throwsFormatException,
    );
  });

  test('AC-1 the generator rejects a name unsafe in a Dart literal', () {
    expect(
      () => generateApprovals('', "adapters:\n  push: [\"f'x\"]\nkeys: {}\n"),
      throwsFormatException,
    );
  });

  test('AC-1 doubled edge pipes are trimmed like the API', () {
    const register =
        '## External systems\n| System | Status |\n|---|---|\n|| fcm | Approved 2026-12-01 ||\n';
    expect(approvedSystems(register), {'fcm'});
  });
}

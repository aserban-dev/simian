import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

import '../../../tool/gen_approvals.dart';

const _header = '| System | Domain | Status | Purpose |\n|---|---|---|---|\n';

void main() {
  final register = File(registerPath).readAsStringSync();
  final contract = File(contractPath).readAsStringSync();

  test('AC-1 regenerating approvals equals the committed approvals.g.dart', () {
    expect(
      generateApprovals(register, contract),
      File(outputPath).readAsStringSync(),
    );
  });

  test('AC-1 generation is deterministic', () {
    expect(
      generateApprovals(register, contract),
      generateApprovals(register, contract),
    );
  });

  test('AC-1 a register change makes the committed file stale', () {
    final changed =
        '$register\n## External systems\n\n$_header'
        '| firebase | firebase.google.com | Approved 2026-12-06 | x |\n';
    expect(
      generateApprovals(changed, contract),
      isNot(File(outputPath).readAsStringSync()),
    );
  });

  group('AC-1 approvedSystems', () {
    test('reads Approved and Approved <date>, case-insensitive, trimmed', () {
      const r =
          '## External systems\n\n$_header'
          '| `fcm` | a.example | **Approved** | x |\n'
          '| firebase | b.example | approved 2026-12-06 | x |\n'
          '| maps | c.example | Proposed | x |\n'
          '| cdn | d.example | Approvedish | x |\n';
      expect(approvedSystems(r), {'fcm', 'firebase'});
    });

    test('ignores rows outside the External systems table', () {
      const r =
          '## Other\n\n$_header| fcm | a.example | Approved | x |\n'
          '## External systems\n\n$_header';
      expect(approvedSystems(r), isEmpty);
    });

    test('an empty register approves nothing (fail-closed)', () {
      expect(approvedSystems(''), isEmpty);
    });
  });

  test('AC-1 a key naming an unknown adapter is rejected', () {
    expect(
      () => generateApprovals(
        '',
        'adapters:\n  a: [x]\nkeys:\n  k.enabled: [b]\n',
      ),
      throwsFormatException,
    );
  });
}

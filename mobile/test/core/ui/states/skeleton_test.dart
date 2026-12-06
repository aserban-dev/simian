// FR-42.AC-6: skeleton blocks shimmer, and stay still under Reduce Motion.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/ui/states/skeleton.dart';

import 'states_harness.dart';

const _block = SizedBox(
  width: 200,
  child: SkeletonBlock(height: 20, width: 200),
);

void main() {
  testWidgets('FR-42.AC-6 Reduce Motion: no animation ticks', (tester) async {
    await pumpState(
      tester,
      _block,
      media: (m) => m.copyWith(disableAnimations: true),
    );
    await tester.pumpAndSettle();
    expect(tester.hasRunningAnimations, isFalse);
    expect(
      find.descendant(
        of: find.byType(SkeletonBlock),
        matching: find.byType(AnimatedBuilder),
      ),
      findsNothing,
    );
    expect(tester.getSize(find.byType(SkeletonBlock)), const Size(200, 20));
  });

  testWidgets('FR-42.AC-6 shimmer animates when motion is allowed', (
    tester,
  ) async {
    await pumpState(tester, _block);
    expect(tester.hasRunningAnimations, isTrue);

    Gradient gradient() =>
        (tester
                    .widget<DecoratedBox>(
                      find.descendant(
                        of: find.byType(SkeletonBlock),
                        matching: find.byType(DecoratedBox),
                      ),
                    )
                    .decoration
                as BoxDecoration)
            .gradient!;
    final before = (gradient() as LinearGradient).begin;
    await tester.pump(const Duration(milliseconds: 300));
    expect((gradient() as LinearGradient).begin, isNot(before));
  });

  testWidgets('FR-42.AC-6 turning Reduce Motion on stops the shimmer', (
    tester,
  ) async {
    await pumpState(tester, _block);
    expect(tester.hasRunningAnimations, isTrue);
    await pumpState(
      tester,
      _block,
      media: (m) => m.copyWith(disableAnimations: true),
    );
    await tester.pumpAndSettle();
    expect(tester.hasRunningAnimations, isFalse);
  });

  testWidgets('FR-42.AC-6 a null width fills a loose parent width', (
    tester,
  ) async {
    await pumpState(
      tester,
      const SizedBox(
        width: 180,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [SkeletonBlock(height: 14)],
        ),
      ),
    );
    expect(tester.getSize(find.byType(SkeletonBlock)), const Size(180, 14));
  });

  testWidgets('FR-42.AC-6 skeletons are hidden from screen readers', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    await pumpState(tester, _block);
    expect(
      find.descendant(
        of: find.byType(SkeletonBlock),
        matching: find.byType(ExcludeSemantics),
      ),
      findsOneWidget,
    );
    handle.dispose();
  });
}

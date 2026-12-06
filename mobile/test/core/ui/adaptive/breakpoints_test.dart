import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/ui/adaptive/breakpoints.dart';

void main() {
  test('AC-1: window size classes', () {
    expect(windowSizeFor(599), WindowSize.compact);
    expect(windowSizeFor(600), WindowSize.medium);
    expect(windowSizeFor(839), WindowSize.medium);
    expect(windowSizeFor(840), WindowSize.expanded);
  });

  test('AC-1: grid columns per device and orientation', () {
    expect(gridColumnsFor(const Size(400, 800)), 2);
    expect(gridColumnsFor(const Size(800, 400)), 3);
    expect(gridColumnsFor(const Size(700, 1000)), 4);
    expect(gridColumnsFor(const Size(800, 700)), 4);
    expect(gridColumnsFor(const Size(1200, 800)), 5);
  });

  test('AC-4: columns halve at text scale 2, minimum 1', () {
    expect(gridColumnsFor(const Size(400, 800), textScale: 2), 1);
    expect(gridColumnsFor(const Size(800, 400), textScale: 2), 1);
    expect(gridColumnsFor(const Size(700, 1000), textScale: 2), 2);
    expect(gridColumnsFor(const Size(1200, 800), textScale: 2), 2);
  });

  test('AC-2: master-detail only on tablets, wide or medium landscape', () {
    expect(usesMasterDetail(const Size(1200, 800)), isTrue);
    expect(usesMasterDetail(const Size(800, 700)), isTrue);
    expect(usesMasterDetail(const Size(700, 1000)), isFalse);
    expect(usesMasterDetail(const Size(400, 800)), isFalse);
    expect(usesMasterDetail(const Size(800, 400)), isFalse);
    expect(usesMasterDetail(const Size(900, 400)), isFalse);
  });

  test('AC-3: screen margins', () {
    expect(screenMarginFor(WindowSize.compact), 16);
    expect(screenMarginFor(WindowSize.medium), 24);
    expect(screenMarginFor(WindowSize.expanded), 24);
  });
}

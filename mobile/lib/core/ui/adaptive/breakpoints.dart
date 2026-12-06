import 'package:flutter/widgets.dart';

/// Widths below this are compact.
const mediumWidthBreakpoint = 600.0;

/// Widths at or above this are expanded (navigation rail, master-detail).
const expandedWidthBreakpoint = 840.0;

/// A view whose shortest side is below this is a phone.
const phoneShortestSide = 600.0;

/// Horizontal gap between cards and rows.
const gridGutter = 12.0;

/// Width classes: compact < 600, medium 600-839, expanded >= 840 dp.
enum WindowSize { compact, medium, expanded }

WindowSize windowSizeFor(double width) => width >= expandedWidthBreakpoint
    ? WindowSize.expanded
    : width >= mediumWidthBreakpoint
    ? WindowSize.medium
    : WindowSize.compact;

WindowSize windowSizeOf(BuildContext context) =>
    windowSizeFor(MediaQuery.sizeOf(context).width);

/// A phone is a view whose shortest side is below 600 dp, in any orientation.
bool isPhone(Size size) => size.shortestSide < phoneShortestSide;

bool isLandscape(Size size) => size.width > size.height;

/// Product columns for a full-width listing. Phones: 2 (3 in landscape);
/// tablets: 4 at medium width, 5 at expanded width. From text scale 2 the
/// count halves (minimum 1) so large text never clips.
int gridColumnsFor(Size size, {double textScale = 1}) {
  final base = isPhone(size)
      ? (isLandscape(size) ? 3 : 2)
      : switch (windowSizeFor(size.width)) {
          WindowSize.expanded => 5,
          _ => 4,
        };
  return textScale >= 2 ? (base ~/ 2).clamp(1, base) : base;
}

/// Screen margin: 16 compact, 24 otherwise.
double screenMarginFor(WindowSize size) => size == WindowSize.compact ? 16 : 24;

/// Listing beside detail: tablets only, at expanded width or at medium width
/// in landscape. A phone never uses it.
bool usesMasterDetail(Size size) {
  if (isPhone(size)) return false;
  return switch (windowSizeFor(size.width)) {
    WindowSize.expanded => true,
    WindowSize.medium => isLandscape(size),
    WindowSize.compact => false,
  };
}

import 'package:flutter/material.dart';

import '../theme/simian_theme.dart';
import '../theme/simian_tokens.dart';

/// A `surface-sunken` placeholder block with a gentle shimmer (FR-42.AC-6).
///
/// The shimmer stops when the platform asks for reduced motion
/// (`MediaQuery.disableAnimationsOf`). Hidden from screen readers.
class SkeletonBlock extends StatefulWidget {
  const SkeletonBlock({
    super.key,
    this.height,
    this.width,
    this.radius = SimianRadii.sm,
  });

  /// Null fills the parent's constraint in that direction.
  final double? height;
  final double? width;
  final double radius;

  static const period = Duration(milliseconds: 1400);

  @override
  State<SkeletonBlock> createState() => _SkeletonBlockState();
}

class _SkeletonBlockState extends State<SkeletonBlock>
    with SingleTickerProviderStateMixin {
  late final _controller = AnimationController(
    vsync: this,
    duration: SkeletonBlock.period,
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (MediaQuery.disableAnimationsOf(context)) {
      _controller.stop();
    } else if (!_controller.isAnimating) {
      _controller.repeat();
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final base = context.palette.surfaceSunken;
    final highlight = Color.lerp(base, context.palette.surfaceBase, 0.6)!;
    final still = MediaQuery.disableAnimationsOf(context);
    return ExcludeSemantics(
      child: SizedBox(
        height: widget.height,
        width: widget.width,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(widget.radius),
          child: still
              ? ColoredBox(color: base)
              : AnimatedBuilder(
                  animation: _controller,
                  builder: (context, _) {
                    // The light band sweeps from left to right.
                    final x = _controller.value * 4 - 3;
                    return DecoratedBox(
                      decoration: BoxDecoration(
                        gradient: LinearGradient(
                          begin: Alignment(x, 0),
                          end: Alignment(x + 2, 0),
                          colors: [base, highlight, base],
                        ),
                      ),
                    );
                  },
                ),
        ),
      ),
    );
  }
}

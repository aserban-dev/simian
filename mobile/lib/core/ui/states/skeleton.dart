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

  /// Null height fills a tight parent constraint (or is zero under a loose
  /// one); null width fills the parent's maximum width, which must be bounded.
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

  /// Set from `MediaQuery.disableAnimationsOf` in [didChangeDependencies].
  bool _still = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _still = MediaQuery.disableAnimationsOf(context);
    if (_still) {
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
    return ExcludeSemantics(
      child: SizedBox(
        height: widget.height,
        width: widget.width ?? double.infinity,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(widget.radius),
          child: _still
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

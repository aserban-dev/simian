import 'package:flutter/widgets.dart';

import '../../l10n/app_localizations.dart';

/// The Peek logo (OD-1): a monkey face peeking over a shopping basket.
///
/// Drawn with a [CustomPainter] from the source artwork in
/// `assets/brand/peek.svg` (viewBox 0 0 100 100), so no SVG package is needed.
class SimianLogo extends StatelessWidget {
  const SimianLogo({super.key, this.size = 48});

  /// Width and height in logical pixels.
  final double size;

  @override
  Widget build(BuildContext context) => Semantics(
    label: AppLocalizations.of(context).logoLabel,
    image: true,
    child: CustomPaint(size: Size.square(size), painter: const PeekPainter()),
  );
}

/// Paints `assets/brand/peek.svg`. Artwork colours are fixed: the logo looks
/// the same on light and dark surfaces.
class PeekPainter extends CustomPainter {
  const PeekPainter();

  static const fur = Color(0xFF8A5A3B);
  static const face = Color(0xFFF3D9B8);
  static const eye = Color(0xFF231C16);
  static const basket = Color(0xFF1D6B50);
  static const weave = Color(0xFFF5C43A);

  @override
  void paint(Canvas canvas, Size size) {
    canvas.save();
    canvas.scale(size.width / 100, size.height / 100);
    final fill = Paint()..style = PaintingStyle.fill;
    fill.color = fur;
    canvas
      ..drawCircle(const Offset(30, 40), 11, fill)
      ..drawCircle(const Offset(70, 40), 11, fill)
      ..drawCircle(const Offset(50, 44), 22, fill);
    fill.color = face;
    canvas.drawOval(
      Rect.fromCenter(center: const Offset(50, 50), width: 28, height: 22),
      fill,
    );
    fill.color = eye;
    canvas
      ..drawCircle(const Offset(43, 44), 3, fill)
      ..drawCircle(const Offset(57, 44), 3, fill);
    fill.color = basket;
    canvas.drawPath(
      Path()
        ..moveTo(14, 58)
        ..lineTo(86, 58)
        ..lineTo(78, 86)
        ..lineTo(22, 86)
        ..close(),
      fill,
    );
    final stroke = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4
      ..color = weave;
    canvas
      ..drawLine(const Offset(26, 66), const Offset(74, 66), stroke)
      ..drawLine(const Offset(30, 76), const Offset(70, 76), stroke)
      ..restore();
  }

  @override
  bool shouldRepaint(PeekPainter oldDelegate) => false;
}

import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import '../../l10n/app_localizations.dart';

/// The mascot's empty-state poses; sources in `assets/mascot/<pose>.svg`.
enum MascotPose { basket, parcel, binoculars, mapPin }

/// The Peek monkey in [pose], labelled for screen readers.
///
/// It is 160 logical pixels at normal text size and shrinks as the text scale
/// grows (`160 / textScale`), but never below 96.
class Mascot extends StatelessWidget {
  const Mascot({super.key, required this.pose});

  final MascotPose pose;

  static const maxSize = 160.0;
  static const minSize = 96.0;

  /// The mascot's side length for a text scale of [textScale].
  static double sizeFor(double textScale) =>
      math.max(minSize, math.min(maxSize, maxSize / textScale));

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final scale = MediaQuery.textScalerOf(context).scale(1);
    return Semantics(
      label: switch (pose) {
        MascotPose.basket => l10n.mascotBasketLabel,
        MascotPose.parcel => l10n.mascotParcelLabel,
        MascotPose.binoculars => l10n.mascotBinocularsLabel,
        MascotPose.mapPin => l10n.mascotMapPinLabel,
      },
      image: true,
      child: CustomPaint(
        size: Size.square(sizeFor(scale)),
        painter: MascotPainter(pose),
      ),
    );
  }
}

/// Paints `assets/mascot/<pose>.svg` (viewBox 0 0 100 100) shape by shape, in
/// the same order. Artwork colours are fixed, like `PeekPainter`'s.
class MascotPainter extends CustomPainter {
  const MascotPainter(this.pose);

  final MascotPose pose;

  static const fur = Color(0xFF8A5A3B);
  static const face = Color(0xFFF3D9B8);
  static const eye = Color(0xFF231C16);
  static const basket = Color(0xFF1D6B50);
  static const banana = Color(0xFFF5C43A);
  static const cardboard = Color(0xFFC89B63);

  @override
  void paint(Canvas canvas, Size size) {
    canvas
      ..save()
      ..scale(size.width / 100, size.height / 100);
    final fill = Paint()..style = PaintingStyle.fill;

    void oval(double cx, double cy, double rx, double ry, Color c) =>
        canvas.drawOval(
          Rect.fromCenter(
            center: Offset(cx, cy),
            width: rx * 2,
            height: ry * 2,
          ),
          fill..color = c,
        );
    void circle(double cx, double cy, double r, Color c) =>
        canvas.drawCircle(Offset(cx, cy), r, fill..color = c);
    void line(
      double x1,
      double y1,
      double x2,
      double y2,
      Color c,
      double w, {
      bool round = false,
    }) => canvas.drawLine(
      Offset(x1, y1),
      Offset(x2, y2),
      Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = w
        ..strokeCap = round ? StrokeCap.round : StrokeCap.butt
        ..color = c,
    );
    void arm(double x1, double y1, double x2, double y2) =>
        line(x1, y1, x2, y2, fur, 6, round: true);
    void feet() {
      oval(42, 91, 6, 4, fur);
      oval(58, 91, 6, 4, fur);
    }

    void head() {
      circle(36, 30, 7, fur);
      circle(64, 30, 7, fur);
      circle(50, 32, 15, fur);
      oval(50, 35, 10, 8, face);
    }

    void eyes() {
      circle(45, 32, 2, eye);
      circle(55, 32, 2, eye);
    }

    oval(50, 62, 15, 17, fur);
    switch (pose) {
      case MascotPose.basket:
        head();
        eyes();
        arm(38, 55, 32, 70);
        arm(62, 55, 68, 70);
        canvas.drawPath(
          Path()
            ..moveTo(28, 68)
            ..lineTo(72, 68)
            ..lineTo(66, 90)
            ..lineTo(34, 90)
            ..close(),
          fill..color = basket,
        );
        line(33, 75, 67, 75, banana, 3);
        line(35, 83, 65, 83, banana, 3);
      case MascotPose.parcel:
        head();
        eyes();
        arm(38, 55, 24, 38);
        arm(62, 56, 68, 64);
        circle(24, 38, 4, fur);
        canvas.drawRect(
          const Rect.fromLTWH(24, 62, 52, 32),
          fill..color = cardboard,
        );
        line(24, 70, 76, 70, fur, 2);
        canvas.drawRect(
          const Rect.fromLTWH(44, 62, 12, 32),
          fill..color = banana,
        );
      case MascotPose.binoculars:
        feet();
        head();
        arm(38, 55, 44, 40);
        arm(62, 55, 56, 40);
        circle(44, 33, 6, eye);
        circle(56, 33, 6, eye);
        circle(44, 33, 3, banana);
        circle(56, 33, 3, banana);
      case MascotPose.mapPin:
        feet();
        head();
        eyes();
        arm(38, 55, 34, 72);
        arm(62, 52, 74, 36);
        canvas.drawPath(
          Path()
            ..moveTo(71, 26)
            ..lineTo(85, 26)
            ..lineTo(78, 40)
            ..close(),
          fill..color = banana,
        );
        circle(78, 22, 9, banana);
        circle(78, 22, 3.5, fur);
    }
    canvas.restore();
  }

  @override
  bool shouldRepaint(MascotPainter oldDelegate) => oldDelegate.pose != pose;
}

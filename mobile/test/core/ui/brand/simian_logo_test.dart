import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/ui/brand/simian_logo.dart';

Future<void> _pump(WidgetTester tester, Locale locale) => tester.pumpWidget(
  MaterialApp(
    locale: locale,
    localizationsDelegates: AppLocalizations.localizationsDelegates,
    supportedLocales: AppLocalizations.supportedLocales,
    home: const Center(child: SimianLogo(size: 60)),
  ),
);

void main() {
  testWidgets('AC-4 SimianLogo renders with a localised label', (tester) async {
    final handle = tester.ensureSemantics();
    await _pump(tester, const Locale('en'));
    expect(find.byType(SimianLogo), findsOneWidget);
    expect(tester.getSize(find.byType(SimianLogo)), const Size(60, 60));
    expect(find.bySemanticsLabel('Simian logo'), findsOneWidget);

    await _pump(tester, const Locale('es'));
    await tester.pumpAndSettle();
    expect(find.bySemanticsLabel('Logotipo de Simian'), findsOneWidget);
    handle.dispose();
  });

  testWidgets('AC-4 the Peek painter draws without errors', (tester) async {
    await _pump(tester, const Locale('en'));
    expect(tester.takeException(), isNull);
    expect(
      find.byWidgetPredicate(
        (w) => w is CustomPaint && w.painter is PeekPainter,
      ),
      findsOneWidget,
    );
  });
}

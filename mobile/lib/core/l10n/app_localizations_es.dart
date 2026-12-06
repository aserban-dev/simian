// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Spanish Castilian (`es`).
class AppLocalizationsEs extends AppLocalizations {
  AppLocalizationsEs([String locale = 'es']) : super(locale);

  @override
  String get appTitle => 'Simian';

  @override
  String get tabShop => 'Tienda';

  @override
  String get tabBasket => 'Cesta';

  @override
  String get tabOrders => 'Pedidos';

  @override
  String get tabProfile => 'Perfil';

  @override
  String get logoLabel => 'Logotipo de Simian';

  @override
  String get loadErrorMessage =>
      'Algo ha fallado. Comprueba tu conexión e inténtalo de nuevo.';

  @override
  String get offlineBanner =>
      'Estás sin conexión. Te mostramos lo que guardamos antes.';

  @override
  String get offlineNeedsConnection =>
      'Esto necesita conexión. Comprueba tu señal e inténtalo de nuevo.';

  @override
  String get retry => 'Reintentar';

  @override
  String get listingEnd => 'Eso es todo';

  @override
  String get selectProductHint =>
      'Selecciona un producto para ver sus detalles';

  @override
  String get noRatingsYet => 'Aún sin valoraciones';

  @override
  String ratingShort(String average, int count) {
    return '$average ($count)';
  }

  @override
  String ratingLabel(String average, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count valoraciones',
      one: '1 valoración',
    );
    return 'Valoración de $average sobre 5 con $_temp0';
  }

  @override
  String discountBadge(int percent) {
    return '-$percent %';
  }

  @override
  String discountLabel(int percent) {
    return '$percent % de descuento';
  }

  @override
  String priceLabel(String price) {
    return 'Precio $price';
  }

  @override
  String originalPriceLabel(String price) {
    return 'Antes $price';
  }

  @override
  String carouselPosition(int current, int total) {
    return '$current de $total';
  }
}

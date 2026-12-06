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
  String get offlineBanner =>
      'Estás sin conexión. Te mostramos lo que guardamos antes.';

  @override
  String get retry => 'Reintentar';

  @override
  String get errorOffline =>
      'No tienes conexión. Comprueba tu conexión e inténtalo de nuevo.';

  @override
  String get errorUnreachable =>
      'No podemos conectar con Simian ahora. Inténtalo de nuevo en un momento.';

  @override
  String get errorBackend =>
      'Algo ha fallado por nuestra parte. Inténtalo de nuevo en un momento.';

  @override
  String get errorStorePurchaseFailed =>
      'La tienda no ha podido completar la compra. No se ha cobrado nada. Inténtalo de nuevo.';

  @override
  String get errorUnauthenticated =>
      'Se ha cerrado tu sesión. Vuelve a iniciar sesión para continuar.';

  @override
  String get errorNotFound =>
      'No lo hemos encontrado. Puede que se haya eliminado. Inténtalo de nuevo o vuelve a la tienda.';

  @override
  String get errorValidationFailed =>
      'Algunos datos no parecen correctos. Revísalos e inténtalo de nuevo.';

  @override
  String get errorPriceChanged =>
      'Algunos precios han cambiado desde que los añadiste. Revisa el nuevo total y vuelve a hacer el pedido.';

  @override
  String get errorCardDeclined =>
      'Esa tarjeta de juguete ha sido rechazada. Elige otra tarjeta de juguete.';

  @override
  String get errorGeocodeNoMatch =>
      'No hemos encontrado esa dirección. Revísala e inténtalo de nuevo.';

  @override
  String get errorRateLimited =>
      '¡Vaya, qué rápido! Espera un segundo e inténtalo de nuevo.';

  @override
  String get errorIntegrityRequired =>
      'No hemos podido verificar este dispositivo. Actualiza la app e inténtalo de nuevo.';

  @override
  String get errorGeneric => 'Algo ha fallado. Inténtalo de nuevo.';

  @override
  String get errorIconLabel => 'Error';

  @override
  String get goHome => 'Ir al inicio';

  @override
  String get emptyGuestBasketMessage =>
      'Crea una cuenta para empezar a llenar una cesta';

  @override
  String get emptyBasketMessage => 'Tu cesta se siente sola';

  @override
  String get emptyGuestOrdersMessage =>
      'Tus paquetes de mentira aparecerán aquí';

  @override
  String get emptyOrdersMessage => 'Aún no tienes pedidos';

  @override
  String get emptyWishlistMessage => 'Aún no has guardado nada';

  @override
  String get emptySearchMessage => 'Nada coincide con esa búsqueda';

  @override
  String get emptyAddressesMessage => 'Añade una dirección de entrega';

  @override
  String get actionCreateAccount => 'Crear una cuenta';

  @override
  String get actionBrowseProducts => 'Ver productos';

  @override
  String get actionStartShopping => 'Empezar a comprar';

  @override
  String get actionClearFilters => 'Borrar filtros';

  @override
  String get actionAddAddress => 'Añadir dirección';

  @override
  String get mascotBasketLabel => 'Mono de Simian con una cesta vacía';

  @override
  String get mascotParcelLabel => 'Mono de Simian saludando desde un paquete';

  @override
  String get mascotBinocularsLabel => 'Mono de Simian mirando con prismáticos';

  @override
  String get mascotMapPinLabel => 'Mono de Simian con un marcador de mapa';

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

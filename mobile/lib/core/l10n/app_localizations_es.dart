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

  @override
  String get profileTitle => 'Perfil';

  @override
  String get photoCreditsTitle => 'Créditos de las fotos';

  @override
  String get privacyPolicyTitle => 'Política de privacidad';

  @override
  String get aboutTitle => 'Acerca de';

  @override
  String get openLinkHint => 'Se abre en el navegador';

  @override
  String get linkOpenFailed => 'No se pudo abrir el enlace';

  @override
  String get creditsSourcesHeading => 'Fuentes de las imágenes';

  @override
  String get creditsPhotosHeading => 'Fotos';

  @override
  String creditsSourceLicense(String license) {
    return 'Licencia: $license';
  }

  @override
  String creditsProvenance(String source, String license) {
    return '$source · $license';
  }

  @override
  String get creditsUnknownCreator => 'Autor desconocido';

  @override
  String creditsItemLabel(String creator, String source, String license) {
    return '$creator, $source, licencia $license';
  }

  @override
  String get creditsLoadMore => 'Cargar más';

  @override
  String get creditsLoading => 'Cargando créditos';

  @override
  String aboutVersion(String version) {
    return 'Versión $version';
  }

  @override
  String get aboutPurchasesPretend =>
      'Las compras en Simian son de mentira: no se cobra nada y no se envía nada.';

  @override
  String get aboutTipsReal =>
      'Las propinas son pagos reales y no desbloquean nada.';

  @override
  String get aboutSupportHeading => 'Apoya a Simian';

  @override
  String get aboutSupportBody =>
      'Si te gusta Simian, puedes dejar una propina opcional.';

  @override
  String get aboutContactHeading => 'Contacto';

  @override
  String aboutContactLabel(String email) {
    return 'Escribir a $email';
  }

  @override
  String get settingsLanguage => 'Idioma';

  @override
  String get settingsCurrency => 'Moneda';

  @override
  String get useDeviceSetting => 'Usar el ajuste del dispositivo';

  @override
  String get languageNameEn => 'English';

  @override
  String get languageNameEs => 'Español';

  @override
  String get currencyNameEur => 'Euro (EUR)';

  @override
  String get currencyNameUsd => 'Dólar estadounidense (USD)';

  @override
  String get currencyNameGbp => 'Libra esterlina (GBP)';

  @override
  String get settingsSaveFailed =>
      'No se pudo guardar tu elección. Inténtalo de nuevo.';

  @override
  String get searchHint => 'Buscar productos';

  @override
  String get searchTitle => 'Buscar';

  @override
  String get searchRecentHeading => 'Búsquedas recientes';

  @override
  String get searchClearRecent => 'Borrar búsquedas recientes';

  @override
  String searchRecentTapLabel(String query) {
    return 'Buscar de nuevo $query';
  }

  @override
  String get filterButton => 'Filtrar';

  @override
  String filterButtonCount(int count) {
    return 'Filtrar ($count)';
  }

  @override
  String sortButton(String sort) {
    return 'Ordenar: $sort';
  }

  @override
  String get sortTitle => 'Ordenar por';

  @override
  String get sortNewest => 'Más recientes';

  @override
  String get sortPriceAsc => 'Precio: de menor a mayor';

  @override
  String get sortPriceDesc => 'Precio: de mayor a menor';

  @override
  String get sortRating => 'Valoración';

  @override
  String get filterSheetTitle => 'Filtros';

  @override
  String get filterCategoryHeading => 'Categoría';

  @override
  String get filterAllCategories => 'Todas las categorías';

  @override
  String filterPriceHeading(String currency) {
    return 'Precio ($currency)';
  }

  @override
  String get filterPriceMin => 'Mín.';

  @override
  String get filterPriceMax => 'Máx.';

  @override
  String get filterRatingHeading => 'Valoración';

  @override
  String get filterRatingAny => 'Cualquiera';

  @override
  String get filterRating3 => '3★ o más';

  @override
  String get filterRating4 => '4★ o más';

  @override
  String get filterShowResults => 'Ver resultados';

  @override
  String filterShowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count resultados',
      one: '1 resultado',
    );
    return 'Ver $_temp0';
  }

  @override
  String filterShowCountMore(int count) {
    return 'Ver más de $count resultados';
  }

  @override
  String get filterClearAll => 'Borrar todo';

  @override
  String get filterActiveLabel => 'Filtros activos';

  @override
  String filterChipRemove(String filter) {
    return 'Quitar el filtro $filter';
  }

  @override
  String filterChipPriceRange(String min, String max) {
    return '$min – $max';
  }

  @override
  String filterChipPriceFrom(String min) {
    return 'Desde $min';
  }

  @override
  String filterChipPriceUpTo(String max) {
    return 'Hasta $max';
  }

  @override
  String searchResultsTitle(String query) {
    return 'Resultados de «$query»';
  }

  @override
  String get accountReasonBasket =>
      'Crea una cuenta gratis para llenar tu cesta';

  @override
  String get accountReasonWishlist =>
      'Crea una cuenta gratis para guardar favoritos';

  @override
  String get accountReasonReview =>
      'Crea una cuenta gratis para escribir una reseña';

  @override
  String get accountReasonAddress =>
      'Crea una cuenta gratis para guardar una dirección';

  @override
  String get accountReasonCheckout =>
      'Crea una cuenta gratis para hacer un pedido de mentira';

  @override
  String get accountReasonNotifications =>
      'Crea una cuenta gratis para recibir avisos de entrega';

  @override
  String get accountReasonOrders =>
      'Crea una cuenta gratis para ver tus pedidos';

  @override
  String get accountSheetFooter => '¿Eres nuevo o vuelves? Es el mismo paso.';

  @override
  String get accountSheetUnavailable =>
      'Ahora mismo no se puede iniciar sesión.';

  @override
  String get accountSheetClose => 'Cerrar';

  @override
  String get signInProviderApple => 'Apple';

  @override
  String get signInProviderGoogle => 'Google';

  @override
  String get signInProviderFacebook => 'Facebook';

  @override
  String signInContinueWith(String provider) {
    return 'Continuar con $provider';
  }

  @override
  String signInFailed(String provider) {
    return 'No se pudo iniciar sesión con $provider. Inténtalo de nuevo o elige otra opción.';
  }
}

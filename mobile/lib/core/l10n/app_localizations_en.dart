// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Simian';

  @override
  String get tabShop => 'Shop';

  @override
  String get tabBasket => 'Basket';

  @override
  String get tabOrders => 'Orders';

  @override
  String get tabProfile => 'Profile';

  @override
  String get logoLabel => 'Simian logo';

  @override
  String get loadErrorMessage =>
      'Something went wrong. Check your connection and try again.';

  @override
  String get offlineBanner => 'You\'re offline. Showing what we saved earlier.';

  @override
  String get offlineNeedsConnection =>
      'This needs a connection. Check your signal and try again.';

  @override
  String get retry => 'Retry';

  @override
  String get listingEnd => 'That\'s everything';

  @override
  String get selectProductHint => 'Select a product to see its details';

  @override
  String get noRatingsYet => 'No ratings yet';

  @override
  String ratingShort(String average, int count) {
    return '$average ($count)';
  }

  @override
  String ratingLabel(String average, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count ratings',
      one: '1 rating',
    );
    return 'Rated $average out of 5 from $_temp0';
  }

  @override
  String discountBadge(int percent) {
    return '-$percent%';
  }

  @override
  String discountLabel(int percent) {
    return '$percent% off';
  }

  @override
  String priceLabel(String price) {
    return 'Price $price';
  }

  @override
  String originalPriceLabel(String price) {
    return 'Was $price';
  }

  @override
  String carouselPosition(int current, int total) {
    return '$current of $total';
  }
}

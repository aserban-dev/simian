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
  String get offlineBanner => 'You\'re offline. Showing what we saved earlier.';

  @override
  String get retry => 'Retry';

  @override
  String get errorOffline =>
      'You\'re offline. Check your connection and try again.';

  @override
  String get errorUnreachable =>
      'Can\'t reach Simian right now. Try again in a moment.';

  @override
  String get errorBackend =>
      'Something went wrong on our side. Try again in a moment.';

  @override
  String get errorStorePurchaseFailed =>
      'The store couldn\'t complete the purchase. Nothing was charged. Try again.';

  @override
  String get errorUnauthenticated =>
      'You\'ve been signed out. Sign in again to continue.';

  @override
  String get errorNotFound =>
      'We couldn\'t find that. It may have been removed. Try again or go back to the shop.';

  @override
  String get errorValidationFailed =>
      'Some details don\'t look right. Check them and try again.';

  @override
  String get errorPriceChanged =>
      'Some prices changed since you added them. Check the new total and place your order again.';

  @override
  String get errorCardDeclined =>
      'That play card was declined. Pick another play card.';

  @override
  String get errorGeocodeNoMatch =>
      'We couldn\'t find that address. Check it and try again.';

  @override
  String get errorRateLimited =>
      'Whoa, that was fast! Give it a second and try again.';

  @override
  String get errorIntegrityRequired =>
      'This device couldn\'t be verified. Update the app and try again.';

  @override
  String get errorGeneric => 'Something went wrong. Try again.';

  @override
  String get errorIconLabel => 'Error';

  @override
  String get goHome => 'Go to Home';

  @override
  String get emptyGuestBasketMessage =>
      'Make an account to start filling a basket';

  @override
  String get emptyBasketMessage => 'Your basket\'s feeling lonely';

  @override
  String get emptyGuestOrdersMessage =>
      'Your pretend parcels will show up here';

  @override
  String get emptyOrdersMessage => 'No orders yet';

  @override
  String get emptyWishlistMessage => 'Nothing saved yet';

  @override
  String get emptySearchMessage => 'Nothing matched that search';

  @override
  String get emptyAddressesMessage => 'Add a delivery address';

  @override
  String get actionCreateAccount => 'Create an account';

  @override
  String get actionBrowseProducts => 'Browse products';

  @override
  String get actionStartShopping => 'Start shopping';

  @override
  String get actionClearFilters => 'Clear filters';

  @override
  String get actionAddAddress => 'Add address';

  @override
  String get mascotBasketLabel => 'Simian monkey holding an empty basket';

  @override
  String get mascotParcelLabel => 'Simian monkey waving from a parcel';

  @override
  String get mascotBinocularsLabel =>
      'Simian monkey looking through binoculars';

  @override
  String get mascotMapPinLabel => 'Simian monkey holding a map pin';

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

  @override
  String get profileTitle => 'Profile';

  @override
  String get photoCreditsTitle => 'Photo credits';

  @override
  String get privacyPolicyTitle => 'Privacy policy';

  @override
  String get aboutTitle => 'About';

  @override
  String get openLinkHint => 'Opens in your browser';

  @override
  String get linkOpenFailed => 'Couldn\'t open the link';

  @override
  String get creditsSourcesHeading => 'Image sources';

  @override
  String get creditsPhotosHeading => 'Photos';

  @override
  String creditsSourceLicense(String license) {
    return 'Licence: $license';
  }

  @override
  String creditsProvenance(String source, String license) {
    return '$source · $license';
  }

  @override
  String get creditsUnknownCreator => 'Unknown creator';

  @override
  String creditsItemLabel(String creator, String source, String license) {
    return '$creator, $source, licence $license';
  }

  @override
  String get creditsLoadMore => 'Load more';

  @override
  String get creditsLoading => 'Loading credits';

  @override
  String aboutVersion(String version) {
    return 'Version $version';
  }

  @override
  String get aboutPurchasesPretend =>
      'Purchases in Simian are pretend: nothing is charged and nothing is shipped.';

  @override
  String get aboutTipsReal => 'Tips are real payments and unlock nothing.';

  @override
  String get aboutSupportHeading => 'Support Simian';

  @override
  String get aboutSupportBody =>
      'If you enjoy Simian, you can leave an optional tip.';

  @override
  String get aboutContactHeading => 'Contact';

  @override
  String aboutContactLabel(String email) {
    return 'Email $email';
  }

  @override
  String get settingsLanguage => 'Language';

  @override
  String get settingsCurrency => 'Currency';

  @override
  String get useDeviceSetting => 'Use device setting';

  @override
  String get languageNameEn => 'English';

  @override
  String get languageNameEs => 'Español';

  @override
  String get currencyNameEur => 'Euro (EUR)';

  @override
  String get currencyNameUsd => 'US dollar (USD)';

  @override
  String get currencyNameGbp => 'Pound sterling (GBP)';

  @override
  String get settingsSaveFailed => 'Could not save your choice. Try again.';

  @override
  String get searchHint => 'Search products';

  @override
  String get searchTitle => 'Search';

  @override
  String get searchRecentHeading => 'Recent searches';

  @override
  String get searchClearRecent => 'Clear recent searches';

  @override
  String searchRecentTapLabel(String query) {
    return 'Search again for $query';
  }

  @override
  String get filterButton => 'Filter';

  @override
  String filterButtonCount(int count) {
    return 'Filter ($count)';
  }

  @override
  String sortButton(String sort) {
    return 'Sort: $sort';
  }

  @override
  String get sortTitle => 'Sort by';

  @override
  String get sortNewest => 'Newest';

  @override
  String get sortPriceAsc => 'Price: low to high';

  @override
  String get sortPriceDesc => 'Price: high to low';

  @override
  String get sortRating => 'Rating';

  @override
  String get filterSheetTitle => 'Filters';

  @override
  String get filterCategoryHeading => 'Category';

  @override
  String get filterAllCategories => 'All categories';

  @override
  String filterPriceHeading(String currency) {
    return 'Price ($currency)';
  }

  @override
  String get filterPriceMin => 'Min';

  @override
  String get filterPriceMax => 'Max';

  @override
  String get filterRatingHeading => 'Rating';

  @override
  String get filterRatingAny => 'Any';

  @override
  String get filterRating3 => '3★ & up';

  @override
  String get filterRating4 => '4★ & up';

  @override
  String get filterShowResults => 'Show results';

  @override
  String filterShowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count results',
      one: '1 result',
    );
    return 'Show $_temp0';
  }

  @override
  String filterShowCountMore(int count) {
    return 'Show $count+ results';
  }

  @override
  String get filterClearAll => 'Clear all';

  @override
  String get filterActiveLabel => 'Active filters';

  @override
  String filterChipRemove(String filter) {
    return 'Remove filter $filter';
  }

  @override
  String filterChipPriceRange(String min, String max) {
    return '$min – $max';
  }

  @override
  String filterChipPriceFrom(String min) {
    return 'From $min';
  }

  @override
  String filterChipPriceUpTo(String max) {
    return 'Up to $max';
  }

  @override
  String searchResultsTitle(String query) {
    return 'Results for “$query”';
  }

  @override
  String get accountReasonBasket => 'Create a free account to fill your basket';

  @override
  String get accountReasonWishlist =>
      'Create a free account to save favourites';

  @override
  String get accountReasonReview => 'Create a free account to write a review';

  @override
  String get accountReasonAddress => 'Create a free account to save an address';

  @override
  String get accountReasonCheckout =>
      'Create a free account to place a pretend order';

  @override
  String get accountReasonNotifications =>
      'Create a free account to get delivery updates';

  @override
  String get accountReasonOrders => 'Create a free account to see your orders';

  @override
  String get accountSheetFooter =>
      'New here or coming back? It\'s the same step.';

  @override
  String get accountSheetUnavailable => 'Sign-in isn\'t available right now.';

  @override
  String get accountSheetClose => 'Close';

  @override
  String get signInProviderApple => 'Apple';

  @override
  String get signInProviderGoogle => 'Google';

  @override
  String get signInProviderFacebook => 'Facebook';

  @override
  String signInContinueWith(String provider) {
    return 'Continue with $provider';
  }

  @override
  String signInFailed(String provider) {
    return 'Couldn\'t sign in with $provider. Try again or pick another option.';
  }
}

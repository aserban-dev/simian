import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_es.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('es'),
  ];

  /// App name shown by the operating system task switcher.
  ///
  /// In en, this message translates to:
  /// **'Simian'**
  String get appTitle;

  /// Navigation tab for browsing the catalogue.
  ///
  /// In en, this message translates to:
  /// **'Shop'**
  String get tabShop;

  /// Navigation tab for the shopping basket.
  ///
  /// In en, this message translates to:
  /// **'Basket'**
  String get tabBasket;

  /// Navigation tab for past and current orders.
  ///
  /// In en, this message translates to:
  /// **'Orders'**
  String get tabOrders;

  /// Navigation tab for the profile and settings.
  ///
  /// In en, this message translates to:
  /// **'Profile'**
  String get tabProfile;

  /// Screen reader label of the Simian logo (a monkey peeking over a shopping basket).
  ///
  /// In en, this message translates to:
  /// **'Simian logo'**
  String get logoLabel;

  /// Persistent strip shown while the backend cannot be reached (FR-41).
  ///
  /// In en, this message translates to:
  /// **'You\'re offline. Showing what we saved earlier.'**
  String get offlineBanner;

  /// Button that repeats a failed request.
  ///
  /// In en, this message translates to:
  /// **'Retry'**
  String get retry;

  /// No internet connection on the device.
  ///
  /// In en, this message translates to:
  /// **'You\'re offline. Check your connection and try again.'**
  String get errorOffline;

  /// The Simian server did not answer (timeout or down).
  ///
  /// In en, this message translates to:
  /// **'Can\'t reach Simian right now. Try again in a moment.'**
  String get errorUnreachable;

  /// The server answered with an internal or unavailable error.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong on our side. Try again in a moment.'**
  String get errorBackend;

  /// The App Store or Google Play purchase failed.
  ///
  /// In en, this message translates to:
  /// **'The store couldn\'t complete the purchase. Nothing was charged. Try again.'**
  String get errorStorePurchaseFailed;

  /// The session is no longer valid.
  ///
  /// In en, this message translates to:
  /// **'You\'ve been signed out. Sign in again to continue.'**
  String get errorUnauthenticated;

  /// The requested item does not exist.
  ///
  /// In en, this message translates to:
  /// **'We couldn\'t find that. It may have been removed. Try again or go back to the shop.'**
  String get errorNotFound;

  /// The server rejected the submitted details.
  ///
  /// In en, this message translates to:
  /// **'Some details don\'t look right. Check them and try again.'**
  String get errorValidationFailed;

  /// Prices changed before the order was placed.
  ///
  /// In en, this message translates to:
  /// **'Some prices changed since you added them. Check the new total and place your order again.'**
  String get errorPriceChanged;

  /// The pretend payment card was declined.
  ///
  /// In en, this message translates to:
  /// **'That play card was declined. Pick another play card.'**
  String get errorCardDeclined;

  /// The delivery address could not be located.
  ///
  /// In en, this message translates to:
  /// **'We couldn\'t find that address. Check it and try again.'**
  String get errorGeocodeNoMatch;

  /// Too many requests in a short time.
  ///
  /// In en, this message translates to:
  /// **'Whoa, that was fast! Give it a second and try again.'**
  String get errorRateLimited;

  /// The app or device integrity check failed.
  ///
  /// In en, this message translates to:
  /// **'This device couldn\'t be verified. Update the app and try again.'**
  String get errorIntegrityRequired;

  /// Any error the app does not recognise.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong. Try again.'**
  String get errorGeneric;

  /// Screen reader label of the icon on an error panel.
  ///
  /// In en, this message translates to:
  /// **'Error'**
  String get errorIconLabel;

  /// Button on an error panel that opens the Shop home screen.
  ///
  /// In en, this message translates to:
  /// **'Go to Home'**
  String get goHome;

  /// Empty state of the basket for a guest.
  ///
  /// In en, this message translates to:
  /// **'Make an account to start filling a basket'**
  String get emptyGuestBasketMessage;

  /// Empty state of an empty basket.
  ///
  /// In en, this message translates to:
  /// **'Your basket\'s feeling lonely'**
  String get emptyBasketMessage;

  /// Empty state of the orders tab for a guest.
  ///
  /// In en, this message translates to:
  /// **'Your pretend parcels will show up here'**
  String get emptyGuestOrdersMessage;

  /// Empty state when the user has no orders.
  ///
  /// In en, this message translates to:
  /// **'No orders yet'**
  String get emptyOrdersMessage;

  /// Empty state of an empty wishlist.
  ///
  /// In en, this message translates to:
  /// **'Nothing saved yet'**
  String get emptyWishlistMessage;

  /// Empty state when a search has no results.
  ///
  /// In en, this message translates to:
  /// **'Nothing matched that search'**
  String get emptySearchMessage;

  /// Empty state when the user has no addresses.
  ///
  /// In en, this message translates to:
  /// **'Add a delivery address'**
  String get emptyAddressesMessage;

  /// Empty-state button that starts account creation.
  ///
  /// In en, this message translates to:
  /// **'Create an account'**
  String get actionCreateAccount;

  /// Empty-state button that opens the shop.
  ///
  /// In en, this message translates to:
  /// **'Browse products'**
  String get actionBrowseProducts;

  /// Empty-state button that opens the shop.
  ///
  /// In en, this message translates to:
  /// **'Start shopping'**
  String get actionStartShopping;

  /// Empty-state button that clears the search filters.
  ///
  /// In en, this message translates to:
  /// **'Clear filters'**
  String get actionClearFilters;

  /// Empty-state button that opens the address form.
  ///
  /// In en, this message translates to:
  /// **'Add address'**
  String get actionAddAddress;

  /// Screen reader label of the mascot holding a basket.
  ///
  /// In en, this message translates to:
  /// **'Simian monkey holding an empty basket'**
  String get mascotBasketLabel;

  /// Screen reader label of the mascot in a parcel.
  ///
  /// In en, this message translates to:
  /// **'Simian monkey waving from a parcel'**
  String get mascotParcelLabel;

  /// Screen reader label of the mascot with binoculars.
  ///
  /// In en, this message translates to:
  /// **'Simian monkey looking through binoculars'**
  String get mascotBinocularsLabel;

  /// Screen reader label of the mascot with a map pin.
  ///
  /// In en, this message translates to:
  /// **'Simian monkey holding a map pin'**
  String get mascotMapPinLabel;

  /// Marker at the end of a product listing when no more pages exist.
  ///
  /// In en, this message translates to:
  /// **'That\'s everything'**
  String get listingEnd;

  /// Placeholder in the detail pane of the tablet listing until a product is tapped.
  ///
  /// In en, this message translates to:
  /// **'Select a product to see its details'**
  String get selectProductHint;

  /// Shown instead of a rating when a product has no ratings.
  ///
  /// In en, this message translates to:
  /// **'No ratings yet'**
  String get noRatingsYet;

  /// Compact rating next to a star: average out of 5 and number of ratings.
  ///
  /// In en, this message translates to:
  /// **'{average} ({count})'**
  String ratingShort(String average, int count);

  /// Screen reader text for a product rating.
  ///
  /// In en, this message translates to:
  /// **'Rated {average} out of 5 from {count, plural, =1{1 rating} other{{count} ratings}}'**
  String ratingLabel(String average, int count);

  /// Badge with the discount percentage of a product.
  ///
  /// In en, this message translates to:
  /// **'-{percent}%'**
  String discountBadge(int percent);

  /// Screen reader text for the discount percentage.
  ///
  /// In en, this message translates to:
  /// **'{percent}% off'**
  String discountLabel(int percent);

  /// Screen reader text for the current price.
  ///
  /// In en, this message translates to:
  /// **'Price {price}'**
  String priceLabel(String price);

  /// Screen reader text for the struck-through original price.
  ///
  /// In en, this message translates to:
  /// **'Was {price}'**
  String originalPriceLabel(String price);

  /// Position of the visible image in the product image carousel.
  ///
  /// In en, this message translates to:
  /// **'{current} of {total}'**
  String carouselPosition(int current, int total);

  /// Title of the Profile screen (settings list).
  ///
  /// In en, this message translates to:
  /// **'Profile'**
  String get profileTitle;

  /// No description provided for @photoCreditsTitle.
  ///
  /// In en, this message translates to:
  /// **'Photo credits'**
  String get photoCreditsTitle;

  /// No description provided for @privacyPolicyTitle.
  ///
  /// In en, this message translates to:
  /// **'Privacy policy'**
  String get privacyPolicyTitle;

  /// No description provided for @aboutTitle.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get aboutTitle;

  /// Screen reader hint on rows that open an external link.
  ///
  /// In en, this message translates to:
  /// **'Opens in your browser'**
  String get openLinkHint;

  /// No description provided for @linkOpenFailed.
  ///
  /// In en, this message translates to:
  /// **'Couldn\'t open the link'**
  String get linkOpenFailed;

  /// No description provided for @creditsSourcesHeading.
  ///
  /// In en, this message translates to:
  /// **'Image sources'**
  String get creditsSourcesHeading;

  /// No description provided for @creditsPhotosHeading.
  ///
  /// In en, this message translates to:
  /// **'Photos'**
  String get creditsPhotosHeading;

  /// No description provided for @creditsSourceLicense.
  ///
  /// In en, this message translates to:
  /// **'Licence: {license}'**
  String creditsSourceLicense(String license);

  /// No description provided for @creditsProvenance.
  ///
  /// In en, this message translates to:
  /// **'{source} · {license}'**
  String creditsProvenance(String source, String license);

  /// No description provided for @creditsUnknownCreator.
  ///
  /// In en, this message translates to:
  /// **'Unknown creator'**
  String get creditsUnknownCreator;

  /// Screen reader label of one credited photo.
  ///
  /// In en, this message translates to:
  /// **'{creator}, {source}, licence {license}'**
  String creditsItemLabel(String creator, String source, String license);

  /// No description provided for @creditsLoadMore.
  ///
  /// In en, this message translates to:
  /// **'Load more'**
  String get creditsLoadMore;

  /// No description provided for @creditsLoading.
  ///
  /// In en, this message translates to:
  /// **'Loading credits'**
  String get creditsLoading;

  /// No description provided for @aboutVersion.
  ///
  /// In en, this message translates to:
  /// **'Version {version}'**
  String aboutVersion(String version);

  /// No description provided for @aboutPurchasesPretend.
  ///
  /// In en, this message translates to:
  /// **'Purchases in Simian are pretend: nothing is charged and nothing is shipped.'**
  String get aboutPurchasesPretend;

  /// No description provided for @aboutTipsReal.
  ///
  /// In en, this message translates to:
  /// **'Tips are real payments and unlock nothing.'**
  String get aboutTipsReal;

  /// No description provided for @aboutSupportHeading.
  ///
  /// In en, this message translates to:
  /// **'Support Simian'**
  String get aboutSupportHeading;

  /// No description provided for @aboutSupportBody.
  ///
  /// In en, this message translates to:
  /// **'If you enjoy Simian, you can leave an optional tip.'**
  String get aboutSupportBody;

  /// No description provided for @aboutContactHeading.
  ///
  /// In en, this message translates to:
  /// **'Contact'**
  String get aboutContactHeading;

  /// No description provided for @aboutContactLabel.
  ///
  /// In en, this message translates to:
  /// **'Email {email}'**
  String aboutContactLabel(String email);

  /// Settings row and picker title for the app language.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get settingsLanguage;

  /// Settings row and picker title for the price currency.
  ///
  /// In en, this message translates to:
  /// **'Currency'**
  String get settingsCurrency;

  /// Picker option that clears the choice and follows the device.
  ///
  /// In en, this message translates to:
  /// **'Use device setting'**
  String get useDeviceSetting;

  /// The English language, written in English.
  ///
  /// In en, this message translates to:
  /// **'English'**
  String get languageNameEn;

  /// The Spanish language, written in Spanish.
  ///
  /// In en, this message translates to:
  /// **'Español'**
  String get languageNameEs;

  /// Name of the euro in the currency picker.
  ///
  /// In en, this message translates to:
  /// **'Euro (EUR)'**
  String get currencyNameEur;

  /// Name of the US dollar in the currency picker.
  ///
  /// In en, this message translates to:
  /// **'US dollar (USD)'**
  String get currencyNameUsd;

  /// Name of the pound sterling in the currency picker.
  ///
  /// In en, this message translates to:
  /// **'Pound sterling (GBP)'**
  String get currencyNameGbp;

  /// Shown in a picker when saving a setting fails.
  ///
  /// In en, this message translates to:
  /// **'Could not save your choice. Try again.'**
  String get settingsSaveFailed;

  /// Hint of the Home search field.
  ///
  /// In en, this message translates to:
  /// **'Search products'**
  String get searchHint;

  /// Title of the Search screen.
  ///
  /// In en, this message translates to:
  /// **'Search'**
  String get searchTitle;

  /// Heading of the recent queries list.
  ///
  /// In en, this message translates to:
  /// **'Recent searches'**
  String get searchRecentHeading;

  /// Button that deletes the recent queries.
  ///
  /// In en, this message translates to:
  /// **'Clear recent searches'**
  String get searchClearRecent;

  /// Semantic label of a recent query row.
  ///
  /// In en, this message translates to:
  /// **'Search again for {query}'**
  String searchRecentTapLabel(String query);

  /// Listing toolbar button that opens the filter sheet.
  ///
  /// In en, this message translates to:
  /// **'Filter'**
  String get filterButton;

  /// Filter button with the number of active filters.
  ///
  /// In en, this message translates to:
  /// **'Filter ({count})'**
  String filterButtonCount(int count);

  /// Listing toolbar button that opens the sort sheet.
  ///
  /// In en, this message translates to:
  /// **'Sort: {sort}'**
  String sortButton(String sort);

  /// Title of the sort sheet.
  ///
  /// In en, this message translates to:
  /// **'Sort by'**
  String get sortTitle;

  /// Sort option.
  ///
  /// In en, this message translates to:
  /// **'Newest'**
  String get sortNewest;

  /// Sort option.
  ///
  /// In en, this message translates to:
  /// **'Price: low to high'**
  String get sortPriceAsc;

  /// Sort option.
  ///
  /// In en, this message translates to:
  /// **'Price: high to low'**
  String get sortPriceDesc;

  /// Sort option.
  ///
  /// In en, this message translates to:
  /// **'Rating'**
  String get sortRating;

  /// Title of the filter sheet.
  ///
  /// In en, this message translates to:
  /// **'Filters'**
  String get filterSheetTitle;

  /// Filter sheet section.
  ///
  /// In en, this message translates to:
  /// **'Category'**
  String get filterCategoryHeading;

  /// Filter sheet option with no category.
  ///
  /// In en, this message translates to:
  /// **'All categories'**
  String get filterAllCategories;

  /// Filter sheet section.
  ///
  /// In en, this message translates to:
  /// **'Price ({currency})'**
  String filterPriceHeading(String currency);

  /// Minimum price field.
  ///
  /// In en, this message translates to:
  /// **'Min'**
  String get filterPriceMin;

  /// Maximum price field.
  ///
  /// In en, this message translates to:
  /// **'Max'**
  String get filterPriceMax;

  /// Filter sheet section.
  ///
  /// In en, this message translates to:
  /// **'Rating'**
  String get filterRatingHeading;

  /// Rating filter: no minimum.
  ///
  /// In en, this message translates to:
  /// **'Any'**
  String get filterRatingAny;

  /// Rating filter chip.
  ///
  /// In en, this message translates to:
  /// **'3★ & up'**
  String get filterRating3;

  /// Rating filter chip.
  ///
  /// In en, this message translates to:
  /// **'4★ & up'**
  String get filterRating4;

  /// Apply button when the count is unknown.
  ///
  /// In en, this message translates to:
  /// **'Show results'**
  String get filterShowResults;

  /// Apply button with the preview count.
  ///
  /// In en, this message translates to:
  /// **'Show {count, plural, =1{1 result} other{{count} results}}'**
  String filterShowCount(int count);

  /// Apply button when more pages exist.
  ///
  /// In en, this message translates to:
  /// **'Show {count}+ results'**
  String filterShowCountMore(int count);

  /// Clears every filter.
  ///
  /// In en, this message translates to:
  /// **'Clear all'**
  String get filterClearAll;

  /// Semantic label of the chip row.
  ///
  /// In en, this message translates to:
  /// **'Active filters'**
  String get filterActiveLabel;

  /// Tooltip of a chip's remove button.
  ///
  /// In en, this message translates to:
  /// **'Remove filter {filter}'**
  String filterChipRemove(String filter);

  /// Price chip with both bounds.
  ///
  /// In en, this message translates to:
  /// **'{min} – {max}'**
  String filterChipPriceRange(String min, String max);

  /// Price chip with a minimum only.
  ///
  /// In en, this message translates to:
  /// **'From {min}'**
  String filterChipPriceFrom(String min);

  /// Price chip with a maximum only.
  ///
  /// In en, this message translates to:
  /// **'Up to {max}'**
  String filterChipPriceUpTo(String max);

  /// Title of the results listing.
  ///
  /// In en, this message translates to:
  /// **'Results for “{query}”'**
  String searchResultsTitle(String query);

  /// Account sheet reason line: add to basket (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to fill your basket'**
  String get accountReasonBasket;

  /// Account sheet reason line: save to wishlist (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to save favourites'**
  String get accountReasonWishlist;

  /// Account sheet reason line: write or report a review (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to write a review'**
  String get accountReasonReview;

  /// Account sheet reason line: save an address (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to save an address'**
  String get accountReasonAddress;

  /// Account sheet reason line: checkout (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to place a pretend order'**
  String get accountReasonCheckout;

  /// Account sheet reason line: delivery notifications (FR-2).
  ///
  /// In en, this message translates to:
  /// **'Create a free account to get delivery updates'**
  String get accountReasonNotifications;

  /// Account sheet reason line: the guest Orders tab.
  ///
  /// In en, this message translates to:
  /// **'Create a free account to see your orders'**
  String get accountReasonOrders;

  /// Account sheet footer: sign-in and sign-up are one step.
  ///
  /// In en, this message translates to:
  /// **'New here or coming back? It\'s the same step.'**
  String get accountSheetFooter;

  /// Account sheet line when no sign-in method is available.
  ///
  /// In en, this message translates to:
  /// **'Sign-in isn\'t available right now.'**
  String get accountSheetUnavailable;

  /// Label of the account sheet's close button.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get accountSheetClose;

  /// Brand name of Sign in with Apple.
  ///
  /// In en, this message translates to:
  /// **'Apple'**
  String get signInProviderApple;

  /// Brand name of Google Sign-In.
  ///
  /// In en, this message translates to:
  /// **'Google'**
  String get signInProviderGoogle;

  /// Brand name of Facebook Login.
  ///
  /// In en, this message translates to:
  /// **'Facebook'**
  String get signInProviderFacebook;

  /// Account sheet provider button.
  ///
  /// In en, this message translates to:
  /// **'Continue with {provider}'**
  String signInContinueWith(String provider);

  /// Inline account sheet message after a provider failure (FR-4.AC-3).
  ///
  /// In en, this message translates to:
  /// **'Couldn\'t sign in with {provider}. Try again or pick another option.'**
  String signInFailed(String provider);
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'es'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'es':
      return AppLocalizationsEs();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}

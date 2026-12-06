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

  /// Shown when catalogue data could not be loaded.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong. Check your connection and try again.'**
  String get loadErrorMessage;

  /// Persistent strip shown while the backend cannot be reached (FR-41).
  ///
  /// In en, this message translates to:
  /// **'You\'re offline. Showing what we saved earlier.'**
  String get offlineBanner;

  /// Shown instead of the load error when offline and nothing is cached.
  ///
  /// In en, this message translates to:
  /// **'This needs a connection. Check your signal and try again.'**
  String get offlineNeedsConnection;

  /// Button that repeats a failed request.
  ///
  /// In en, this message translates to:
  /// **'Retry'**
  String get retry;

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

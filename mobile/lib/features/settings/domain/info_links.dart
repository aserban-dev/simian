import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:url_launcher/url_launcher.dart';

/// The privacy policy page, as listed in the stores (`store/listings`). The
/// same in every flavor (story 12-2 replaces the placeholder host).
final privacyPolicyUrl = Uri.parse('https://simian.example/privacy.html');

/// The support contact, as listed in the stores.
const supportEmail = 'support@simian.example';

/// Opens [Uri] outside the app and says whether it worked. Tests override it
/// so nothing is launched (T-3).
typedef LinkLauncher = Future<bool> Function(Uri uri);

final externalLinkLauncherProvider = Provider<LinkLauncher>(
  (ref) =>
      (uri) => launchUrl(uri, mode: LaunchMode.externalApplication),
);

/// The installed app version, for example `0.1.0`. Tests override it.
final appVersionProvider = FutureProvider<String>(
  (ref) async => (await PackageInfo.fromPlatform()).version,
);

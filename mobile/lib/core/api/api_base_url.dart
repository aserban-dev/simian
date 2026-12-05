import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../config/app_config.dart';

/// Base URL the generated API client (story 1.3) is pointed at.
final apiBaseUrlProvider = Provider<Uri>(
  (ref) => ref.watch(appConfigProvider).apiBaseUrl,
);

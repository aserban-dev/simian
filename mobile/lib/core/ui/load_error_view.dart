import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../connectivity/connectivity.dart';
import '../l10n/app_localizations.dart';
import 'theme/simian_tokens.dart';

/// A failed load: a message (that it needs a connection while offline,
/// FR-41.AC-2) and a Retry button that calls [onRetry].
class LoadErrorView extends ConsumerWidget {
  const LoadErrorView({super.key, required this.onRetry});

  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final offline = ref.watch(connectivityProvider) == NetworkStatus.offline;
    return Padding(
      padding: const EdgeInsets.all(SimianSpacing.s5),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            offline ? l10n.offlineNeedsConnection : l10n.loadErrorMessage,
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: SimianSpacing.s4),
          FilledButton(onPressed: onRetry, child: Text(l10n.retry)),
        ],
      ),
    );
  }
}

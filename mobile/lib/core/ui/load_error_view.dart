import 'package:flutter/material.dart';

import '../l10n/app_localizations.dart';
import 'theme/simian_tokens.dart';

/// A failed load: a message and a Retry button that calls [onRetry].
class LoadErrorView extends StatelessWidget {
  const LoadErrorView({super.key, required this.onRetry});

  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Padding(
      padding: const EdgeInsets.all(SimianSpacing.s5),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(l10n.loadErrorMessage, textAlign: TextAlign.center),
          const SizedBox(height: SimianSpacing.s4),
          FilledButton(onPressed: onRetry, child: Text(l10n.retry)),
        ],
      ),
    );
  }
}

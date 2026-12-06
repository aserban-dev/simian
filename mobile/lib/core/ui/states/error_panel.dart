import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../connectivity/connectivity.dart';

import '../../errors/error_mapper.dart';
import '../../l10n/app_localizations.dart';
import '../theme/simian_theme.dart';
import '../theme/simian_tokens.dart';

/// An inline error (FR-42): an icon, what happened and what to do, a Retry
/// button and, when retrying is unlikely to help, a way back to Home.
///
/// [error] is any thrown object; it is mapped by `appErrorCodeOf`, so no
/// server text, status code or stack trace is shown. The message is a live
/// region, so screen readers announce it.
class ErrorPanel extends ConsumerWidget {
  const ErrorPanel({
    super.key,
    required this.error,
    required this.onRetry,
    this.deviceOnline,
  });

  final Object error;
  final VoidCallback onRetry;

  /// Whether the device has a connection, when known. When null, an offline
  /// status from `connectivityProvider` (story 3-6) counts as no connection.
  final bool? deviceOnline;

  /// The route "Go to Home" opens.
  static const homeRoute = '/shop';

  /// Size of the error icon above the message.
  static const iconSize = 40.0;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final offline = ref.watch(connectivityProvider) == NetworkStatus.offline;
    final code = appErrorCodeOf(
      error,
      deviceOnline: deviceOnline ?? (offline ? false : null),
    );
    final router = GoRouter.maybeOf(context);
    return Padding(
      padding: const EdgeInsets.all(SimianSpacing.s5),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            Icons.error_outline,
            size: iconSize,
            color: context.palette.danger,
            semanticLabel: l10n.errorIconLabel,
          ),
          const SizedBox(height: SimianSpacing.s3),
          Semantics(
            liveRegion: true,
            child: Text(errorMessage(l10n, code), textAlign: TextAlign.center),
          ),
          const SizedBox(height: SimianSpacing.s4),
          FilledButton(onPressed: onRetry, child: Text(l10n.retry)),
          if (!retryLikelyHelps(code) && router != null) ...[
            const SizedBox(height: SimianSpacing.s2),
            TextButton(
              onPressed: () => router.go(homeRoute),
              child: Text(l10n.goHome),
            ),
          ],
        ],
      ),
    );
  }
}

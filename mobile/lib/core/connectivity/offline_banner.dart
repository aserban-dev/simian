import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../l10n/app_localizations.dart';
import '../ui/theme/simian_theme.dart';
import '../ui/theme/simian_tokens.dart';
import 'connectivity.dart';

/// Puts a slim, non-dismissible offline strip above [child] while the
/// backend is unreachable (FR-41.AC-1, UX-DR16). It never covers content:
/// the strip takes the top safe area and [child] is laid out below it.
class OfflineBanner extends ConsumerWidget {
  const OfflineBanner({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final offline = ref.watch(connectivityProvider) == NetworkStatus.offline;
    if (!offline) return child;
    final palette = context.palette;
    return Column(
      children: [
        Material(
          key: const Key('offline-banner'),
          color: palette.offlineBanner,
          child: SafeArea(
            bottom: false,
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SimianSpacing.s4,
                vertical: SimianSpacing.s2,
              ),
              child: Row(
                children: [
                  Icon(
                    Icons.cloud_off_outlined,
                    size: 18,
                    color: palette.onOfflineBanner,
                  ),
                  const SizedBox(width: SimianSpacing.s2),
                  Expanded(
                    child: Text(
                      AppLocalizations.of(context).offlineBanner,
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: palette.onOfflineBanner,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
        Expanded(
          child: MediaQuery.removePadding(
            context: context,
            removeTop: true,
            child: child,
          ),
        ),
      ],
    );
  }
}

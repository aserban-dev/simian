import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/l10n/app_localizations.dart';
import '../domain/info_links.dart';

/// Opens [uri] externally; a failed launch, or a missing [uri], shows a
/// snackbar.
Future<void> openExternalLink(
  BuildContext context,
  WidgetRef ref,
  Uri? uri,
) async {
  final messenger = ScaffoldMessenger.of(context);
  final message = AppLocalizations.of(context).linkOpenFailed;
  var opened = false;
  if (uri != null) {
    try {
      opened = await ref.read(externalLinkLauncherProvider)(uri);
    } on Object {
      opened = false;
    }
  }
  if (!opened) messenger.showSnackBar(SnackBar(content: Text(message)));
}

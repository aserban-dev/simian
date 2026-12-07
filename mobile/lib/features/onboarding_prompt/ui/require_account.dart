import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/auth/user_session.dart';
import '../domain/gated_action.dart';
import 'account_sheet.dart';

/// Runs [run] when the user is signed in. A guest first sees the account
/// sheet for [action]; [run] is called once, on the caller's own screen,
/// only after sign-in succeeds (FR-2, FR-6). A dismiss changes nothing.
Future<void> requireAccount(
  BuildContext context,
  WidgetRef ref,
  GatedAction action,
  FutureOr<void> Function() run,
) async {
  if (ref.read(userSessionProvider) == SessionStatus.signedIn) {
    await run();
    return;
  }
  final signedIn = await showAccountSheet(context, action);
  if (!signedIn || !context.mounted) return;
  await run();
}

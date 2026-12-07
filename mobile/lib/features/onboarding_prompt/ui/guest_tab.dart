import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/auth/user_session.dart';
import '../../../core/ui/states/empty_state.dart';
import '../domain/gated_action.dart';
import 'require_account.dart';

/// A tab that needs an account (Basket, Orders): a guest sees [emptyState]
/// with "Create an account", which opens the account sheet for [action];
/// after sign-in the user stays on the tab and sees [child] (FR-44).
class GuestTabGate extends ConsumerWidget {
  const GuestTabGate({
    super.key,
    required this.emptyState,
    required this.action,
    required this.child,
  });

  final EmptyStateKind emptyState;
  final GatedAction action;
  final Widget child;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (ref.watch(userSessionProvider) == SessionStatus.signedIn) return child;
    return SafeArea(
      top: false,
      child: Center(
        child: SingleChildScrollView(
          child: EmptyState(
            kind: emptyState,
            onAction: () => requireAccount(context, ref, action, () {}),
          ),
        ),
      ),
    );
  }
}

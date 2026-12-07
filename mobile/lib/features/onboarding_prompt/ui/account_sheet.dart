import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/auth/sign_in_method.dart';
import '../../../core/auth/user_session.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../domain/gated_action.dart';

/// Opens the account sheet for [action]. Completes with `true` only after
/// `UserSession.signIn` succeeded; a dismiss or close gives `false`.
/// Only `requireAccount` calls it (a lint test checks).
Future<bool> showAccountSheet(BuildContext context, GatedAction action) async {
  Future<SignInOutcome>? lastSignIn;
  final signedIn = await showModalBottomSheet<bool>(
    context: context,
    isScrollControlled: true,
    useSafeArea: true,
    showDragHandle: true,
    constraints: const BoxConstraints(maxWidth: 560),
    builder: (_) => AccountSheet(
      action: action,
      onSignInStarted: (signIn) => lastSignIn = signIn,
    ),
  );
  if (signedIn == true) return true;
  // A drag down closes the sheet without asking its PopScope, so a sign-in
  // may still be running: its outcome decides, and a success still runs the
  // pending action (FR-6). After a cancel or failure this is `false`.
  final pending = lastSignIn;
  return pending != null && await pending == SignInOutcome.success;
}

/// The action's reason line for the account sheet (UX microcopy).
String accountReason(AppLocalizations l10n, GatedAction action) =>
    switch (action) {
      GatedAction.addToBasket => l10n.accountReasonBasket,
      GatedAction.saveToWishlist => l10n.accountReasonWishlist,
      GatedAction.writeReview => l10n.accountReasonReview,
      GatedAction.saveAddress => l10n.accountReasonAddress,
      GatedAction.checkout => l10n.accountReasonCheckout,
      GatedAction.enableNotifications => l10n.accountReasonNotifications,
      GatedAction.seeOrders => l10n.accountReasonOrders,
    };

/// The provider's brand name.
String signInProviderName(AppLocalizations l10n, SignInMethod method) =>
    switch (method) {
      SignInMethod.apple => l10n.signInProviderApple,
      SignInMethod.google => l10n.signInProviderGoogle,
      SignInMethod.facebook => l10n.signInProviderFacebook,
    };

/// The reason line, the enabled providers (or the unavailable line), an
/// inline failure message and the footer (FR-2, FR-3, FR-4).
class AccountSheet extends ConsumerStatefulWidget {
  const AccountSheet({super.key, required this.action, this.onSignInStarted});

  final GatedAction action;

  /// Called with each sign-in as it starts, so the opener can still use its
  /// outcome when the sheet is closed while it runs.
  final void Function(Future<SignInOutcome> signIn)? onSignInStarted;

  @override
  ConsumerState<AccountSheet> createState() => _AccountSheetState();
}

class _AccountSheetState extends ConsumerState<AccountSheet> {
  SignInMethod? _busy;
  SignInMethod? _failed;

  Future<void> _signIn(SignInMethod method) async {
    if (_busy != null) return;
    setState(() {
      _busy = method;
      _failed = null;
    });
    final signIn = ref.read(userSessionProvider.notifier).signIn(method);
    widget.onSignInStarted?.call(signIn);
    final outcome = await signIn;
    if (!mounted) return;
    if (outcome == SignInOutcome.success) {
      context.pop(true);
      return;
    }
    setState(() {
      _busy = null;
      // A user cancel shows nothing (FR-4.AC-3).
      _failed = outcome == SignInOutcome.failed ? method : null;
    });
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final methods = ref.watch(availableSignInMethodsProvider);
    final failed = _failed;
    // No dismiss while a sign-in runs: a success after a dismiss would drop
    // the pending action (FR-6).
    return PopScope(
      canPop: _busy == null,
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(
          SimianSpacing.s5,
          0,
          SimianSpacing.s5,
          SimianSpacing.s5,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Align(
              alignment: AlignmentDirectional.centerEnd,
              child: IconButton(
                icon: const Icon(Icons.close),
                tooltip: l10n.accountSheetClose,
                onPressed: _busy == null ? () => context.pop(false) : null,
              ),
            ),
            Semantics(
              header: true,
              child: Text(
                accountReason(l10n, widget.action),
                textAlign: TextAlign.center,
                style: theme.textTheme.titleLarge,
              ),
            ),
            const SizedBox(height: SimianSpacing.s5),
            if (failed != null) ...[
              Semantics(
                liveRegion: true,
                child: Row(
                  children: [
                    ExcludeSemantics(
                      child: Icon(
                        Icons.error_outline,
                        color: context.palette.danger,
                      ),
                    ),
                    const SizedBox(width: SimianSpacing.s2),
                    Expanded(
                      child: Text(
                        l10n.signInFailed(signInProviderName(l10n, failed)),
                        style: theme.textTheme.bodyMedium?.copyWith(
                          color: context.palette.danger,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: SimianSpacing.s4),
            ],
            if (methods.isEmpty)
              Text(
                l10n.accountSheetUnavailable,
                textAlign: TextAlign.center,
                style: theme.textTheme.bodyLarge,
              )
            else
              for (final m in methods) ...[
                FilledButton(
                  key: ValueKey('sign-in-${m.name}'),
                  onPressed: _busy == null ? () => _signIn(m) : null,
                  child: Text(
                    l10n.signInContinueWith(signInProviderName(l10n, m)),
                  ),
                ),
                const SizedBox(height: SimianSpacing.s3),
              ],
            const SizedBox(height: SimianSpacing.s4),
            Text(
              l10n.accountSheetFooter,
              textAlign: TextAlign.center,
              style: theme.textTheme.bodyMedium,
            ),
          ],
        ),
      ),
    );
  }
}

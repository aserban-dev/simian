import 'package:flutter/material.dart';

import '../../l10n/app_localizations.dart';
import '../theme/simian_tokens.dart';
import 'mascot.dart';

/// The seven empty states of spec §13 (FR-43).
enum EmptyStateKind {
  guestBasket(MascotPose.basket),
  emptyBasket(MascotPose.basket),
  guestOrders(MascotPose.parcel),
  noOrders(MascotPose.parcel),
  emptyWishlist(MascotPose.basket),
  noSearchResults(MascotPose.binoculars),
  noAddresses(MascotPose.mapPin);

  const EmptyStateKind(this.pose);

  /// The mascot pose shown with this state.
  final MascotPose pose;

  /// The friendly line.
  String message(AppLocalizations l10n) => switch (this) {
    guestBasket => l10n.emptyGuestBasketMessage,
    emptyBasket => l10n.emptyBasketMessage,
    guestOrders => l10n.emptyGuestOrdersMessage,
    noOrders => l10n.emptyOrdersMessage,
    emptyWishlist => l10n.emptyWishlistMessage,
    noSearchResults => l10n.emptySearchMessage,
    noAddresses => l10n.emptyAddressesMessage,
  };

  /// The label of the one action button.
  String actionLabel(AppLocalizations l10n) => switch (this) {
    guestBasket || guestOrders => l10n.actionCreateAccount,
    emptyBasket || emptyWishlist => l10n.actionBrowseProducts,
    noOrders => l10n.actionStartShopping,
    noSearchResults => l10n.actionClearFilters,
    noAddresses => l10n.actionAddAddress,
  };
}

/// A mascot, one friendly line and one action (FR-43). The mascot and the line
/// form one semantics group; the button is its own node.
class EmptyState extends StatelessWidget {
  const EmptyState({super.key, required this.kind, required this.onAction});

  final EmptyStateKind kind;
  final VoidCallback onAction;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Padding(
      padding: const EdgeInsets.all(SimianSpacing.s5),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          MergeSemantics(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Mascot(pose: kind.pose),
                const SizedBox(height: SimianSpacing.s4),
                Text(
                  kind.message(l10n),
                  textAlign: TextAlign.center,
                  style: Theme.of(context).textTheme.titleLarge,
                ),
              ],
            ),
          ),
          const SizedBox(height: SimianSpacing.s5),
          FilledButton(
            onPressed: onAction,
            child: Text(kind.actionLabel(l10n)),
          ),
        ],
      ),
    );
  }
}

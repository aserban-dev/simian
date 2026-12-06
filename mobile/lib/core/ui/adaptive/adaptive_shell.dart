import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../connectivity/offline_banner.dart';
import '../../l10n/app_localizations.dart';
import '../../router/app_router.dart';
import 'adaptive_widgets.dart';
import 'breakpoints.dart';

/// Tab shell: bottom tab bar on compact and medium widths (`CupertinoTabBar`
/// on iOS and macOS, Material `NavigationBar` elsewhere), navigation rail on
/// expanded widths.
class AdaptiveShell extends StatelessWidget {
  const AdaptiveShell({super.key, required this.shell});

  final StatefulNavigationShell shell;

  void _select(int index) =>
      shell.goBranch(index, initialLocation: index == shell.currentIndex);

  @override
  Widget build(BuildContext context) {
    final tabs = [
      for (final tab in AppTab.values)
        (label: tabLabel(context, tab), icon: _tabIcons[tab]!),
    ];
    final size = MediaQuery.sizeOf(context);
    final expanded =
        windowSizeFor(size.width) == WindowSize.expanded && !isPhone(size);
    if (expanded) {
      return Scaffold(
        body: OfflineBanner(
          child: SafeArea(
            top: false,
            bottom: false,
            child: Row(
              children: [
                // The rail has no app bar above it: keep it below the status
                // bar and clear of the home indicator.
                SafeArea(
                  child: LayoutBuilder(
                    builder: (context, constraints) => SingleChildScrollView(
                      child: ConstrainedBox(
                        constraints: BoxConstraints(
                          minHeight: constraints.maxHeight,
                        ),
                        child: IntrinsicHeight(
                          child: NavigationRail(
                            selectedIndex: shell.currentIndex,
                            onDestinationSelected: _select,
                            labelType: NavigationRailLabelType.all,
                            destinations: [
                              for (final t in tabs)
                                NavigationRailDestination(
                                  icon: Icon(t.icon),
                                  label: Text(t.label),
                                ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
                Expanded(child: shell),
              ],
            ),
          ),
        ),
      );
    }
    if (usesCupertino(context)) {
      return Scaffold(
        body: OfflineBanner(child: shell),
        bottomNavigationBar: CupertinoTabBar(
          currentIndex: shell.currentIndex,
          onTap: _select,
          activeColor: Theme.of(context).colorScheme.primary,
          inactiveColor: Theme.of(context).colorScheme.onSurfaceVariant,
          backgroundColor: Theme.of(context).colorScheme.surface,
          items: [
            for (final t in tabs)
              BottomNavigationBarItem(icon: Icon(t.icon), label: t.label),
          ],
        ),
      );
    }
    return Scaffold(
      body: OfflineBanner(child: shell),
      bottomNavigationBar: NavigationBar(
        selectedIndex: shell.currentIndex,
        onDestinationSelected: _select,
        destinations: [
          for (final t in tabs)
            NavigationDestination(icon: Icon(t.icon), label: t.label),
        ],
      ),
    );
  }
}

const _tabIcons = {
  AppTab.shop: Icons.storefront_outlined,
  AppTab.basket: Icons.shopping_basket_outlined,
  AppTab.orders: Icons.receipt_long_outlined,
  AppTab.profile: Icons.person_outline,
};

String tabLabel(BuildContext context, AppTab tab) {
  final l10n = AppLocalizations.of(context);
  return switch (tab) {
    AppTab.shop => l10n.tabShop,
    AppTab.basket => l10n.tabBasket,
    AppTab.orders => l10n.tabOrders,
    AppTab.profile => l10n.tabProfile,
  };
}

/// Body of a tab until its feature screens land (story 1.6 and later).
class PlaceholderTab extends StatelessWidget {
  const PlaceholderTab({super.key, required this.tab});

  final AppTab tab;

  @override
  Widget build(BuildContext context) => Center(
    child: Text(
      tabLabel(context, tab),
      style: Theme.of(context).textTheme.headlineSmall,
    ),
  );
}

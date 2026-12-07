import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../features/catalogue/ui/home_screen.dart';
import '../../features/catalogue/ui/listing_screen.dart';
import '../../features/catalogue/ui/subcategory_screen.dart';
import '../../features/onboarding_prompt/domain/gated_action.dart';
import '../../features/onboarding_prompt/ui/guest_tab.dart';
import '../../features/settings/ui/settings_screen.dart';
import '../../features/product/ui/product_detail_screen.dart';
import '../../features/search/ui/search_screen.dart';
import '../../features/settings/ui/about_screen.dart';
import '../../features/settings/ui/credits_screen.dart';
import '../../features/settings/ui/profile_screen.dart';
import '../ui/adaptive/adaptive_shell.dart';
import '../ui/states/empty_state.dart';

/// The four top-level tabs, in display order.
enum AppTab {
  shop('/shop'),
  basket('/basket'),
  orders('/orders'),
  profile('/profile');

  const AppTab(this.path);

  final String path;
}

GoRouter buildRouter() => GoRouter(
  initialLocation: AppTab.shop.path,
  routes: [
    StatefulShellRoute.indexedStack(
      builder: (context, state, shell) => AdaptiveShell(shell: shell),
      branches: [
        for (final tab in AppTab.values)
          StatefulShellBranch(
            routes: [
              if (tab == AppTab.shop)
                _shopRoute
              else if (tab == AppTab.profile)
                _profileRoute
              else
                GoRoute(
                  path: tab.path,
                  builder: (context, state) => _guestGate(tab),
                ),
            ],
          ),
      ],
    ),
  ],
);

/// Shop: `/shop` (category grid), `/shop/category/:id` (subcategories),
/// `/shop/listing/:id` (products), `/shop/search`, `/shop/results?q=` and `/shop/product/:id` (detail).
final _shopRoute = GoRoute(
  path: AppTab.shop.path,
  builder: (context, state) => const HomeScreen(),
  routes: [
    GoRoute(
      path: 'category/:id',
      builder: (context, state) =>
          SubcategoryScreen(categoryId: state.pathParameters['id']!),
    ),
    GoRoute(
      path: 'listing/:id',
      builder: (context, state) => ListingScreen(
        categoryId: state.pathParameters['id']!,
        detailBuilder: (id) => ProductDetailView(productId: id),
      ),
    ),
    GoRoute(path: 'search', builder: (context, state) => const SearchScreen()),
    GoRoute(
      path: 'results',
      builder: (context, state) => ListingScreen(
        q: _blankToNull(state.uri.queryParameters['q']),
        detailBuilder: (id) => ProductDetailView(productId: id),
      ),
    ),
    GoRoute(
      path: 'product/:id',
      builder: (context, state) =>
          ProductDetailScreen(productId: state.pathParameters['id']!),
    ),
  ],
);

/// Profile: `/profile` (settings list), `/profile/language` and
/// `/profile/currency` (pickers), `/profile/credits` and `/profile/about`.
/// The privacy policy opens in the external browser.
final _profileRoute = GoRoute(
  path: AppTab.profile.path,
  builder: (context, state) => const ProfileScreen(),
  routes: [
    GoRoute(
      path: 'language',
      builder: (context, state) => const LanguagePickerScreen(),
    ),
    GoRoute(
      path: 'currency',
      builder: (context, state) => const CurrencyPickerScreen(),
    ),
    GoRoute(
      path: 'credits',
      builder: (context, state) => const CreditsScreen(),
    ),
    GoRoute(path: 'about', builder: (context, state) => const AboutScreen()),
  ],
);

/// Basket and Orders need an account: guests see the FR-44 empty state, and
/// a signed-in user the tab body (still a placeholder until epics 5 and 6).
Widget _guestGate(AppTab tab) => switch (tab) {
  AppTab.orders => GuestTabGate(
    emptyState: EmptyStateKind.guestOrders,
    action: GatedAction.seeOrders,
    child: PlaceholderTab(tab: tab),
  ),
  AppTab.basket => GuestTabGate(
    emptyState: EmptyStateKind.guestBasket,
    action: GatedAction.addToBasket,
    child: PlaceholderTab(tab: tab),
  ),
  _ => PlaceholderTab(tab: tab),
};

final routerProvider = Provider<GoRouter>((ref) {
  final router = buildRouter();
  ref.onDispose(router.dispose);
  return router;
});

/// A blank `q` (`/shop/results?q=`) means no search text.
String? _blankToNull(String? q) {
  final t = q?.trim();
  return t == null || t.isEmpty ? null : t;
}

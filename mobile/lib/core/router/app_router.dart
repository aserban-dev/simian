import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../features/catalogue/ui/home_screen.dart';
import '../../features/catalogue/ui/listing_screen.dart';
import '../../features/catalogue/ui/subcategory_screen.dart';
import '../../features/product/ui/product_detail_screen.dart';
import '../ui/adaptive/adaptive_shell.dart';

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
              else
                GoRoute(
                  path: tab.path,
                  builder: (context, state) => PlaceholderTab(tab: tab),
                ),
            ],
          ),
      ],
    ),
  ],
);

/// Shop: `/shop` (category grid), `/shop/category/:id` (subcategories),
/// `/shop/listing/:id` (products) and `/shop/product/:id` (detail).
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
    GoRoute(
      path: 'product/:id',
      builder: (context, state) =>
          ProductDetailScreen(productId: state.pathParameters['id']!),
    ),
  ],
);

final routerProvider = Provider<GoRouter>((ref) {
  final router = buildRouter();
  ref.onDispose(router.dispose);
  return router;
});

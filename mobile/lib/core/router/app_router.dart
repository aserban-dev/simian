import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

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

final routerProvider = Provider<GoRouter>((ref) {
  final router = buildRouter();
  ref.onDispose(router.dispose);
  return router;
});

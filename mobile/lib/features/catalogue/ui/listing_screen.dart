import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/load_error_view.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/catalogue_repository.dart';
import 'product_card.dart';

/// Number of skeleton cards after the loaded products while more may come.
const _skeletonCount = 4;

/// The products of the category or subcategory [categoryId], loaded page by
/// page as the user scrolls.
class ListingScreen extends ConsumerWidget {
  const ListingScreen({super.key, required this.categoryId});

  final String categoryId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final lang = apiLangFor(Localizations.localeOf(context));
    final key = (categoryId: categoryId, lang: lang);
    final state = ref.watch(listingControllerProvider(key));
    final controller = ref.read(listingControllerProvider(key).notifier);
    final categories = ref.watch(categoriesProvider(lang)).valueOrNull;
    final title = categories == null
        ? null
        : categoryName(categories, categoryId);
    final more = !state.isDone && state.error == null;
    final items = state.items;
    return Scaffold(
      appBar: AppBar(title: title == null ? null : Text(title)),
      body: RefreshIndicator(
        onRefresh: controller.refresh,
        child: CustomScrollView(
          physics: const AlwaysScrollableScrollPhysics(),
          slivers: [
            SliverPadding(
              padding: const EdgeInsets.all(SimianSpacing.s4),
              sliver: SliverGrid.builder(
                gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                  maxCrossAxisExtent: 220,
                  mainAxisSpacing: SimianSpacing.s3,
                  crossAxisSpacing: SimianSpacing.s3,
                  childAspectRatio: 0.56,
                ),
                itemCount: items.length + (more ? _skeletonCount : 0),
                itemBuilder: (context, i) {
                  if (i < items.length) {
                    final p = items[i];
                    return ProductCard(
                      key: ValueKey(p.id),
                      product: p,
                      onTap: () => context.push('/shop/product/${p.id}'),
                    );
                  }
                  if (i == items.length) {
                    // The first skeleton is on screen: fetch the next page.
                    WidgetsBinding.instance.addPostFrameCallback(
                      (_) => controller.loadMore(),
                    );
                  }
                  return const ProductCardSkeleton();
                },
              ),
            ),
            if (state.error != null)
              SliverToBoxAdapter(
                child: Center(
                  child: LoadErrorView(onRetry: controller.loadMore),
                ),
              ),
            if (state.isDone)
              SliverToBoxAdapter(
                child: Padding(
                  padding: const EdgeInsets.all(SimianSpacing.s5),
                  child: Text(
                    l10n.listingEnd,
                    textAlign: TextAlign.center,
                    style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                      color: context.palette.inkSecondary,
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

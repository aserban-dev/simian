import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/adaptive/adaptive_widgets.dart';
import '../../../core/ui/states/error_panel.dart';
import '../../../core/ui/adaptive/breakpoints.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/catalogue_repository.dart';

/// The Shop tab: a grid of the top categories.
class HomeScreen extends ConsumerWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lang = apiLangFor(Localizations.localeOf(context));
    final categories = ref.watch(categoriesProvider(lang));
    return Scaffold(
      appBar: AppBar(title: Text(AppLocalizations.of(context).tabShop)),
      body: _categories(context, ref, categories, lang),
    );
  }

  Widget _searchField(BuildContext context) => TextField(
    readOnly: true,
    onTap: () => context.push('/shop/search'),
    decoration: InputDecoration(
      hintText: AppLocalizations.of(context).searchHint,
      prefixIcon: const Icon(Icons.search),
    ),
  );

  Widget _categories(
    BuildContext context,
    WidgetRef ref,
    AsyncValue<List<Category>> categories,
    String lang,
  ) {
    return categories.when(
      loading: () => _withSearch(
        context,
        const Center(child: AdaptiveProgressIndicator()),
      ),
      error: (e, _) => _withSearch(
        context,
        Center(
          child: ErrorPanel(
            error: e,
            onRetry: () => ref.invalidate(categoriesProvider(lang)),
          ),
        ),
      ),
      data: (items) => SafeArea(
        top: false,
        child: RefreshIndicator(
          // Pull to refresh fetches even a fresh cache (FR-40.AC-3); on
          // failure the tiles shown stay and the offline banner explains.
          onRefresh: () async {
            try {
              await ref
                  .read(catalogueRepositoryProvider)
                  .refreshCategories(lang: lang);
            } catch (_) {
              return;
            }
            ref.invalidate(categoriesProvider(lang));
          },
          child: CustomScrollView(
            physics: const AlwaysScrollableScrollPhysics(),
            slivers: [
              SliverPadding(
                padding: EdgeInsets.fromLTRB(
                  screenMarginFor(windowSizeOf(context)),
                  SimianSpacing.s3,
                  screenMarginFor(windowSizeOf(context)),
                  0,
                ),
                sliver: SliverToBoxAdapter(child: _searchField(context)),
              ),
              SliverPadding(
                padding: EdgeInsets.all(screenMarginFor(windowSizeOf(context))),
                sliver: SliverGrid.builder(
                  gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                    maxCrossAxisExtent: 200,
                    mainAxisSpacing: SimianSpacing.s3,
                    crossAxisSpacing: SimianSpacing.s3,
                    childAspectRatio: 0.8,
                  ),
                  itemCount: items.length,
                  itemBuilder: (context, i) {
                    final c = items[i];
                    return CategoryTile(
                      name: c.name,
                      image: c.image,
                      onTap: () => context.push(
                        c.children.isEmpty
                            ? '/shop/listing/${c.id}'
                            : '/shop/category/${c.id}',
                      ),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _withSearch(BuildContext context, Widget body) => Column(
    children: [
      Padding(
        padding: EdgeInsets.fromLTRB(
          screenMarginFor(windowSizeOf(context)),
          SimianSpacing.s3,
          screenMarginFor(windowSizeOf(context)),
          0,
        ),
        child: _searchField(context),
      ),
      Expanded(child: body),
    ],
  );
}

/// A category or subcategory: image above its name.
class CategoryTile extends StatelessWidget {
  const CategoryTile({
    super.key,
    required this.name,
    required this.image,
    required this.onTap,
  });

  final String name;
  final CdnImage? image;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => Semantics(
    container: true,
    button: true,
    label: name,
    onTap: onTap,
    excludeSemantics: true,
    child: Card(
      clipBehavior: Clip.antiAlias,
      margin: EdgeInsets.zero,
      child: InkWell(
        onTap: onTap,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: CdnImageView(image: image, size: CdnImageSize.thumbnail),
            ),
            Padding(
              padding: const EdgeInsets.all(SimianSpacing.s2),
              child: Text(
                name,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.titleSmall,
              ),
            ),
          ],
        ),
      ),
    ),
  );
}

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:simian_api/simian_api.dart' show Currency;

import '../../../core/api/simian_client.dart';
import '../../../core/currency/currency_preference.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/adaptive/breakpoints.dart';
import '../../../core/ui/states/empty_state.dart';
import '../../../core/ui/states/error_panel.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/catalogue_repository.dart';
import '../domain/listing_controller.dart';
import '../domain/listing_query.dart';
import 'filter_sheet.dart';
import 'listing_toolbar.dart';
import 'product_card.dart';

/// Number of skeleton cards after the loaded products while more may come.
const _skeletonCount = 4;

/// The products of a category or subcategory ([categoryId]) and/or a search
/// ([q]), with filters and sort, loaded page by page as the user scrolls. On a tablet wide enough, a tap shows the product
/// in a detail pane built by [detailBuilder] instead of pushing a route.
class ListingScreen extends ConsumerStatefulWidget {
  const ListingScreen({
    super.key,
    this.categoryId,
    this.q,
    required this.detailBuilder,
  });

  final String? categoryId;
  final String? q;

  /// Builds the detail pane for a product id (injected by the router, since
  /// the catalogue never imports the product feature).
  final Widget Function(String productId) detailBuilder;

  @override
  ConsumerState<ListingScreen> createState() => _ListingScreenState();
}

class _ListingScreenState extends ConsumerState<ListingScreen> {
  String? _selectedId;
  late ListingQuery _query = ListingQuery(
    q: widget.q,
    categoryId: widget.categoryId,
  );

  void _setQuery(ListingQuery query) {
    if (query == _query) return;
    setState(() {
      _query = query;
      _selectedId = null;
    });
  }

  Future<void> _openFilter(String lang) async {
    final next = await showFilterSheet(context, query: _query, lang: lang);
    if (next != null && mounted) _setQuery(next);
  }

  Future<void> _openSort() async {
    final next = await showSortSheet(context, current: _query.sort);
    if (next != null && mounted) _setQuery(_query.copyWith(sort: next));
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final lang = apiLangFor(Localizations.localeOf(context));
    // Price bounds are typed in the active currency; a query that already
    // has bounds keeps the currency they were typed in.
    final active = Currency.valueOf(ref.watch(displayCurrencyProvider).code);
    if (!_query.hasPrice && _query.currency != active) {
      _query = _query.copyWith(currency: active);
    }
    final key = (query: _query, lang: lang);
    final state = ref.watch(listingControllerProvider(key));
    final controller = ref.read(listingControllerProvider(key).notifier);
    final categories = ref.watch(categoriesProvider(lang)).valueOrNull;
    final selectedCategory = _query.categoryId == null || categories == null
        ? null
        : categoryName(categories, _query.categoryId!);
    final q = _query.q;
    final title = q != null ? l10n.searchResultsTitle(q) : selectedCategory;
    final size = MediaQuery.sizeOf(context);
    final textScale = MediaQuery.textScalerOf(context).scale(1);
    final masterDetail = usesMasterDetail(size);
    final margin = screenMarginFor(windowSizeFor(size.width));
    if (!masterDetail && _selectedId != null) {
      // Rotated out of master-detail: keep the open product on screen.
      final id = _selectedId;
      _selectedId = null;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) context.push('/shop/product/$id');
      });
    }
    // The search empty state is for a search or filters; a plain category
    // listing with no products keeps its end marker.
    final searching =
        _query !=
            ListingQuery(
              q: widget.q,
              categoryId: widget.categoryId,
              currency: _query.currency,
            ) ||
        _query.q != null;
    final noResults =
        searching && state.isDone && state.items.isEmpty && state.error == null;
    final header = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        ListingToolbar(
          query: _query,
          onFilter: () => _openFilter(lang),
          onSort: _openSort,
        ),
        ActiveFilterChips(
          query: _query,
          categoryName: selectedCategory,
          onChanged: _setQuery,
        ),
      ],
    );
    final listing = noResults
        ? SingleChildScrollView(
            child: Column(
              children: [
                header,
                EmptyState(
                  kind: EmptyStateKind.noSearchResults,
                  // With no filter to clear, go back to edit the search.
                  onAction: () => _query.activeFilterCount > 0
                      ? _setQuery(_query.clearFilters())
                      : (context.canPop() ? context.pop() : null),
                ),
              ],
            ),
          )
        : _ProductRows(
            header: header,
            state: state,
            controller: controller,
            margin: margin,
            textScale: textScale,
            masterDetail: masterDetail,
            selectedId: masterDetail ? _selectedId : null,
            onTap: (id) {
              if (masterDetail) {
                setState(() => _selectedId = id);
              } else {
                context.push('/shop/product/$id');
              }
            },
          );
    final selected = _selectedId;
    return Scaffold(
      appBar: AppBar(title: title == null ? null : Text(title)),
      body: SafeArea(
        top: false,
        child: masterDetail
            ? Row(
                children: [
                  Expanded(flex: 2, child: listing),
                  const VerticalDivider(width: 1),
                  Expanded(
                    flex: 3,
                    child: selected == null
                        ? Center(
                            child: Padding(
                              padding: EdgeInsets.all(margin),
                              child: Text(
                                l10n.selectProductHint,
                                textAlign: TextAlign.center,
                                style: Theme.of(context).textTheme.bodyLarge
                                    ?.copyWith(
                                      color: context.palette.inkSecondary,
                                    ),
                              ),
                            ),
                          )
                        : KeyedSubtree(
                            key: ValueKey(selected),
                            child: widget.detailBuilder(selected),
                          ),
                  ),
                ],
              )
            : listing,
      ),
    );
  }
}

class _ProductRows extends StatelessWidget {
  const _ProductRows({
    required this.header,
    required this.state,
    required this.controller,
    required this.margin,
    required this.textScale,
    required this.masterDetail,
    required this.selectedId,
    required this.onTap,
  });

  final Widget header;
  final ListingState state;
  final ListingController controller;
  final double margin;
  final double textScale;
  final bool masterDetail;
  final String? selectedId;
  final void Function(String id) onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final items = state.items;
    final more = !state.isDone && state.error == null;
    final total = items.length + (more ? _skeletonCount : 0);
    return LayoutBuilder(
      builder: (context, constraints) {
        // In the listing pane the columns follow the pane, not the window.
        final columns = masterDetail
            ? (textScale >= 2 ? 1 : (constraints.maxWidth >= 600 ? 3 : 2))
            : gridColumnsFor(MediaQuery.sizeOf(context), textScale: textScale);
        final rows = (total + columns - 1) ~/ columns;
        return RefreshIndicator(
          onRefresh: controller.refresh,
          child: CustomScrollView(
            physics: const AlwaysScrollableScrollPhysics(),
            slivers: [
              SliverToBoxAdapter(child: header),
              SliverPadding(
                padding: EdgeInsets.all(margin),
                sliver: SliverList.builder(
                  itemCount: rows,
                  itemBuilder: (context, r) => Padding(
                    padding: const EdgeInsets.only(bottom: gridGutter),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        for (var c = 0; c < columns; c++) ...[
                          if (c > 0) const SizedBox(width: gridGutter),
                          Expanded(
                            child: r * columns + c < total
                                ? _cell(r * columns + c)
                                : const SizedBox.shrink(),
                          ),
                        ],
                      ],
                    ),
                  ),
                ),
              ),
              if (state.error case final error?)
                SliverToBoxAdapter(
                  child: Center(
                    child: ErrorPanel(
                      error: error,
                      onRetry: controller.loadMore,
                    ),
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
        );
      },
    );
  }

  Widget _cell(int i) {
    final items = state.items;
    if (i < items.length) {
      final p = items[i];
      return ProductCard(
        key: ValueKey(p.id),
        product: p,
        selected: p.id == selectedId,
        onTap: () => onTap(p.id),
      );
    }
    if (i == items.length) {
      // The first skeleton is on screen: fetch the next page.
      WidgetsBinding.instance.addPostFrameCallback(
        (_) => controller.loadMore(),
      );
    }
    return const ProductCardSkeleton();
  }
}

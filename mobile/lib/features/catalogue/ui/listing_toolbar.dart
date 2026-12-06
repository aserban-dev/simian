import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:simian_api/simian_api.dart' show ProductSort;

import '../../../core/currency/currency.dart';
import '../../../core/currency/currency_preference.dart';
import '../../../core/currency/money_format.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../domain/listing_query.dart';

String sortLabel(AppLocalizations l10n, ProductSort sort) {
  if (sort == ProductSort.priceAsc) return l10n.sortPriceAsc;
  if (sort == ProductSort.priceDesc) return l10n.sortPriceDesc;
  if (sort == ProductSort.rating) return l10n.sortRating;
  return l10n.sortNewest;
}

const _sortOptions = [
  ProductSort.newest,
  ProductSort.priceAsc,
  ProductSort.priceDesc,
  ProductSort.rating,
];

/// Opens the sort sheet; completes with the chosen sort, or `null`.
Future<ProductSort?> showSortSheet(
  BuildContext context, {
  required ProductSort current,
}) => showModalBottomSheet<ProductSort>(
  context: context,
  useSafeArea: true,
  builder: (context) {
    final l10n = AppLocalizations.of(context);
    return SingleChildScrollView(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(SimianSpacing.s4),
            child: Semantics(
              header: true,
              child: Text(
                l10n.sortTitle,
                style: Theme.of(context).textTheme.titleLarge,
              ),
            ),
          ),
          for (final s in _sortOptions)
            Semantics(
              selected: s == current,
              inMutuallyExclusiveGroup: true,
              child: ListTile(
                title: Text(sortLabel(l10n, s)),
                selected: s == current,
                trailing: s == current ? const Icon(Icons.check) : null,
                onTap: () => context.pop(s),
              ),
            ),
        ],
      ),
    );
  },
);

/// "Filter (n)" and "Sort: …" buttons above a listing.
class ListingToolbar extends StatelessWidget {
  const ListingToolbar({
    super.key,
    required this.query,
    required this.onFilter,
    required this.onSort,
  });

  final ListingQuery query;
  final VoidCallback onFilter;
  final VoidCallback onSort;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final count = query.activeFilterCount;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: SimianSpacing.s3),
      child: Wrap(
        spacing: SimianSpacing.s2,
        children: [
          OutlinedButton.icon(
            onPressed: onFilter,
            icon: const Icon(Icons.tune),
            label: Text(
              count == 0 ? l10n.filterButton : l10n.filterButtonCount(count),
            ),
          ),
          OutlinedButton.icon(
            onPressed: onSort,
            icon: const Icon(Icons.sort),
            label: Text(l10n.sortButton(sortLabel(l10n, query.sort))),
          ),
        ],
      ),
    );
  }
}

/// One removable chip per active filter.
class ActiveFilterChips extends ConsumerWidget {
  const ActiveFilterChips({
    super.key,
    required this.query,
    required this.categoryName,
    required this.onChanged,
  });

  final ListingQuery query;

  /// The name of the selected category, once the tree has loaded.
  final String? categoryName;
  final void Function(ListingQuery query) onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toLanguageTag();
    final service = ref.watch(currencyServiceProvider);
    final currency = DisplayCurrency.parse(query.currency.name);
    String format(int minor) => currency == null
        ? '$minor'
        : formatMinorIn(minor, currency, service, locale);
    final chips = <(String, VoidCallback)>[
      if (query.categoryId != null)
        (
          categoryName ?? l10n.filterCategoryHeading,
          () => onChanged(query.copyWith(clearCategory: true)),
        ),
      if (query.hasPrice)
        (_priceLabel(l10n, format), () => onChanged(query.clearPrice())),
      if (query.rating != RatingFilter.any)
        (
          query.rating == RatingFilter.fourUp
              ? l10n.filterRating4
              : l10n.filterRating3,
          () => onChanged(query.copyWith(rating: RatingFilter.any)),
        ),
    ];
    if (chips.isEmpty) return const SizedBox.shrink();
    return Semantics(
      container: true,
      label: l10n.filterActiveLabel,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: SimianSpacing.s3),
        child: Align(
          alignment: AlignmentDirectional.centerStart,
          child: Wrap(
            spacing: SimianSpacing.s2,
            children: [
              for (final (label, onRemove) in chips)
                InputChip(
                  label: Text(label),
                  onDeleted: onRemove,
                  deleteButtonTooltipMessage: l10n.filterChipRemove(label),
                ),
            ],
          ),
        ),
      ),
    );
  }

  String _priceLabel(AppLocalizations l10n, String Function(int) format) {
    final lo = query.minPriceMinor;
    final hi = query.maxPriceMinor;
    if (lo != null && hi != null) {
      return l10n.filterChipPriceRange(format(lo), format(hi));
    }
    return lo != null
        ? l10n.filterChipPriceFrom(format(lo))
        : l10n.filterChipPriceUpTo(format(hi!));
  }
}

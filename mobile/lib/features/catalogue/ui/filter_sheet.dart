import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart' show Category;

import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/catalogue_repository.dart';
import '../domain/listing_query.dart';

/// Minor units per whole unit of a display currency (two digits for EUR,
/// USD and GBP). Not a rate: no conversion happens here.
const _minorPerUnit = 100;

/// Opens the filter sheet for [query]; completes with the applied query, or
/// `null` when dismissed.
Future<ListingQuery?> showFilterSheet(
  BuildContext context, {
  required ListingQuery query,
  required String lang,
}) => showModalBottomSheet<ListingQuery>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => FilterSheet(query: query, lang: lang),
);

/// Category tree, price fields, rating chips, "Show N results" and "Clear all".
class FilterSheet extends ConsumerStatefulWidget {
  const FilterSheet({super.key, required this.query, required this.lang});

  final ListingQuery query;
  final String lang;

  @override
  ConsumerState<FilterSheet> createState() => _FilterSheetState();
}

class _FilterSheetState extends ConsumerState<FilterSheet> {
  late ListingQuery _draft = widget.query;
  late final _min = TextEditingController(text: _units(_draft.minPriceMinor));
  late final _max = TextEditingController(text: _units(_draft.maxPriceMinor));

  static String _units(int? minor) =>
      minor == null ? '' : '${minor ~/ _minorPerUnit}';

  @override
  void dispose() {
    _min.dispose();
    _max.dispose();
    super.dispose();
  }

  void _priceChanged() {
    final lo = int.tryParse(_min.text);
    final hi = int.tryParse(_max.text);
    setState(() {
      _draft = _draft.withPrice(
        min: lo == null ? null : lo * _minorPerUnit,
        max: hi == null ? null : hi * _minorPerUnit,
      );
    });
  }

  void _clearAll() {
    _min.clear();
    _max.clear();
    setState(() => _draft = _draft.clearFilters());
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final categories =
        ref.watch(categoriesProvider(widget.lang)).valueOrNull ?? const [];
    final invalid = _draft.priceInvalid;
    final preview = invalid
        ? null
        : ref
              .watch(resultPreviewProvider((query: _draft, lang: widget.lang)))
              .valueOrNull;
    final showLabel = preview == null
        ? l10n.filterShowResults
        : preview.more
        ? l10n.filterShowCountMore(preview.count)
        : l10n.filterShowCount(preview.count);
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(SimianSpacing.s4),
            child: Row(
              children: [
                Expanded(
                  child: Semantics(
                    header: true,
                    child: Text(
                      l10n.filterSheetTitle,
                      style: theme.textTheme.titleLarge,
                    ),
                  ),
                ),
                TextButton(
                  onPressed: _clearAll,
                  child: Text(l10n.filterClearAll),
                ),
              ],
            ),
          ),
          Flexible(
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(horizontal: SimianSpacing.s4),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  _Heading(l10n.filterCategoryHeading),
                  _CategoryOption(
                    label: l10n.filterAllCategories,
                    selected: _draft.categoryId == null,
                    onTap: () => setState(
                      () => _draft = _draft.copyWith(clearCategory: true),
                    ),
                  ),
                  for (final c in categories) ..._categoryRows(c),
                  _Heading(l10n.filterPriceHeading(_draft.currency.name)),
                  Row(
                    children: [
                      Expanded(
                        child: _PriceField(
                          controller: _min,
                          label: l10n.filterPriceMin,
                          onChanged: _priceChanged,
                        ),
                      ),
                      const SizedBox(width: SimianSpacing.s3),
                      Expanded(
                        child: _PriceField(
                          controller: _max,
                          label: l10n.filterPriceMax,
                          onChanged: _priceChanged,
                        ),
                      ),
                    ],
                  ),
                  _Heading(l10n.filterRatingHeading),
                  Wrap(
                    spacing: SimianSpacing.s2,
                    children: [
                      for (final r in RatingFilter.values)
                        ChoiceChip(
                          label: Text(switch (r) {
                            RatingFilter.any => l10n.filterRatingAny,
                            RatingFilter.threeUp => l10n.filterRating3,
                            RatingFilter.fourUp => l10n.filterRating4,
                          }),
                          selected: _draft.rating == r,
                          onSelected: (_) => setState(
                            () => _draft = _draft.copyWith(rating: r),
                          ),
                        ),
                    ],
                  ),
                  const SizedBox(height: SimianSpacing.s4),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(SimianSpacing.s4),
            child: FilledButton(
              onPressed: invalid ? null : () => context.pop(_draft),
              child: Text(showLabel),
            ),
          ),
        ],
      ),
    );
  }

  Iterable<Widget> _categoryRows(Category c) sync* {
    yield _CategoryOption(
      label: c.name,
      selected: _draft.categoryId == c.id,
      onTap: () => setState(() => _draft = _draft.copyWith(categoryId: c.id)),
    );
    for (final s in c.children) {
      yield _CategoryOption(
        label: s.name,
        indent: true,
        selected: _draft.categoryId == s.id,
        onTap: () => setState(() => _draft = _draft.copyWith(categoryId: s.id)),
      );
    }
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.text);

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(
      top: SimianSpacing.s4,
      bottom: SimianSpacing.s2,
    ),
    child: Semantics(
      header: true,
      child: Text(text, style: Theme.of(context).textTheme.titleMedium),
    ),
  );
}

class _CategoryOption extends StatelessWidget {
  const _CategoryOption({
    required this.label,
    required this.selected,
    required this.onTap,
    this.indent = false,
  });

  final String label;
  final bool selected;
  final bool indent;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => Semantics(
    selected: selected,
    inMutuallyExclusiveGroup: true,
    child: ListTile(
      dense: true,
      contentPadding: EdgeInsetsDirectional.only(
        start: indent ? SimianSpacing.s5 : 0,
      ),
      title: Text(label),
      selected: selected,
      trailing: selected ? const Icon(Icons.check) : null,
      onTap: onTap,
    ),
  );
}

class _PriceField extends StatelessWidget {
  const _PriceField({
    required this.controller,
    required this.label,
    required this.onChanged,
  });

  final TextEditingController controller;
  final String label;
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context) => TextField(
    controller: controller,
    keyboardType: TextInputType.number,
    inputFormatters: [FilteringTextInputFormatter.digitsOnly],
    maxLength: 7,
    decoration: InputDecoration(labelText: label, counterText: ''),
    onChanged: (_) => onChanged(),
  );
}

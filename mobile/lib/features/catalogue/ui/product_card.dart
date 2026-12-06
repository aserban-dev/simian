import 'package:flutter/material.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import 'price_rating.dart';

/// A product in a listing: thumbnail, name, price and rating, exposed to
/// screen readers as one node with one label.
class ProductCard extends StatelessWidget {
  const ProductCard({
    super.key,
    required this.product,
    required this.onTap,
    this.selected = false,
  });

  final ProductSummary product;
  final VoidCallback onTap;

  /// Marked with a thicker outline and the selected semantics flag.
  final bool selected;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final p = product;
    final label = [
      p.name,
      PriceView.semanticsLabel(
        l10n,
        priceEurMinor: p.priceEurMinor,
        originalPriceEurMinor: p.originalPriceEurMinor,
        discountPercentage: p.discountPercentage,
      ),
      RatingView.semanticsLabel(
        l10n,
        average: p.ratingAverage,
        count: p.ratingCount,
      ),
      if (p.primaryImage != null) p.primaryImage!.altText,
    ].join('. ');
    return Semantics(
      container: true,
      button: true,
      selected: selected,
      label: label,
      onTap: onTap,
      excludeSemantics: true,
      child: _CardFrame(
        onTap: onTap,
        selected: selected,
        children: [
          AspectRatio(
            aspectRatio: 1,
            child: CdnImageView(
              image: p.primaryImage,
              size: CdnImageSize.thumbnail,
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(SimianSpacing.s2),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  p.name,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                const SizedBox(height: SimianSpacing.s1),
                PriceView(
                  priceEurMinor: p.priceEurMinor,
                  originalPriceEurMinor: p.originalPriceEurMinor,
                  discountPercentage: p.discountPercentage,
                ),
                const SizedBox(height: SimianSpacing.s1),
                RatingView(average: p.ratingAverage, count: p.ratingCount),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// A grey stand-in for a card while its page loads.
class ProductCardSkeleton extends StatelessWidget {
  const ProductCardSkeleton({super.key});

  @override
  Widget build(BuildContext context) {
    final bar = BoxDecoration(
      color: context.palette.surfaceSunken,
      borderRadius: BorderRadius.circular(SimianRadii.sm),
    );
    return ExcludeSemantics(
      child: _CardFrame(
        children: [
          AspectRatio(
            aspectRatio: 1,
            child: ColoredBox(color: context.palette.surfaceSunken),
          ),
          Padding(
            padding: const EdgeInsets.all(SimianSpacing.s2),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(height: 14, decoration: bar),
                const SizedBox(height: SimianSpacing.s2),
                FractionallySizedBox(
                  widthFactor: 0.5,
                  child: Container(height: 14, decoration: bar),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _CardFrame extends StatelessWidget {
  const _CardFrame({required this.children, this.onTap, this.selected = false});

  final List<Widget> children;
  final VoidCallback? onTap;
  final bool selected;

  @override
  Widget build(BuildContext context) => Card(
    clipBehavior: Clip.antiAlias,
    margin: EdgeInsets.zero,
    shape: selected
        ? RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SimianRadii.md),
            side: BorderSide(
              color: Theme.of(context).colorScheme.primary,
              width: 3,
            ),
          )
        : null,
    child: InkWell(
      onTap: onTap,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: children,
      ),
    ),
  );
}

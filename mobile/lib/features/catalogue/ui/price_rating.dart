import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/currency/currency_preference.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../domain/money.dart';

/// Current price, the struck original price and the discount badge.
class PriceView extends ConsumerWidget {
  const PriceView({
    super.key,
    required this.priceEurMinor,
    this.originalPriceEurMinor,
    this.discountPercentage,
  });

  final int priceEurMinor;
  final int? originalPriceEurMinor;
  final int? discountPercentage;

  /// Screen reader text for the same values.
  static String semanticsLabel(
    AppLocalizations l10n, {
    required String Function(int, String) format,
    required int priceEurMinor,
    int? originalPriceEurMinor,
    int? discountPercentage,
  }) => [
    l10n.priceLabel(format(priceEurMinor, l10n.localeName)),
    if (originalPriceEurMinor != null)
      l10n.originalPriceLabel(format(originalPriceEurMinor, l10n.localeName)),
    if (discountPercentage != null) l10n.discountLabel(discountPercentage),
  ].join(', ');

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final format = ref.watch(priceFormatterProvider);
    final l10n = AppLocalizations.of(context);
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    final original = originalPriceEurMinor;
    final discount = discountPercentage;
    return Wrap(
      spacing: SimianSpacing.s2,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        Text(
          format(priceEurMinor, l10n.localeName),
          style: textTheme.price.copyWith(
            color: discount != null ? palette.priceSale : palette.inkPrimary,
          ),
        ),
        if (original != null)
          Text(
            format(original, l10n.localeName),
            style: textTheme.bodySmall?.copyWith(
              color: palette.inkSecondary,
              decoration: TextDecoration.lineThrough,
            ),
          ),
        if (discount != null)
          Text(
            l10n.discountBadge(discount),
            style: textTheme.labelSmall?.copyWith(color: palette.priceSale),
          ),
      ],
    );
  }
}

/// A star with the average and count, or "No ratings yet" (C-7).
class RatingView extends StatelessWidget {
  const RatingView({super.key, this.average, required this.count});

  final double? average;
  final int count;

  /// Screen reader text for the same values.
  static String semanticsLabel(
    AppLocalizations l10n, {
    double? average,
    required int count,
  }) => average == null || count == 0
      ? l10n.noRatingsYet
      : l10n.ratingLabel(formatRatingAverage(average, l10n.localeName), count);

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final textTheme = Theme.of(context).textTheme;
    final average = this.average;
    if (average == null || count == 0) {
      return Text(
        l10n.noRatingsYet,
        style: textTheme.bodySmall?.copyWith(
          color: context.palette.inkSecondary,
        ),
      );
    }
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(Icons.star_rounded, size: 16, color: context.palette.ratingStar),
        const SizedBox(width: SimianSpacing.s1),
        Text(
          l10n.ratingShort(
            formatRatingAverage(average, l10n.localeName),
            count,
          ),
          style: textTheme.bodySmall,
        ),
      ],
    );
  }
}

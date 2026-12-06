import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/currency/currency_preference.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/adaptive/adaptive_widgets.dart';
import '../../../core/ui/states/error_panel.dart';
import '../../../core/ui/theme/simian_theme.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../../catalogue/domain/money.dart';
import '../data/product_repository.dart';

/// One product on its own screen: an app bar over [ProductDetailView].
class ProductDetailScreen extends ConsumerWidget {
  const ProductDetailScreen({super.key, required this.productId});

  final String productId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lang = apiLangFor(Localizations.localeOf(context));
    final detail = ref.watch(
      productDetailProvider((id: productId, lang: lang)),
    );
    return Scaffold(
      appBar: AppBar(title: Text(detail.valueOrNull?.name ?? '')),
      body: SafeArea(
        top: false,
        child: ProductDetailView(productId: productId),
      ),
    );
  }
}

/// One product: image carousel, name, price, rating and description. Has no
/// Scaffold or app bar, so it can sit in a detail pane.
class ProductDetailView extends ConsumerWidget {
  const ProductDetailView({super.key, required this.productId});

  final String productId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lang = apiLangFor(Localizations.localeOf(context));
    final key = (id: productId, lang: lang);
    final detail = ref.watch(productDetailProvider(key));
    return detail.when(
      loading: () => const Center(child: AdaptiveProgressIndicator()),
      error: (e, _) => Center(
        child: ErrorPanel(
          error: e,
          onRetry: () => ref.invalidate(productDetailProvider(key)),
        ),
      ),
      data: (p) => _ProductBody(product: p),
    );
  }
}

class _ProductBody extends ConsumerWidget {
  const _ProductBody({required this.product});

  final ProductDetail product;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final format = ref.watch(priceFormatterProvider);
    final l10n = AppLocalizations.of(context);
    final textTheme = Theme.of(context).textTheme;
    final palette = context.palette;
    final p = product;
    final locale = l10n.localeName;
    final original = p.originalPriceEurMinor;
    final discount = p.discountPercentage;
    final average = p.ratingAverage;
    return ListView(
      children: [
        ImageCarousel(images: p.images.toList()),
        Padding(
          padding: const EdgeInsets.all(SimianSpacing.s4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(p.name, style: textTheme.titleLarge),
              const SizedBox(height: SimianSpacing.s2),
              Wrap(
                spacing: SimianSpacing.s2,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  Text(
                    format(p.priceEurMinor, locale),
                    style: textTheme.price.copyWith(
                      color: discount != null
                          ? palette.priceSale
                          : palette.inkPrimary,
                    ),
                  ),
                  if (original != null)
                    Text(
                      format(original, locale),
                      semanticsLabel: l10n.originalPriceLabel(
                        format(original, locale),
                      ),
                      style: textTheme.bodyMedium?.copyWith(
                        color: palette.inkSecondary,
                        decoration: TextDecoration.lineThrough,
                      ),
                    ),
                  if (discount != null)
                    Text(
                      l10n.discountBadge(discount),
                      semanticsLabel: l10n.discountLabel(discount),
                      style: textTheme.labelLarge?.copyWith(
                        color: palette.priceSale,
                      ),
                    ),
                ],
              ),
              const SizedBox(height: SimianSpacing.s2),
              if (average == null || p.ratingCount == 0)
                Text(
                  l10n.noRatingsYet,
                  style: textTheme.bodyMedium?.copyWith(
                    color: palette.inkSecondary,
                  ),
                )
              else
                Row(
                  children: [
                    Icon(Icons.star_rounded, color: palette.ratingStar),
                    const SizedBox(width: SimianSpacing.s1),
                    Text(
                      l10n.ratingShort(
                        formatRatingAverage(average, locale),
                        p.ratingCount,
                      ),
                      semanticsLabel: l10n.ratingLabel(
                        formatRatingAverage(average, locale),
                        p.ratingCount,
                      ),
                    ),
                  ],
                ),
              const SizedBox(height: SimianSpacing.s4),
              Text(p.description, style: textTheme.bodyLarge),
            ],
          ),
        ),
      ],
    );
  }
}

/// Swipeable detail images with an "n of m" position label.
class ImageCarousel extends StatefulWidget {
  const ImageCarousel({super.key, required this.images});

  final List<CdnImage> images;

  @override
  State<ImageCarousel> createState() => _ImageCarouselState();
}

class _ImageCarouselState extends State<ImageCarousel> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final images = widget.images;
    final palette = context.palette;
    return AspectRatio(
      aspectRatio: 1,
      child: images.isEmpty
          ? const CdnImageFallback()
          : Stack(
              children: [
                PageView.builder(
                  itemCount: images.length,
                  onPageChanged: (i) => setState(() => _index = i),
                  itemBuilder: (context, i) =>
                      CdnImageView(image: images[i], size: CdnImageSize.detail),
                ),
                Positioned(
                  right: SimianSpacing.s3,
                  bottom: SimianSpacing.s3,
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      color: palette.surfaceRaised,
                      borderRadius: BorderRadius.circular(SimianRadii.full),
                    ),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(
                        horizontal: SimianSpacing.s3,
                        vertical: SimianSpacing.s1,
                      ),
                      child: Text(
                        AppLocalizations.of(
                          context,
                        ).carouselPosition(_index + 1, images.length),
                        style: Theme.of(context).textTheme.labelMedium
                            ?.copyWith(color: palette.inkPrimary),
                      ),
                    ),
                  ),
                ),
              ],
            ),
    );
  }
}

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/ui/adaptive/adaptive_widgets.dart';
import '../../../core/ui/adaptive/breakpoints.dart';
import '../../../core/ui/states/error_panel.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/catalogue_repository.dart';

/// The subcategories of the top category [categoryId].
class SubcategoryScreen extends ConsumerWidget {
  const SubcategoryScreen({super.key, required this.categoryId});

  final String categoryId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lang = apiLangFor(Localizations.localeOf(context));
    final categories = ref.watch(categoriesProvider(lang));
    final category = categories.valueOrNull
        ?.where((c) => c.id == categoryId)
        .firstOrNull;
    return Scaffold(
      appBar: AppBar(title: category == null ? null : Text(category.name)),
      body: categories.when(
        loading: () => const Center(child: AdaptiveProgressIndicator()),
        error: (e, _) => Center(
          child: ErrorPanel(
            error: e,
            onRetry: () => ref.invalidate(categoriesProvider(lang)),
          ),
        ),
        data: (_) => SafeArea(
          top: false,
          child: ListView(
            padding: EdgeInsets.symmetric(
              horizontal: screenMarginFor(windowSizeOf(context)) - 16,
            ),
            children: [
              for (final s in category?.children.toList() ?? const <Never>[])
                ListTile(
                  leading: SizedBox.square(
                    dimension: 48,
                    child: ClipRRect(
                      borderRadius: BorderRadius.circular(SimianRadii.sm),
                      child: CdnImageView(
                        image: s.image,
                        size: CdnImageSize.thumbnail,
                      ),
                    ),
                  ),
                  title: Text(s.name),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/shop/listing/${s.id}'),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

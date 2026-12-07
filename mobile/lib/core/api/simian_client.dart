import 'package:cached_network_image/cached_network_image.dart';
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_cache_manager/flutter_cache_manager.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../auth/auth_interceptor.dart';
import '../auth/user_session.dart';
import '../config/app_config.dart';
import '../connectivity/connectivity.dart';
import '../ui/theme/simian_theme.dart';
import 'api_base_url.dart';

/// The HTTP client every API call goes through. Tests override it with a
/// fake adapter (T-3).
final dioProvider = Provider<Dio>((ref) {
  final dio = Dio(
    BaseOptions(
      baseUrl: ref.watch(apiBaseUrlProvider).toString(),
      connectTimeout: const Duration(seconds: 10),
      receiveTimeout: const Duration(seconds: 20),
    ),
  );
  ref.onDispose(dio.close);
  return dio;
});

/// The generated contract client (story 1.3), pointed at [dioProvider].
/// Installs the [ConnectivityInterceptor] (FR-41) and the [AuthInterceptor]
/// (bearer token on `bearerAuth` operations, AD-13) on the dio once.
final defaultApiProvider = Provider<DefaultApi>((ref) {
  final dio = ref.watch(dioProvider);
  if (!dio.interceptors.any((i) => i is ConnectivityInterceptor)) {
    dio.interceptors.add(
      ConnectivityInterceptor(ref.read(connectivityProvider.notifier)),
    );
  }
  if (!dio.interceptors.any((i) => i is AuthInterceptor)) {
    dio.interceptors.add(
      AuthInterceptor(dio, (
        idToken: ({bool forceRefresh = false}) => ref
            .read(userSessionProvider.notifier)
            .idToken(forceRefresh: forceRefresh),
        expire: () => ref.read(userSessionProvider.notifier).expire(),
      )),
    );
  }
  return SimianApi(dio: dio).getDefaultApi();
});

/// The `lang` query value for [locale]: its language when the API supports
/// it (`en`, `es`), otherwise `en`.
String apiLangFor(Locale locale) =>
    const {'en', 'es'}.contains(locale.languageCode)
    ? locale.languageCode
    : 'en';

/// Base URL of the image CDN (`SIMIAN_CDN_BASE_URL`).
final cdnUrlProvider = Provider<Uri>(
  (ref) => ref.watch(appConfigProvider).cdnBaseUrl,
);

/// The CDN URL of an image [path]: the CDN base followed by the path.
String cdnImageUrl(Uri base, String path) {
  final b = base.toString();
  final head = b.endsWith('/') ? b.substring(0, b.length - 1) : b;
  final tail = path.startsWith('/') ? path.substring(1) : path;
  return '$head/$tail';
}

/// The disk cache every catalogue image goes through.
final imageCacheManagerProvider = Provider<BaseCacheManager>(
  (ref) => DefaultCacheManager(),
);

/// Which rendition of a [CdnImage] to load: lists use thumbnails, the
/// product carousel uses detail images.
enum CdnImageSize { thumbnail, detail }

/// A cached CDN image with a placeholder while loading, a fallback icon on
/// failure, and the image's `alt_text` as its semantic label.
class CdnImageView extends ConsumerWidget {
  const CdnImageView({
    super.key,
    required this.image,
    required this.size,
    this.fit = BoxFit.cover,
  });

  /// The image; `null` shows the fallback.
  final CdnImage? image;
  final CdnImageSize size;
  final BoxFit fit;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final image = this.image;
    if (image == null) return const CdnImageFallback();
    final path = switch (size) {
      CdnImageSize.thumbnail => image.thumbnailPath,
      CdnImageSize.detail => image.detailPath,
    };
    return Semantics(
      image: true,
      label: image.altText,
      child: ExcludeSemantics(
        child: CachedNetworkImage(
          imageUrl: cdnImageUrl(ref.watch(cdnUrlProvider), path),
          cacheManager: ref.watch(imageCacheManagerProvider),
          fit: fit,
          placeholder: (context, url) => const CdnImagePlaceholder(),
          errorWidget: (context, url, error) => const CdnImageFallback(),
        ),
      ),
    );
  }
}

/// Shown while an image loads.
class CdnImagePlaceholder extends StatelessWidget {
  const CdnImagePlaceholder({super.key});

  @override
  Widget build(BuildContext context) =>
      ColoredBox(color: context.palette.surfaceSunken);
}

/// Shown when an image is missing or fails to load.
class CdnImageFallback extends StatelessWidget {
  const CdnImageFallback({super.key});

  @override
  Widget build(BuildContext context) => ColoredBox(
    color: context.palette.surfaceSunken,
    child: Center(
      child: Icon(
        Icons.image_not_supported_outlined,
        color: context.palette.inkSecondary,
      ),
    ),
  );
}

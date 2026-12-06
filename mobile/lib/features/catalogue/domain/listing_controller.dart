import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

/// Fetches one page of a listing; `cursor` is `null` for the first page.
typedef FetchProductPage = Future<ProductPage> Function(String? cursor);

/// The products of one listing loaded so far.
class ListingState {
  const ListingState({
    this.items = const [],
    this.nextCursor,
    this.isLoading = false,
    this.isDone = false,
    this.error,
  });

  final List<ProductSummary> items;
  final String? nextCursor;
  final bool isLoading;

  /// `true` once a page came back with no `next_cursor`.
  final bool isDone;

  /// The error of the last failed page request, if any.
  final Object? error;
}

/// Cursor paging of a listing: appends each page, drops products already
/// shown, and stops when a page has no `next_cursor`.
class ListingController extends StateNotifier<ListingState> {
  ListingController(this._fetch) : super(const ListingState());

  final FetchProductPage _fetch;

  /// Loads the next page; a no-op while a page is loading or when done.
  /// After a failure it retries the failed page.
  Future<void> loadMore() async {
    if (!mounted || state.isLoading || state.isDone) return;
    final current = state;
    state = ListingState(
      items: current.items,
      nextCursor: current.nextCursor,
      isLoading: true,
    );
    try {
      final page = await _fetch(current.nextCursor);
      if (!mounted) return;
      final seen = {for (final p in current.items) p.id};
      final items = [
        ...current.items,
        for (final p in page.items)
          if (seen.add(p.id)) p,
      ];
      state = ListingState(
        items: items,
        nextCursor: page.nextCursor,
        isDone: page.nextCursor == null,
      );
    } catch (e) {
      if (!mounted) return;
      state = ListingState(
        items: current.items,
        nextCursor: current.nextCursor,
        error: e,
      );
    }
  }
}

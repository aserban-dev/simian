import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

/// Streams one page of a listing; `cursor` is `null` for the first page.
/// The stream may emit a cached page and then a fresh one; [force] fetches
/// even when the cached page is fresh.
typedef FetchProductPage =
    Stream<ProductPage> Function(String? cursor, {bool force});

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
/// shown, and stops when a page has no `next_cursor`. A later emission of a
/// page (the fresh value after the cached one) replaces that page and drops
/// the pages after it, whose cursors may no longer hold.
class ListingController extends StateNotifier<ListingState> {
  ListingController(this._fetch) : super(const ListingState());

  final FetchProductPage _fetch;
  final _pages = <ProductPage>[];
  final _subs = <int, StreamSubscription<ProductPage>>{};

  ListingState _stateFromPages({bool isLoading = false, Object? error}) {
    final seen = <String>{};
    final items = [
      for (final page in _pages)
        for (final p in page.items)
          if (seen.add(p.id)) p,
    ];
    final next = _pages.isEmpty ? null : _pages.last.nextCursor;
    return ListingState(
      items: items,
      nextCursor: next,
      isLoading: isLoading,
      isDone: _pages.isNotEmpty && next == null,
      error: error,
    );
  }

  void _cancelFrom(int index) {
    final stale = _subs.keys.where((i) => i >= index).toList();
    for (final i in stale) {
      _subs.remove(i)!.cancel();
    }
  }

  /// Loads the next page; a no-op while a page is loading or when done.
  /// After a failure it retries the failed page. Completes when the page's
  /// first value (or error) arrives.
  Future<void> loadMore() {
    if (!mounted || state.isLoading || state.isDone) return Future.value();
    final index = _pages.length;
    final cursor = index == 0 ? null : _pages.last.nextCursor;
    state = _stateFromPages(isLoading: true);
    final first = Completer<void>();
    _cancelFrom(index);
    _subs[index] = _fetch(cursor).listen(
      (page) {
        if (!mounted) return;
        if (index < _pages.length) {
          _pages.removeRange(index, _pages.length);
          _cancelFrom(index + 1);
        }
        if (index == _pages.length) {
          _pages.add(page);
          state = _stateFromPages();
        }
        if (!first.isCompleted) first.complete();
      },
      onError: (Object e) {
        if (mounted && index >= _pages.length) {
          _cancelFrom(index);
          state = _stateFromPages(error: e);
        }
        if (!first.isCompleted) first.complete();
      },
      onDone: () {
        if (!first.isCompleted) first.complete();
      },
    );
    return first.future;
  }

  /// Pull to refresh (FR-40.AC-3): fetches the first page even when the
  /// cache is fresh and, on success, replaces the whole listing with it. On
  /// failure the products already shown stay.
  Future<void> refresh() async {
    if (!mounted) return;
    ProductPage? page;
    try {
      page = await _fetch(null, force: true).last;
    } catch (_) {
      return;
    }
    if (!mounted) return;
    _cancelFrom(0);
    _pages
      ..clear()
      ..add(page);
    state = _stateFromPages();
  }

  @override
  void dispose() {
    _cancelFrom(0);
    super.dispose();
  }
}

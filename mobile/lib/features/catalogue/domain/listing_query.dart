import 'package:simian_api/simian_api.dart';

/// The minimum-rating filter chips of the filter sheet.
enum RatingFilter {
  any(null),
  threeUp(3),
  fourUp(4);

  const RatingFilter(this.minRating);

  /// The `min_rating` sent to the API, or `null` for any rating.
  final int? minRating;
}

/// What a listing shows: a free-text query, filters and a sort order.
///
/// Price bounds are minor units of [currency], the active display currency
/// when the query has no price yet; the API widens them to EUR. The default
/// sort, `newest`, is not sent.
class ListingQuery {
  const ListingQuery({
    this.q,
    this.categoryId,
    this.minPriceMinor,
    this.maxPriceMinor,
    this.currency = Currency.EUR,
    this.rating = RatingFilter.any,
    this.sort = ProductSort.newest,
  });

  final String? q;
  final String? categoryId;
  final int? minPriceMinor;
  final int? maxPriceMinor;
  final Currency currency;
  final RatingFilter rating;
  final ProductSort sort;

  bool get hasPrice => minPriceMinor != null || maxPriceMinor != null;

  /// Filters in use: category, price (one for both bounds) and rating. The
  /// query text and the sort are not filters.
  int get activeFilterCount =>
      (categoryId != null ? 1 : 0) +
      (hasPrice ? 1 : 0) +
      (rating != RatingFilter.any ? 1 : 0);

  /// `true` when the price bounds contradict each other.
  bool get priceInvalid =>
      minPriceMinor != null &&
      maxPriceMinor != null &&
      minPriceMinor! > maxPriceMinor!;

  ListingQuery copyWith({
    String? q,
    String? categoryId,
    int? minPriceMinor,
    int? maxPriceMinor,
    Currency? currency,
    RatingFilter? rating,
    ProductSort? sort,
    bool clearQ = false,
    bool clearCategory = false,
    bool clearMinPrice = false,
    bool clearMaxPrice = false,
  }) => ListingQuery(
    q: clearQ ? null : (q ?? this.q),
    categoryId: clearCategory ? null : (categoryId ?? this.categoryId),
    minPriceMinor: clearMinPrice ? null : (minPriceMinor ?? this.minPriceMinor),
    maxPriceMinor: clearMaxPrice ? null : (maxPriceMinor ?? this.maxPriceMinor),
    currency: currency ?? this.currency,
    rating: rating ?? this.rating,
    sort: sort ?? this.sort,
  );

  /// The same query without category, price and rating filters.
  ListingQuery clearFilters() => copyWith(
    clearCategory: true,
    clearMinPrice: true,
    clearMaxPrice: true,
    rating: RatingFilter.any,
  );

  /// The same query with exactly these price bounds (null clears one).
  ListingQuery withPrice({int? min, int? max}) => ListingQuery(
    q: q,
    categoryId: categoryId,
    minPriceMinor: min,
    maxPriceMinor: max,
    currency: currency,
    rating: rating,
    sort: sort,
  );

  ListingQuery clearPrice() =>
      copyWith(clearMinPrice: true, clearMaxPrice: true);

  /// The key of one page of this query in the cache. A category-only query
  /// keeps the key shape of story 3-6 (`<category>:<lang>:<cursor>`).
  String cacheKey(String lang, String? cursor) {
    final extra = <String>[
      if (q != null) 'q=$q',
      if (minPriceMinor != null) 'min=$minPriceMinor',
      if (maxPriceMinor != null) 'max=$maxPriceMinor',
      if (hasPrice) 'cur=${currency.name}',
      if (rating.minRating != null) 'rating=${rating.minRating}',
      if (sort != ProductSort.newest) 'sort=${sort.name}',
    ];
    final suffix = extra.isEmpty
        ? ''
        : ':${Uri.encodeComponent(extra.join('&'))}';
    return 'products:${categoryId ?? ''}:$lang:${cursor ?? ''}$suffix';
  }

  @override
  bool operator ==(Object other) =>
      other is ListingQuery &&
      other.q == q &&
      other.categoryId == categoryId &&
      other.minPriceMinor == minPriceMinor &&
      other.maxPriceMinor == maxPriceMinor &&
      other.currency == currency &&
      other.rating == rating &&
      other.sort == sort;

  @override
  int get hashCode => Object.hash(
    q,
    categoryId,
    minPriceMinor,
    maxPriceMinor,
    currency,
    rating,
    sort,
  );
}

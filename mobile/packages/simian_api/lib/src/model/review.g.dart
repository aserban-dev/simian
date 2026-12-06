// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'review.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Review extends Review {
  @override
  final String id;
  @override
  final String reviewerLabel;
  @override
  final String reviewerKey;
  @override
  final int rating;
  @override
  final String comment;
  @override
  final DateTime createdAt;

  factory _$Review([void Function(ReviewBuilder)? updates]) =>
      (ReviewBuilder()..update(updates))._build();

  _$Review._(
      {required this.id,
      required this.reviewerLabel,
      required this.reviewerKey,
      required this.rating,
      required this.comment,
      required this.createdAt})
      : super._();
  @override
  Review rebuild(void Function(ReviewBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ReviewBuilder toBuilder() => ReviewBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Review &&
        id == other.id &&
        reviewerLabel == other.reviewerLabel &&
        reviewerKey == other.reviewerKey &&
        rating == other.rating &&
        comment == other.comment &&
        createdAt == other.createdAt;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, reviewerLabel.hashCode);
    _$hash = $jc(_$hash, reviewerKey.hashCode);
    _$hash = $jc(_$hash, rating.hashCode);
    _$hash = $jc(_$hash, comment.hashCode);
    _$hash = $jc(_$hash, createdAt.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Review')
          ..add('id', id)
          ..add('reviewerLabel', reviewerLabel)
          ..add('reviewerKey', reviewerKey)
          ..add('rating', rating)
          ..add('comment', comment)
          ..add('createdAt', createdAt))
        .toString();
  }
}

class ReviewBuilder implements Builder<Review, ReviewBuilder> {
  _$Review? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

  String? _reviewerLabel;
  String? get reviewerLabel => _$this._reviewerLabel;
  set reviewerLabel(String? reviewerLabel) =>
      _$this._reviewerLabel = reviewerLabel;

  String? _reviewerKey;
  String? get reviewerKey => _$this._reviewerKey;
  set reviewerKey(String? reviewerKey) => _$this._reviewerKey = reviewerKey;

  int? _rating;
  int? get rating => _$this._rating;
  set rating(int? rating) => _$this._rating = rating;

  String? _comment;
  String? get comment => _$this._comment;
  set comment(String? comment) => _$this._comment = comment;

  DateTime? _createdAt;
  DateTime? get createdAt => _$this._createdAt;
  set createdAt(DateTime? createdAt) => _$this._createdAt = createdAt;

  ReviewBuilder() {
    Review._defaults(this);
  }

  ReviewBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _reviewerLabel = $v.reviewerLabel;
      _reviewerKey = $v.reviewerKey;
      _rating = $v.rating;
      _comment = $v.comment;
      _createdAt = $v.createdAt;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Review other) {
    _$v = other as _$Review;
  }

  @override
  void update(void Function(ReviewBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Review build() => _build();

  _$Review _build() {
    final _$result = _$v ??
        _$Review._(
          id: BuiltValueNullFieldError.checkNotNull(id, r'Review', 'id'),
          reviewerLabel: BuiltValueNullFieldError.checkNotNull(
              reviewerLabel, r'Review', 'reviewerLabel'),
          reviewerKey: BuiltValueNullFieldError.checkNotNull(
              reviewerKey, r'Review', 'reviewerKey'),
          rating: BuiltValueNullFieldError.checkNotNull(
              rating, r'Review', 'rating'),
          comment: BuiltValueNullFieldError.checkNotNull(
              comment, r'Review', 'comment'),
          createdAt: BuiltValueNullFieldError.checkNotNull(
              createdAt, r'Review', 'createdAt'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint

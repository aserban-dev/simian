// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'review_input.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$ReviewInput extends ReviewInput {
  @override
  final int rating;
  @override
  final String comment;

  factory _$ReviewInput([void Function(ReviewInputBuilder)? updates]) =>
      (ReviewInputBuilder()..update(updates))._build();

  _$ReviewInput._({required this.rating, required this.comment}) : super._();
  @override
  ReviewInput rebuild(void Function(ReviewInputBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ReviewInputBuilder toBuilder() => ReviewInputBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is ReviewInput &&
        rating == other.rating &&
        comment == other.comment;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, rating.hashCode);
    _$hash = $jc(_$hash, comment.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'ReviewInput')
          ..add('rating', rating)
          ..add('comment', comment))
        .toString();
  }
}

class ReviewInputBuilder implements Builder<ReviewInput, ReviewInputBuilder> {
  _$ReviewInput? _$v;

  int? _rating;
  int? get rating => _$this._rating;
  set rating(int? rating) => _$this._rating = rating;

  String? _comment;
  String? get comment => _$this._comment;
  set comment(String? comment) => _$this._comment = comment;

  ReviewInputBuilder() {
    ReviewInput._defaults(this);
  }

  ReviewInputBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _rating = $v.rating;
      _comment = $v.comment;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(ReviewInput other) {
    _$v = other as _$ReviewInput;
  }

  @override
  void update(void Function(ReviewInputBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  ReviewInput build() => _build();

  _$ReviewInput _build() {
    final _$result = _$v ??
        _$ReviewInput._(
          rating: BuiltValueNullFieldError.checkNotNull(
              rating, r'ReviewInput', 'rating'),
          comment: BuiltValueNullFieldError.checkNotNull(
              comment, r'ReviewInput', 'comment'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint

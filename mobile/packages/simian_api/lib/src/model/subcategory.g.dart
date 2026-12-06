// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'subcategory.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Subcategory extends Subcategory {
  @override
  final String id;
  @override
  final String name;
  @override
  final CdnImage? image;

  factory _$Subcategory([void Function(SubcategoryBuilder)? updates]) =>
      (SubcategoryBuilder()..update(updates))._build();

  _$Subcategory._({required this.id, required this.name, this.image})
      : super._();
  @override
  Subcategory rebuild(void Function(SubcategoryBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  SubcategoryBuilder toBuilder() => SubcategoryBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Subcategory &&
        id == other.id &&
        name == other.name &&
        image == other.image;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, image.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Subcategory')
          ..add('id', id)
          ..add('name', name)
          ..add('image', image))
        .toString();
  }
}

class SubcategoryBuilder implements Builder<Subcategory, SubcategoryBuilder> {
  _$Subcategory? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

  String? _name;
  String? get name => _$this._name;
  set name(String? name) => _$this._name = name;

  CdnImageBuilder? _image;
  CdnImageBuilder get image => _$this._image ??= CdnImageBuilder();
  set image(CdnImageBuilder? image) => _$this._image = image;

  SubcategoryBuilder() {
    Subcategory._defaults(this);
  }

  SubcategoryBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _name = $v.name;
      _image = $v.image?.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Subcategory other) {
    _$v = other as _$Subcategory;
  }

  @override
  void update(void Function(SubcategoryBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Subcategory build() => _build();

  _$Subcategory _build() {
    _$Subcategory _$result;
    try {
      _$result = _$v ??
          _$Subcategory._(
            id: BuiltValueNullFieldError.checkNotNull(id, r'Subcategory', 'id'),
            name: BuiltValueNullFieldError.checkNotNull(
                name, r'Subcategory', 'name'),
            image: _image?.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'image';
        _image?.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'Subcategory', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint

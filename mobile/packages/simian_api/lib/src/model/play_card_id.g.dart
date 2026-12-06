// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'play_card_id.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

const PlayCardId _$bananaBank = const PlayCardId._('bananaBank');
const PlayCardId _$jungleGold = const PlayCardId._('jungleGold');
const PlayCardId _$coconutClub = const PlayCardId._('coconutClub');
const PlayCardId _$decline = const PlayCardId._('decline');
const PlayCardId _$unknownDefaultOpenApi =
    const PlayCardId._('unknownDefaultOpenApi');

PlayCardId _$valueOf(String name) {
  switch (name) {
    case 'bananaBank':
      return _$bananaBank;
    case 'jungleGold':
      return _$jungleGold;
    case 'coconutClub':
      return _$coconutClub;
    case 'decline':
      return _$decline;
    case 'unknownDefaultOpenApi':
      return _$unknownDefaultOpenApi;
    default:
      return _$unknownDefaultOpenApi;
  }
}

final BuiltSet<PlayCardId> _$values = BuiltSet<PlayCardId>(const <PlayCardId>[
  _$bananaBank,
  _$jungleGold,
  _$coconutClub,
  _$decline,
  _$unknownDefaultOpenApi,
]);

class _$PlayCardIdMeta {
  const _$PlayCardIdMeta();
  PlayCardId get bananaBank => _$bananaBank;
  PlayCardId get jungleGold => _$jungleGold;
  PlayCardId get coconutClub => _$coconutClub;
  PlayCardId get decline => _$decline;
  PlayCardId get unknownDefaultOpenApi => _$unknownDefaultOpenApi;
  PlayCardId valueOf(String name) => _$valueOf(name);
  BuiltSet<PlayCardId> get values => _$values;
}

abstract class _$PlayCardIdMixin {
  // ignore: non_constant_identifier_names
  _$PlayCardIdMeta get PlayCardId => const _$PlayCardIdMeta();
}

Serializer<PlayCardId> _$playCardIdSerializer = _$PlayCardIdSerializer();

class _$PlayCardIdSerializer implements PrimitiveSerializer<PlayCardId> {
  static const Map<String, Object> _toWire = const <String, Object>{
    'bananaBank': 'banana_bank',
    'jungleGold': 'jungle_gold',
    'coconutClub': 'coconut_club',
    'decline': 'decline',
    'unknownDefaultOpenApi': 'unknown_default_open_api',
  };
  static const Map<Object, String> _fromWire = const <Object, String>{
    'banana_bank': 'bananaBank',
    'jungle_gold': 'jungleGold',
    'coconut_club': 'coconutClub',
    'decline': 'decline',
    'unknown_default_open_api': 'unknownDefaultOpenApi',
  };

  @override
  final Iterable<Type> types = const <Type>[PlayCardId];
  @override
  final String wireName = 'PlayCardId';

  @override
  Object serialize(Serializers serializers, PlayCardId object,
          {FullType specifiedType = FullType.unspecified}) =>
      _toWire[object.name] ?? object.name;

  @override
  PlayCardId deserialize(Serializers serializers, Object serialized,
          {FullType specifiedType = FullType.unspecified}) =>
      PlayCardId.valueOf(
          _fromWire[serialized] ?? (serialized is String ? serialized : ''));
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint

//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'play_card_id.g.dart';

class PlayCardId extends EnumClass {

  /// Pretend payment card (ADR 0034). decline is the Rotten Banana card, which always returns 402 card_declined. No card number, expiry or CVC exists anywhere (FR-22.AC-1). 
  @BuiltValueEnumConst(wireName: r'banana_bank')
  static const PlayCardId bananaBank = _$bananaBank;
  /// Pretend payment card (ADR 0034). decline is the Rotten Banana card, which always returns 402 card_declined. No card number, expiry or CVC exists anywhere (FR-22.AC-1). 
  @BuiltValueEnumConst(wireName: r'jungle_gold')
  static const PlayCardId jungleGold = _$jungleGold;
  /// Pretend payment card (ADR 0034). decline is the Rotten Banana card, which always returns 402 card_declined. No card number, expiry or CVC exists anywhere (FR-22.AC-1). 
  @BuiltValueEnumConst(wireName: r'coconut_club')
  static const PlayCardId coconutClub = _$coconutClub;
  /// Pretend payment card (ADR 0034). decline is the Rotten Banana card, which always returns 402 card_declined. No card number, expiry or CVC exists anywhere (FR-22.AC-1). 
  @BuiltValueEnumConst(wireName: r'decline')
  static const PlayCardId decline = _$decline;
  /// Pretend payment card (ADR 0034). decline is the Rotten Banana card, which always returns 402 card_declined. No card number, expiry or CVC exists anywhere (FR-22.AC-1). 
  @BuiltValueEnumConst(wireName: r'unknown_default_open_api', fallback: true)
  static const PlayCardId unknownDefaultOpenApi = _$unknownDefaultOpenApi;

  static Serializer<PlayCardId> get serializer => _$playCardIdSerializer;

  const PlayCardId._(String name): super(name);

  static BuiltSet<PlayCardId> get values => _$values;
  static PlayCardId valueOf(String name) => _$valueOf(name);
}

/// Optionally, enum_class can generate a mixin to go with your enum for use
/// with Angular. It exposes your enum constants as getters. So, if you mix it
/// in to your Dart component class, the values become available to the
/// corresponding Angular template.
///
/// Trigger mixin generation by writing a line like this one next to your enum.
abstract class PlayCardIdMixin = Object with _$PlayCardIdMixin;


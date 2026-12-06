//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_import

import 'package:one_of_serializer/any_of_serializer.dart';
import 'package:one_of_serializer/one_of_serializer.dart';
import 'package:built_collection/built_collection.dart';
import 'package:built_value/json_object.dart';
import 'package:built_value/serializer.dart';
import 'package:built_value/standard_json_plugin.dart';
import 'package:built_value/iso_8601_date_time_serializer.dart';
import 'package:simian_api/src/date_serializer.dart';
import 'package:simian_api/src/model/date.dart';

import 'package:simian_api/src/model/address.dart';
import 'package:simian_api/src/model/address_create.dart';
import 'package:simian_api/src/model/address_list.dart';
import 'package:simian_api/src/model/address_patch.dart';
import 'package:simian_api/src/model/auth_config.dart';
import 'package:simian_api/src/model/auth_providers.dart';
import 'package:simian_api/src/model/category.dart';
import 'package:simian_api/src/model/category_list.dart';
import 'package:simian_api/src/model/cdn_image.dart';
import 'package:simian_api/src/model/client_config.dart';
import 'package:simian_api/src/model/credit_item.dart';
import 'package:simian_api/src/model/credit_page.dart';
import 'package:simian_api/src/model/credit_source.dart';
import 'package:simian_api/src/model/currency.dart';
import 'package:simian_api/src/model/currency_list.dart';
import 'package:simian_api/src/model/currency_rate.dart';
import 'package:simian_api/src/model/device_token.dart';
import 'package:simian_api/src/model/feature_switch.dart';
import 'package:simian_api/src/model/geo_point.dart';
import 'package:simian_api/src/model/language.dart';
import 'package:simian_api/src/model/me.dart';
import 'package:simian_api/src/model/me_patch.dart';
import 'package:simian_api/src/model/order.dart';
import 'package:simian_api/src/model/order_address.dart';
import 'package:simian_api/src/model/order_create.dart';
import 'package:simian_api/src/model/order_line.dart';
import 'package:simian_api/src/model/order_line_request.dart';
import 'package:simian_api/src/model/order_page.dart';
import 'package:simian_api/src/model/order_summary.dart';
import 'package:simian_api/src/model/play_card_id.dart';
import 'package:simian_api/src/model/price_change.dart';
import 'package:simian_api/src/model/problem.dart';
import 'package:simian_api/src/model/problem_code.dart';
import 'package:simian_api/src/model/product_detail.dart';
import 'package:simian_api/src/model/product_page.dart';
import 'package:simian_api/src/model/product_sort.dart';
import 'package:simian_api/src/model/product_summary.dart';
import 'package:simian_api/src/model/quoted_line.dart';
import 'package:simian_api/src/model/rate_limits.dart';
import 'package:simian_api/src/model/review.dart';
import 'package:simian_api/src/model/review_input.dart';
import 'package:simian_api/src/model/review_page.dart';
import 'package:simian_api/src/model/reviews_config.dart';
import 'package:simian_api/src/model/subcategory.dart';
import 'package:simian_api/src/model/warehouse.dart';
import 'package:simian_api/src/model/wishlist_list.dart';

part 'serializers.g.dart';

@SerializersFor([
  Address,
  AddressCreate,
  AddressList,
  AddressPatch,
  AuthConfig,
  AuthProviders,
  Category,
  CategoryList,
  CdnImage,
  ClientConfig,
  CreditItem,
  CreditPage,
  CreditSource,
  Currency,
  CurrencyList,
  CurrencyRate,
  DeviceToken,
  FeatureSwitch,
  GeoPoint,
  Language,
  Me,
  MePatch,
  Order,
  OrderAddress,
  OrderCreate,
  OrderLine,
  OrderLineRequest,
  OrderPage,
  OrderSummary,
  PlayCardId,
  PriceChange,
  Problem,
  ProblemCode,
  ProductDetail,
  ProductPage,
  ProductSort,
  ProductSummary,
  QuotedLine,
  RateLimits,
  Review,
  ReviewInput,
  ReviewPage,
  ReviewsConfig,
  Subcategory,
  Warehouse,
  WishlistList,
])
Serializers serializers = (_$serializers.toBuilder()
      ..add(const OneOfSerializer())
      ..add(const AnyOfSerializer())
      ..add(const DateSerializer())
      ..add(Iso8601DateTimeSerializer())
    ).build();

Serializers standardSerializers =
    (serializers.toBuilder()..addPlugin(StandardJsonPlugin())).build();

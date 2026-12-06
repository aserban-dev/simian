# simian_api.api.DefaultApi

## Load the API package
```dart
import 'package:simian_api/api.dart';
```

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**createAddress**](DefaultApi.md#createaddress) | **POST** /me/addresses | Save a new delivery address
[**createOrder**](DefaultApi.md#createorder) | **POST** /orders | Place an order with a play card (ADR 0034)
[**deleteAddress**](DefaultApi.md#deleteaddress) | **DELETE** /me/addresses/{id} | Delete one of the caller&#39;s addresses
[**deleteMe**](DefaultApi.md#deleteme) | **DELETE** /me | Delete the signed-in user&#39;s account
[**getConfig**](DefaultApi.md#getconfig) | **GET** /config | Client kill switches and rate limits (AD-15, ADR 0040)
[**getHealth**](DefaultApi.md#gethealth) | **GET** /healthz | Liveness probe
[**getMe**](DefaultApi.md#getme) | **GET** /me | The signed-in user&#39;s profile and preferences
[**getMyReview**](DefaultApi.md#getmyreview) | **GET** /products/{id}/reviews/mine | The signed-in user&#39;s review of a product
[**getOrder**](DefaultApi.md#getorder) | **GET** /orders/{id} | One of the caller&#39;s orders with its tracking data
[**getProduct**](DefaultApi.md#getproduct) | **GET** /products/{id} | One product with its full detail
[**getReady**](DefaultApi.md#getready) | **GET** /readyz | Readiness probe
[**getWishlistEntry**](DefaultApi.md#getwishlistentry) | **GET** /me/wishlist/{product_id} | Whether a product is on the signed-in user&#39;s wishlist
[**listAddresses**](DefaultApi.md#listaddresses) | **GET** /me/addresses | The signed-in user&#39;s saved delivery addresses
[**listCategories**](DefaultApi.md#listcategories) | **GET** /categories | Categories with their subcategories
[**listCredits**](DefaultApi.md#listcredits) | **GET** /credits | One page of image credits, with the distinct sources and licences
[**listCurrencies**](DefaultApi.md#listcurrencies) | **GET** /currencies | Exchange rates for the display currencies
[**listOrders**](DefaultApi.md#listorders) | **GET** /orders | One page of the caller&#39;s orders, newest first
[**listProductReviews**](DefaultApi.md#listproductreviews) | **GET** /products/{id}/reviews | One page of a product&#39;s reviews, newest first
[**listProducts**](DefaultApi.md#listproducts) | **GET** /products | One page of products, browsed by category or searched and filtered
[**listWishlist**](DefaultApi.md#listwishlist) | **GET** /me/wishlist | The signed-in user&#39;s saved products
[**putMyReview**](DefaultApi.md#putmyreview) | **PUT** /products/{id}/reviews/mine | Submit or edit the signed-in user&#39;s review of a product
[**registerDevice**](DefaultApi.md#registerdevice) | **POST** /me/devices | Register this device&#39;s push token for the signed-in user
[**removeWishlistEntry**](DefaultApi.md#removewishlistentry) | **DELETE** /me/wishlist/{product_id} | Remove a product from the wishlist
[**reportReview**](DefaultApi.md#reportreview) | **POST** /reviews/{id}/report | Report a review
[**saveWishlistEntry**](DefaultApi.md#savewishlistentry) | **PUT** /me/wishlist/{product_id} | Save a product to the wishlist
[**unregisterDevice**](DefaultApi.md#unregisterdevice) | **POST** /me/devices/unregister | Remove this device&#39;s push token from the signed-in user
[**updateAddress**](DefaultApi.md#updateaddress) | **PATCH** /me/addresses/{id} | Change one of the caller&#39;s addresses
[**updateMe**](DefaultApi.md#updateme) | **PATCH** /me | Update the signed-in user&#39;s preferences


# **createAddress**
> Address createAddress(addressCreate)

Save a new delivery address

Geocodes the address once, on this request (FR-33.AC-2), and stores the location with it. 422 geocode_no_match when the geocoder finds no match; 503 unavailable when the geocoder cannot be reached. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final AddressCreate addressCreate = ; // AddressCreate | 

try {
    final response = api.createAddress(addressCreate);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->createAddress: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **addressCreate** | [**AddressCreate**](AddressCreate.md)|  | 

### Return type

[**Address**](Address.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createOrder**
> Order createOrder(idempotencyKey, orderCreate)

Place an order with a play card (ADR 0034)

The server prices the lines itself. 201 for a new order; 200 with the original order when the Idempotency-Key was already used by the caller. 409 price_changed (nothing created) when the server total in currency differs from displayed_total_minor; 402 card_declined (nothing created) for play card decline; 404 when address_id is not the caller's. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String idempotencyKey = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | Client-generated key of one checkout attempt (ADR 0034). Reusing it returns the original order instead of placing a second one. 
final OrderCreate orderCreate = ; // OrderCreate | 

try {
    final response = api.createOrder(idempotencyKey, orderCreate);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->createOrder: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **idempotencyKey** | **String**| Client-generated key of one checkout attempt (ADR 0034). Reusing it returns the original order instead of placing a second one.  | 
 **orderCreate** | [**OrderCreate**](OrderCreate.md)|  | 

### Return type

[**Order**](Order.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteAddress**
> deleteAddress(id)

Delete one of the caller's addresses

Past orders keep their own address snapshot. 404 when the address is not the caller's.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    api.deleteAddress(id);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->deleteAddress: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteMe**
> deleteMe()

Delete the signed-in user's account

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();

try {
    api.deleteMe();
} catch on DioException (e) {
    print('Exception when calling DefaultApi->deleteMe: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getConfig**
> ClientConfig getConfig()

Client kill switches and rate limits (AD-15, ADR 0040)

The client key family of the flags table. Every key is always present; a key is forced false when its adapter's register rows are not Approved. 

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();

try {
    final response = api.getConfig();
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getConfig: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**ClientConfig**](ClientConfig.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getHealth**
> getHealth()

Liveness probe

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();

try {
    api.getHealth();
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getHealth: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getMe**
> Me getMe()

The signed-in user's profile and preferences

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();

try {
    final response = api.getMe();
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getMe: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**Me**](Me.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getMyReview**
> Review getMyReview(id)

The signed-in user's review of a product

404 not_found when the caller has no review of it or the product is unknown.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    final response = api.getMyReview(id);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getMyReview: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 

### Return type

[**Review**](Review.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getOrder**
> Order getOrder(id)

One of the caller's orders with its tracking data

404 when the order is not the caller's.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    final response = api.getOrder(id);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getOrder: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 

### Return type

[**Order**](Order.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getProduct**
> ProductDetail getProduct(id, lang)

One product with its full detail

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 
final String lang = lang_example; // String | Language of the returned texts; defaults to en.

try {
    final response = api.getProduct(id, lang);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getProduct: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 
 **lang** | **String**| Language of the returned texts; defaults to en. | [optional] 

### Return type

[**ProductDetail**](ProductDetail.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getReady**
> getReady()

Readiness probe

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();

try {
    api.getReady();
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getReady: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getWishlistEntry**
> getWishlistEntry(productId)

Whether a product is on the signed-in user's wishlist

204 when saved; 404 not_found when not saved, whether or not the product exists.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String productId = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    api.getWishlistEntry(productId);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->getWishlistEntry: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **productId** | **String**|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listAddresses**
> AddressList listAddresses()

The signed-in user's saved delivery addresses

All of the caller's addresses with their stored location. No geocoding happens on a read (FR-33.AC-2); a user has few addresses, so there is no paging. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();

try {
    final response = api.listAddresses();
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listAddresses: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**AddressList**](AddressList.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listCategories**
> CategoryList listCategories(lang)

Categories with their subcategories

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();
final String lang = lang_example; // String | Language of the returned texts; defaults to en.

try {
    final response = api.listCategories(lang);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listCategories: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **lang** | **String**| Language of the returned texts; defaults to en. | [optional] 

### Return type

[**CategoryList**](CategoryList.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listCredits**
> CreditPage listCredits(cursor)

One page of image credits, with the distinct sources and licences

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();
final String cursor = cursor_example; // String | Opaque cursor from a previous next_cursor; omit for the first page.

try {
    final response = api.listCredits(cursor);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listCredits: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **cursor** | **String**| Opaque cursor from a previous next_cursor; omit for the first page. | [optional] 

### Return type

[**CreditPage**](CreditPage.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listCurrencies**
> CurrencyList listCurrencies()

Exchange rates for the display currencies

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();

try {
    final response = api.listCurrencies();
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listCurrencies: $e\n');
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**CurrencyList**](CurrencyList.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listOrders**
> OrderPage listOrders(cursor)

One page of the caller's orders, newest first

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String cursor = cursor_example; // String | Opaque cursor from a previous next_cursor; omit for the first page.

try {
    final response = api.listOrders(cursor);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listOrders: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **cursor** | **String**| Opaque cursor from a previous next_cursor; omit for the first page. | [optional] 

### Return type

[**OrderPage**](OrderPage.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listProductReviews**
> ReviewPage listProductReviews(id, cursor)

One page of a product's reviews, newest first

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 
final String cursor = cursor_example; // String | Opaque cursor from a previous next_cursor; omit for the first page.

try {
    final response = api.listProductReviews(id, cursor);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listProductReviews: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 
 **cursor** | **String**| Opaque cursor from a previous next_cursor; omit for the first page. | [optional] 

### Return type

[**ReviewPage**](ReviewPage.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listProducts**
> ProductPage listProducts(q, category, minPriceMinor, maxPriceMinor, currency, minRating, sort, cursor, lang)

One page of products, browsed by category or searched and filtered

### Example
```dart
import 'package:simian_api/api.dart';

final api = SimianApi().getDefaultApi();
final String q = q_example; // String | Search text, matched as words in title and description with the text-search config of lang (English rows as fallback); omit to browse. A blank (whitespace-only) q is 400 validation_failed with field q.
final String category = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | Category or subcategory id; includes descendants. Omit to search all categories.
final int minPriceMinor = 789; // int | Lowest price in minor units of `currency`. Requires `currency`; not negative and not above max_price_minor.
final int maxPriceMinor = 789; // int | Highest price in minor units of `currency`. Requires `currency`; not negative. Below min_price_minor is 400 validation_failed with field max_price_minor.
final Currency currency = ; // Currency | Currency of the price bounds. Required when a price bound is given, else 400 validation_failed with field currency.
final int minRating = 56; // int | Lowest average rating, 1 to 5.
final ProductSort sort = ; // ProductSort | Sort order; defaults to newest. No relevance sort.
final String cursor = cursor_example; // String | Opaque cursor from a previous next_cursor; omit for the first page. Valid only with the same q, filters, currency, sort and lang that produced it, else 400 validation_failed with field cursor.
final String lang = lang_example; // String | Language of the returned texts; defaults to en.

try {
    final response = api.listProducts(q, category, minPriceMinor, maxPriceMinor, currency, minRating, sort, cursor, lang);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listProducts: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **q** | **String**| Search text, matched as words in title and description with the text-search config of lang (English rows as fallback); omit to browse. A blank (whitespace-only) q is 400 validation_failed with field q. | [optional] 
 **category** | **String**| Category or subcategory id; includes descendants. Omit to search all categories. | [optional] 
 **minPriceMinor** | **int**| Lowest price in minor units of `currency`. Requires `currency`; not negative and not above max_price_minor. | [optional] 
 **maxPriceMinor** | **int**| Highest price in minor units of `currency`. Requires `currency`; not negative. Below min_price_minor is 400 validation_failed with field max_price_minor. | [optional] 
 **currency** | [**Currency**](.md)| Currency of the price bounds. Required when a price bound is given, else 400 validation_failed with field currency. | [optional] 
 **minRating** | **int**| Lowest average rating, 1 to 5. | [optional] 
 **sort** | [**ProductSort**](.md)| Sort order; defaults to newest. No relevance sort. | [optional] 
 **cursor** | **String**| Opaque cursor from a previous next_cursor; omit for the first page. Valid only with the same q, filters, currency, sort and lang that produced it, else 400 validation_failed with field cursor. | [optional] 
 **lang** | **String**| Language of the returned texts; defaults to en. | [optional] 

### Return type

[**ProductPage**](ProductPage.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listWishlist**
> WishlistList listWishlist(lang)

The signed-in user's saved products

Newest saved first. Not paged.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String lang = lang_example; // String | Language of the returned texts; defaults to en.

try {
    final response = api.listWishlist(lang);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->listWishlist: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **lang** | **String**| Language of the returned texts; defaults to en. | [optional] 

### Return type

[**WishlistList**](WishlistList.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putMyReview**
> Review putMyReview(id, reviewInput)

Submit or edit the signed-in user's review of a product

The first call creates the review; a later call edits it. Limited to ratelimit.reviews_per_minute writes per minute per user (at most 10). Answers 503 unavailable while the reviews.write_enabled switch is off. A rating outside 1 to 5, a comment over 1,000 characters or a comment that fails the word list answers 400 validation_failed. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 
final ReviewInput reviewInput = ; // ReviewInput | 

try {
    final response = api.putMyReview(id, reviewInput);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->putMyReview: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 
 **reviewInput** | [**ReviewInput**](ReviewInput.md)|  | 

### Return type

[**Review**](Review.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **registerDevice**
> registerDevice(deviceToken)

Register this device's push token for the signed-in user

Ties the token to the caller. A token held by another user is reassigned to the caller. The token is sent only in the body, never in the URL. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final DeviceToken deviceToken = ; // DeviceToken | 

try {
    api.registerDevice(deviceToken);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->registerDevice: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **deviceToken** | [**DeviceToken**](DeviceToken.md)|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **removeWishlistEntry**
> removeWishlistEntry(productId)

Remove a product from the wishlist

Idempotent; answers 204 also when the product was not saved.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String productId = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    api.removeWishlistEntry(productId);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->removeWishlistEntry: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **productId** | **String**|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **reportReview**
> reportReview(id)

Report a review

Takes no body. The review stays visible after a report. Reporting the same review again is allowed and answers 204. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    api.reportReview(id);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->reportReview: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **saveWishlistEntry**
> saveWishlistEntry(productId)

Save a product to the wishlist

Idempotent; saving a saved product answers 204 and keeps one entry.

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String productId = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 

try {
    api.saveWishlistEntry(productId);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->saveWishlistEntry: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **productId** | **String**|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **unregisterDevice**
> unregisterDevice(deviceToken)

Remove this device's push token from the signed-in user

Removes the token when the caller holds it. Also answers 204 when the token is unknown or held by another user, so the answer never reveals who holds a token (best-effort sign-out). 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final DeviceToken deviceToken = ; // DeviceToken | 

try {
    api.unregisterDevice(deviceToken);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->unregisterDevice: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **deviceToken** | [**DeviceToken**](DeviceToken.md)|  | 

### Return type

void (empty response body)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateAddress**
> Address updateAddress(id, addressPatch)

Change one of the caller's addresses

Re-geocodes the address on this request when any address field changes (FR-33.AC-2). 404 when the address is not the caller's; 422 geocode_no_match when the geocoder finds no match; 503 unavailable when the geocoder cannot be reached. 

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final String id = 38400000-8cf0-11bd-b23e-10b96e4ef00d; // String | 
final AddressPatch addressPatch = ; // AddressPatch | 

try {
    final response = api.updateAddress(id, addressPatch);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->updateAddress: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **String**|  | 
 **addressPatch** | [**AddressPatch**](AddressPatch.md)|  | 

### Return type

[**Address**](Address.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateMe**
> Me updateMe(mePatch)

Update the signed-in user's preferences

### Example
```dart
import 'package:simian_api/api.dart';
// TODO Configure API key authorization: appCheck
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKey = 'YOUR_API_KEY';
// uncomment below to setup prefix (e.g. Bearer) for API key, if needed
//defaultApiClient.getAuthentication<ApiKeyAuth>('appCheck').apiKeyPrefix = 'Bearer';

final api = SimianApi().getDefaultApi();
final MePatch mePatch = ; // MePatch | 

try {
    final response = api.updateMe(mePatch);
    print(response);
} catch on DioException (e) {
    print('Exception when calling DefaultApi->updateMe: $e\n');
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **mePatch** | [**MePatch**](MePatch.md)|  | 

### Return type

[**Me**](Me.md)

### Authorization

[appCheck](../README.md#appCheck), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


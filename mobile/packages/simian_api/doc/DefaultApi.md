# simian_api.api.DefaultApi

## Load the API package
```dart
import 'package:simian_api/api.dart';
```

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**deleteMe**](DefaultApi.md#deleteme) | **DELETE** /me | Delete the signed-in user&#39;s account
[**getConfig**](DefaultApi.md#getconfig) | **GET** /config | Client kill switches and rate limits (AD-15, ADR 0040)
[**getHealth**](DefaultApi.md#gethealth) | **GET** /healthz | Liveness probe
[**getMe**](DefaultApi.md#getme) | **GET** /me | The signed-in user&#39;s profile and preferences
[**getProduct**](DefaultApi.md#getproduct) | **GET** /products/{id} | One product with its full detail
[**getReady**](DefaultApi.md#getready) | **GET** /readyz | Readiness probe
[**listCategories**](DefaultApi.md#listcategories) | **GET** /categories | Categories with their subcategories
[**listCurrencies**](DefaultApi.md#listcurrencies) | **GET** /currencies | Exchange rates for the display currencies
[**listProducts**](DefaultApi.md#listproducts) | **GET** /products | One page of products, browsed by category or searched and filtered
[**registerDevice**](DefaultApi.md#registerdevice) | **POST** /me/devices | Register this device&#39;s push token for the signed-in user
[**unregisterDevice**](DefaultApi.md#unregisterdevice) | **POST** /me/devices/unregister | Remove this device&#39;s push token from the signed-in user
[**updateMe**](DefaultApi.md#updateme) | **PATCH** /me | Update the signed-in user&#39;s preferences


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


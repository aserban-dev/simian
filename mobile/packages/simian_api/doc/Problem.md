# simian_api.model.Problem

## Load the model package
```dart
import 'package:simian_api/api.dart';
```

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **String** |  | 
**title** | **String** |  | 
**status** | **int** |  | 
**code** | [**ProblemCode**](ProblemCode.md) |  | 
**fields** | **BuiltMap&lt;String, String&gt;** | Field name to reason code; present for validation_failed. | [optional] 
**requestId** | **String** | Present for internal errors. | [optional] 
**priceChange** | [**PriceChange**](PriceChange.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# simian_api.model.ProductSummary

## Load the model package
```dart
import 'package:simian_api/api.dart';
```

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**name** | **String** |  | 
**priceEurMinor** | **int** | Price to pay, in euro cents. | 
**originalPriceEurMinor** | **int** | Price before the discount; null when not discounted. | 
**discountPercentage** | **int** | Whole percent off; null when not discounted. | 
**ratingAverage** | **double** | Average rating; null when rating_count is 0. | 
**ratingCount** | **int** |  | 
**primaryImage** | [**CdnImage**](CdnImage.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



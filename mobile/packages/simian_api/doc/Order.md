# simian_api.model.Order

## Load the model package
```dart
import 'package:simian_api/api.dart';
```

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**number** | **String** | Human-readable order number. | 
**createdAt** | [**DateTime**](DateTime.md) |  | 
**processingAt** | [**DateTime**](DateTime.md) |  | 
**shippedAt** | [**DateTime**](DateTime.md) |  | 
**outForDeliveryAt** | [**DateTime**](DateTime.md) |  | 
**deliveredAt** | [**DateTime**](DateTime.md) |  | 
**currency** | [**Currency**](Currency.md) |  | 
**ratePpm** | **int** | EUR to currency rate in parts per million used at checkout (ADR 0030). | 
**totalDisplayMinor** | **int** | Total paid, in minor units of currency. | 
**address** | [**OrderAddress**](OrderAddress.md) |  | 
**origin** | [**Warehouse**](Warehouse.md) |  | 
**destination** | [**GeoPoint**](GeoPoint.md) |  | 
**lines** | [**BuiltList&lt;OrderLine&gt;**](OrderLine.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# simian_api.model.Review

## Load the model package
```dart
import 'package:simian_api/api.dart';
```

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**reviewerLabel** | **String** | Short display label of the reviewer. | 
**reviewerKey** | **String** | Opaque key, stable per reviewer: a keyed HMAC of the reviewer, never a user id. The app uses it to hide a reviewer on the device.  | 
**rating** | **int** |  | 
**comment** | **String** |  | 
**createdAt** | [**DateTime**](DateTime.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



import 'package:in_app_purchase/in_app_purchase.dart';

/// App Store adapter (AD-21 `tips_apple`). StoreKit 2 is the default of
/// `in_app_purchase_storekit` 0.4: purchases come from the SDK stream and
/// each one is finished with `completePurchase`. Call only when the gate is
/// open.
({
  Stream<List<PurchaseDetails>> purchases,
  Future<void> Function(PurchaseDetails purchase) finish,
})
appleTipStore() {
  final iap = InAppPurchase.instance;
  return (purchases: iap.purchaseStream, finish: iap.completePurchase);
}

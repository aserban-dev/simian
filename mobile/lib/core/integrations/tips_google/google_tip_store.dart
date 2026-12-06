import 'package:in_app_purchase/in_app_purchase.dart';
import 'package:in_app_purchase_android/billing_client_wrappers.dart';
import 'package:in_app_purchase_android/in_app_purchase_android.dart';

/// How long the launch-time owned-purchases query may take (C-8).
const restoreTimeout = Duration(seconds: 30);

/// Google Play adapter (AD-21 `tips_google`): a purchased tip is consumed;
/// a non-ok result throws so the listener does not thank it and Play
/// redelivers it. Other statuses are only completed through
/// `completePurchase`. Call only when the gate is open.
({
  Stream<List<PurchaseDetails>> purchases,
  Future<void> Function(PurchaseDetails purchase) finish,
})
googleTipStore() {
  final iap = InAppPurchase.instance;
  final addition = iap
      .getPlatformAddition<InAppPurchaseAndroidPlatformAddition>();
  // Play does not push purchases made while the app was closed: on listen,
  // query owned purchases so unconsumed tips arrive as `restored`.
  final purchases = Stream<List<PurchaseDetails>>.multi((out) {
    final sub = iap.purchaseStream.listen(
      out.add,
      onError: out.addError,
      onDone: out.close,
    );
    out.onCancel = sub.cancel;
    // Own timeout (C-8): a hung query only delays redelivery to next launch.
    iap.restorePurchases().timeout(restoreTimeout).catchError((Object _) {});
  });
  return (
    purchases: purchases,
    finish: (purchase) async {
      if (purchase.status != PurchaseStatus.purchased &&
          purchase.status != PurchaseStatus.restored) {
        return iap.completePurchase(purchase);
      }
      final result = await addition.consumePurchase(purchase);
      if (result.responseCode != BillingResponse.ok) {
        throw StateError('consume failed: ${result.responseCode}');
      }
    },
  );
}

/// Error codes the app maps to localised copy (AD-12): the contract's problem
/// `code` values, the transport failures `offline` and `unreachable`, the
/// client-side `storePurchaseFailed`, and `unknown` for any code the app does
/// not know.
enum AppErrorCode {
  unauthenticated('unauthenticated'),
  notFound('not_found'),
  validationFailed('validation_failed'),
  priceChanged('price_changed'),
  cardDeclined('card_declined'),
  geocodeNoMatch('geocode_no_match'),
  rateLimited('rate_limited'),
  integrityRequired('integrity_required'),
  unavailable('unavailable'),
  internal('internal'),
  offline(null),
  unreachable(null),
  storePurchaseFailed(null),
  unknown(null);

  const AppErrorCode(this.problemCode);

  /// The problem+json `code` on the wire; null for client-side codes.
  final String? problemCode;

  /// Maps a problem `code` to an [AppErrorCode]; unknown codes map to [unknown].
  static AppErrorCode fromProblemCode(String? code) =>
      values
          .where((c) => c.problemCode != null && c.problemCode == code)
          .firstOrNull ??
      unknown;
}

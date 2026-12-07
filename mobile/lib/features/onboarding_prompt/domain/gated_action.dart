/// The actions that need an account (FR-2), plus [seeOrders] for the guest
/// Orders tab. Each opens the account sheet with its own reason line.
enum GatedAction {
  addToBasket,
  saveToWishlist,

  /// Writing or reporting a review.
  writeReview,
  saveAddress,
  checkout,
  enableNotifications,

  /// Not an FR-2 action: the guest Orders tab's "Create an account".
  seeOrders,
}

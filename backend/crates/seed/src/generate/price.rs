//! Price synthesis: integer math only, so output is identical on every platform.

use super::rng::Rng;

/// Share of products (percent) that carry an original price.
const DISCOUNT_SHARE_PERCENT: usize = 25;

/// A price in `min..=max` (EUR minor units) biased low (squared uniform) and ending in
/// 49 or 99 cents. The band must be at least 300 wide and `min` at least 149.
pub fn price(rng: &mut Rng, min: i64, max: i64) -> i64 {
    const SCALE: i128 = 1_000_000;
    let u = rng.below(SCALE as usize) as i128;
    let raw = min as i128 + (max - min) as i128 * (u * u) / (SCALE * SCALE);
    let euros = raw / 100;
    let mut p = (euros * 100 + if rng.below(2) == 0 { 49 } else { 99 }) as i64;
    while p > max {
        p -= 50;
    }
    while p < min {
        p += 50;
    }
    p
}

/// `Some(original)` for about a quarter of products: `price` plus a 10-60% discount, rounded up.
pub fn original(rng: &mut Rng, price: i64) -> Option<i64> {
    if rng.below(100) >= DISCOUNT_SHARE_PERCENT {
        return None;
    }
    let pct = 10 + rng.below(51) as i64;
    let original = (price * 100 + (100 - pct) - 1) / (100 - pct);
    Some(original.max(price + 1))
}

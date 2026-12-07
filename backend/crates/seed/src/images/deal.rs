//! Dealing a subcategory's pool to its products (story 11-3, AC-1). Deterministic: product
//! `i` of the subcategory gets slot `k` = `pool[(i + k * ceil(n / 3)) mod n]`, with 1 primary
//! and 0 to 2 extras, the extras count being the first byte of the product id mod 3.

use uuid::Uuid;

/// Extra images of a product (0-2).
pub fn extras(product_id: &Uuid) -> usize {
    usize::from(product_id.as_bytes()[0] % 3)
}

/// Pool indexes of the product's images, primary first. `pool_len` must be at least 3.
pub fn slots(pool_len: usize, index: usize, product_id: &Uuid) -> Vec<usize> {
    let step = pool_len.div_ceil(3);
    (0..=extras(product_id))
        .map(|k| (index + k * step) % pool_len)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_distinct_deterministic_and_one_to_three() {
        for n in [30usize, 31, 45, 60] {
            for i in 0..200 {
                for b in 0..=255u8 {
                    let id = Uuid::from_bytes([b; 16]);
                    let s = slots(n, i, &id);
                    assert_eq!(s, slots(n, i, &id));
                    assert!((1..=3).contains(&s.len()));
                    let mut d = s.clone();
                    d.sort_unstable();
                    d.dedup();
                    assert_eq!(d.len(), s.len());
                    assert!(s.iter().all(|x| *x < n));
                }
            }
        }
    }
}

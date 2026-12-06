//! Display currencies and the one money conversion rule (AD-4, ADR 0030, FR-30, FR-31).
//!
//! Money is integer EUR minor units. A rate is `rate_ppm`: target-currency minor
//! units per EUR minor unit, times 1 000 000. This module is the only place in the
//! backend that may multiply by a rate (`tests/rate_use_lint.rs`, FR-31.AC-1).
//! Callers take a [`RateSource`], never the phase-1 constants (FR-31.AC-3).

const PPM: i128 = 1_000_000;

/// A display currency (the contract's `Currency` enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Currency {
    Eur,
    Usd,
    Gbp,
}

impl Currency {
    /// Every display currency, in the order `GET /currencies` lists them.
    pub const ALL: [Currency; 3] = [Currency::Eur, Currency::Usd, Currency::Gbp];

    /// ISO 4217 code as used on the wire.
    pub fn code(self) -> &'static str {
        match self {
            Currency::Eur => "EUR",
            Currency::Usd => "USD",
            Currency::Gbp => "GBP",
        }
    }

    /// Parses a wire code; `None` for anything else.
    pub fn parse(code: &str) -> Option<Currency> {
        Currency::ALL.into_iter().find(|c| c.code() == code)
    }
}

/// Exchange rate of one display currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    pub currency: Currency,
    pub rate_ppm: i64,
    pub minor_digits: u8,
}

/// Where rates come from. Phase 1 is [`FixedRates`]; a live source replaces it
/// without changing callers (FR-31.AC-3, NFR-M2).
pub trait RateSource: Send + Sync {
    fn rate(&self, currency: Currency) -> Rate;

    /// One rate per display currency, in [`Currency::ALL`] order.
    fn rates(&self) -> Vec<Rate> {
        Currency::ALL.into_iter().map(|c| self.rate(c)).collect()
    }
}

/// Phase-1 hardcoded rates; the only place the constants exist.
#[derive(Debug, Clone, Copy, Default)]
pub struct FixedRates;

impl RateSource for FixedRates {
    fn rate(&self, currency: Currency) -> Rate {
        let rate_ppm = match currency {
            Currency::Eur => 1_000_000,
            Currency::Usd => 1_100_000,
            Currency::Gbp => 850_000,
        };
        Rate {
            currency,
            rate_ppm,
            minor_digits: 2,
        }
    }
}

/// Converts one unit price: `round_half_away_from_zero(eur_minor * rate_ppm / 1e6)`.
/// No charm ending is re-applied (FR-30.AC-5). `None` when `rate_ppm` < 1 (the
/// contract's minimum, C-7) or the result overflows `i64`.
pub fn convert_unit(eur_minor: i64, rate_ppm: i64) -> Option<i64> {
    if rate_ppm < 1 {
        return None;
    }
    let n = i128::from(eur_minor) * i128::from(rate_ppm);
    let (q, r) = (n / PPM, n % PPM);
    let rounded = if r.abs() * 2 >= PPM {
        q + n.signum()
    } else {
        q
    };
    i64::try_from(rounded).ok()
}

/// A line is the converted unit price times the quantity.
pub fn convert_line(eur_minor: i64, quantity: i64, rate_ppm: i64) -> Option<i64> {
    convert_unit(eur_minor, rate_ppm)?.checked_mul(quantity)
}

/// A total is the sum of converted lines `(eur_minor, quantity)`.
pub fn convert_total(lines: &[(i64, i64)], rate_ppm: i64) -> Option<i64> {
    lines.iter().try_fold(0i64, |sum, &(eur_minor, quantity)| {
        sum.checked_add(convert_line(eur_minor, quantity, rate_ppm)?)
    })
}

/// Converts display-currency price filter bounds back to EUR minor units, widened:
/// `floor(min * 1e6 / rate_ppm)` and `ceil(max * 1e6 / rate_ppm)`. `None` when
/// `rate_ppm` is not positive or a result overflows `i64`.
pub fn filter_bounds_to_eur(min_minor: i64, max_minor: i64, rate_ppm: i64) -> Option<(i64, i64)> {
    if rate_ppm <= 0 {
        return None;
    }
    let r = i128::from(rate_ppm);
    let min = i128::from(min_minor) * PPM;
    let max = i128::from(max_minor) * PPM;
    let lo = min.div_euclid(r);
    let hi = max.div_euclid(r) + i128::from(max.rem_euclid(r) != 0);
    Some((i64::try_from(lo).ok()?, i64::try_from(hi).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn vectors() -> Value {
        serde_json::from_str(include_str!("../../../../openapi/currency-vectors.json"))
            .expect("valid vectors")
    }

    fn int(v: &Value, key: &str) -> i64 {
        v[key].as_i64().unwrap_or_else(|| panic!("{key} in {v}"))
    }

    fn list<'a>(v: &'a Value, key: &str) -> &'a Vec<Value> {
        v[key].as_array().unwrap_or_else(|| panic!("{key} array"))
    }

    #[test]
    fn ac1_phase_one_rates_are_eur_usd_gbp_constants() {
        let rates = FixedRates.rates();
        let got: Vec<_> = rates
            .iter()
            .map(|r| (r.currency.code(), r.rate_ppm, r.minor_digits))
            .collect();
        assert_eq!(
            got,
            [
                ("EUR", 1_000_000, 2),
                ("USD", 1_100_000, 2),
                ("GBP", 850_000, 2)
            ]
        );
    }

    #[test]
    fn ac1_currency_codes_parse_and_round_trip() {
        for c in Currency::ALL {
            assert_eq!(Currency::parse(c.code()), Some(c));
        }
        assert_eq!(Currency::parse("eur"), None);
        assert_eq!(Currency::parse("JPY"), None);
    }

    #[test]
    fn ac1_every_unit_vector_matches() {
        for v in list(&vectors(), "unit") {
            let got = convert_unit(int(v, "eur_minor"), int(v, "rate_ppm"));
            assert_eq!(got, Some(int(v, "expected")), "{}", v["name"]);
        }
    }

    #[test]
    fn ac1_every_line_vector_matches() {
        for v in list(&vectors(), "line") {
            let got = convert_line(int(v, "eur_minor"), int(v, "quantity"), int(v, "rate_ppm"));
            assert_eq!(got, Some(int(v, "expected")), "{}", v["name"]);
        }
    }

    #[test]
    fn ac1_every_total_vector_matches() {
        for v in list(&vectors(), "total") {
            let lines: Vec<(i64, i64)> = list(v, "lines")
                .iter()
                .map(|l| (int(l, "eur_minor"), int(l, "quantity")))
                .collect();
            let got = convert_total(&lines, int(v, "rate_ppm"));
            assert_eq!(got, Some(int(v, "expected")), "{}", v["name"]);
        }
    }

    #[test]
    fn ac1_every_filter_bound_vector_matches() {
        for v in list(&vectors(), "filter_bounds") {
            let got =
                filter_bounds_to_eur(int(v, "min_minor"), int(v, "max_minor"), int(v, "rate_ppm"));
            assert_eq!(
                got,
                Some((int(v, "eur_min"), int(v, "eur_max"))),
                "{}",
                v["name"]
            );
        }
    }

    #[test]
    fn ac4_rounds_half_away_from_zero_without_charm_ending() {
        let gbp = FixedRates.rate(Currency::Gbp).rate_ppm;
        let usd = FixedRates.rate(Currency::Usd).rate_ppm;
        assert_eq!(convert_unit(199, gbp), Some(169));
        assert_eq!(convert_unit(5, usd), Some(6));
        assert_eq!(convert_unit(-5, usd), Some(-6));
        assert_eq!(convert_unit(4, usd), Some(4));
        assert_eq!(convert_total(&[(199, 3), (5, 2)], usd), Some(669));
        assert_eq!(filter_bounds_to_eur(1000, 5000, usd), Some((909, 4546)));
    }

    #[test]
    fn ac4_overflow_is_none_not_a_panic() {
        assert_eq!(convert_unit(i64::MAX, 2_000_000), None);
        assert_eq!(convert_unit(i64::MAX, 1_000_000), Some(i64::MAX));
        assert_eq!(convert_line(i64::MAX / 2, 3, 1_000_000), None);
        assert_eq!(convert_total(&[(i64::MAX, 1), (1, 1)], 1_000_000), None);
        assert_eq!(filter_bounds_to_eur(0, i64::MAX, 500_000), None);
        assert_eq!(filter_bounds_to_eur(0, 1, 0), None);
    }

    #[test]
    fn ac4_rate_below_one_ppm_is_rejected() {
        for rate in [0, -1, -1_100_000] {
            assert_eq!(convert_unit(199, rate), None);
            assert_eq!(convert_line(199, 2, rate), None);
            assert_eq!(convert_total(&[(199, 1)], rate), None);
            assert_eq!(filter_bounds_to_eur(0, 100, rate), None);
        }
        assert_eq!(convert_unit(1_000_000, 1), Some(1));
    }
}

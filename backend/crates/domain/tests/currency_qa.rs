//! Story 3-3 QA expansion (T-1): guards that the shared vectors cannot pass
//! vacuously, an independent reference check of the AD-4 per-unit rule, and the
//! no-charm rule over every `.99` price (FR-30.AC-5, FR-31.AC-2, FR-31.AC-3).

use serde_json::Value;
use simian_domain::currency::{
    Currency, FixedRates, Rate, RateSource, convert_line, convert_total, convert_unit,
    filter_bounds_to_eur,
};

fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../openapi/currency-vectors.json"))
        .expect("valid vectors")
}

/// Independent reference for non-negative amounts: round half up of
/// `n / 1e6` is `floor((2n + 1e6) / 2e6)`.
fn reference_unit(eur_minor: i64, rate_ppm: i64) -> i64 {
    let n = i128::from(eur_minor) * i128::from(rate_ppm);
    i64::try_from((2 * n + 1_000_000) / 2_000_000).expect("fits")
}

#[test]
fn ac1_vectors_file_has_every_section_and_none_is_empty() {
    let v = vectors();
    assert_eq!(v["version"], 1, "vectors version");
    for (section, keys) in [
        ("unit", &["name", "eur_minor", "rate_ppm", "expected"][..]),
        (
            "line",
            &["name", "eur_minor", "quantity", "rate_ppm", "expected"],
        ),
        ("total", &["name", "lines", "rate_ppm", "expected"]),
        (
            "filter_bounds",
            &[
                "name",
                "min_minor",
                "max_minor",
                "rate_ppm",
                "eur_min",
                "eur_max",
            ],
        ),
    ] {
        let list = v[section]
            .as_array()
            .unwrap_or_else(|| panic!("{section} array"));
        assert!(!list.is_empty(), "{section} has no vectors");
        for item in list {
            for key in keys {
                assert!(
                    !item[*key].is_null(),
                    "{section} vector lacks {key}: {item}"
                );
            }
        }
    }
}

#[test]
fn ac1_vectors_cover_every_phase_one_rate() {
    let v = vectors();
    let used: Vec<i64> = ["unit", "line", "total", "filter_bounds"]
        .iter()
        .flat_map(|s| v[*s].as_array().expect("array").clone())
        .filter_map(|item| item["rate_ppm"].as_i64())
        .collect();
    for rate in FixedRates.rates() {
        assert!(
            used.contains(&rate.rate_ppm),
            "no vector uses the {} rate {}",
            rate.currency.code(),
            rate.rate_ppm
        );
    }
}

#[test]
fn ac1_unit_rule_matches_an_independent_reference() {
    for rate in FixedRates.rates() {
        for eur_minor in 0..=20_000 {
            assert_eq!(
                convert_unit(eur_minor, rate.rate_ppm),
                Some(reference_unit(eur_minor, rate.rate_ppm)),
                "{} {eur_minor}",
                rate.currency.code()
            );
        }
    }
}

#[test]
fn ac1_negative_amounts_mirror_positive_ones() {
    for rate in FixedRates.rates() {
        for eur_minor in 0..=5_000 {
            assert_eq!(
                convert_unit(-eur_minor, rate.rate_ppm),
                convert_unit(eur_minor, rate.rate_ppm).map(|x| -x),
                "{} {eur_minor}",
                rate.currency.code()
            );
        }
    }
}

#[test]
fn ac1_eur_rate_is_the_identity() {
    let eur = FixedRates.rate(Currency::Eur).rate_ppm;
    for eur_minor in [0, 1, 99, 199, 1_999, 999_999_999_999] {
        assert_eq!(convert_unit(eur_minor, eur), Some(eur_minor));
        assert_eq!(
            filter_bounds_to_eur(eur_minor, eur_minor, eur),
            Some((eur_minor, eur_minor))
        );
    }
}

#[test]
fn ac4_line_rounds_the_unit_before_multiplying() {
    let usd = FixedRates.rate(Currency::Usd).rate_ppm;
    // 5 EUR-minor -> 5.5 -> 6 USD-minor per unit; 10 units is 60, not round(55) = 55.
    assert_eq!(convert_line(5, 10, usd), Some(60));
    assert_eq!(convert_total(&[(5, 10), (5, 10)], usd), Some(120));
    assert_eq!(convert_total(&[], usd), Some(0));
}

#[test]
fn ac4_no_charm_ending_is_reapplied_to_99_prices() {
    for rate in FixedRates.rates() {
        if rate.currency == Currency::Eur {
            continue;
        }
        let mut non_charm = 0;
        for euros in 0..100 {
            let eur_minor = euros * 100 + 99;
            let got = convert_unit(eur_minor, rate.rate_ppm).expect("fits");
            assert_eq!(got, reference_unit(eur_minor, rate.rate_ppm));
            if got % 100 != 99 {
                non_charm += 1;
            }
        }
        assert!(
            non_charm > 0,
            "{} conversions all end in .99: a charm ending was re-applied",
            rate.currency.code()
        );
    }
}

#[test]
fn ac4_filter_bounds_widen_so_every_displayed_price_in_range_matches() {
    // A product whose converted price lies within [min, max] must have an EUR
    // price inside the widened EUR bounds.
    for rate in FixedRates.rates() {
        let (min, max) = (1_000, 5_000);
        let (lo, hi) = filter_bounds_to_eur(min, max, rate.rate_ppm).expect("bounds");
        for eur_minor in 0..=10_000 {
            let shown = convert_unit(eur_minor, rate.rate_ppm).expect("fits");
            if (min..=max).contains(&shown) {
                assert!(
                    (lo..=hi).contains(&eur_minor),
                    "{} {eur_minor} shows {shown} but is outside [{lo}, {hi}]",
                    rate.currency.code()
                );
            }
        }
    }
}

struct Doubled;

impl RateSource for Doubled {
    fn rate(&self, currency: Currency) -> Rate {
        Rate {
            currency,
            rate_ppm: 2_000_000,
            minor_digits: 2,
        }
    }
}

fn price_in(source: &dyn RateSource, eur_minor: i64, currency: Currency) -> Option<i64> {
    convert_unit(eur_minor, source.rate(currency).rate_ppm)
}

#[test]
fn ac3_a_live_source_replaces_the_constants_without_changing_callers() {
    assert_eq!(price_in(&FixedRates, 100, Currency::Usd), Some(110));
    assert_eq!(price_in(&Doubled, 100, Currency::Usd), Some(200));
    let codes: Vec<_> = Doubled.rates().iter().map(|r| r.currency.code()).collect();
    assert_eq!(codes, ["EUR", "USD", "GBP"]);
}

//! Story 11-1: the deterministic catalogue generator. No database needed.

use std::collections::{HashMap, HashSet};

use serde_json::Value;
use simian_seed::generate::{
    BLOCKLIST_TXT, Blocklist, MAX_PRODUCTS, MIN_PRODUCTS, TEMPLATES_JSON, generate, generate_from,
};
use simian_store::catalogue::{CatalogueSeed, ProductSeed};

type Pool<'a> = (Vec<String>, Vec<&'a str>, Vec<&'a str>, Vec<&'a str>);

fn templates() -> Value {
    serde_json::from_str(TEMPLATES_JSON).unwrap()
}

fn subs(t: &Value) -> Vec<&Value> {
    t["categories"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["subcategories"].as_array().unwrap())
        .collect()
}

fn strings<'a>(v: &'a Value, key: &str, lang: &str) -> Vec<&'a str> {
    v[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x[lang].as_str().unwrap())
        .collect()
}

fn catalogue() -> CatalogueSeed {
    generate().expect("committed templates generate")
}

#[test]
fn ac1_generates_2000_to_5000_products_in_8_top_level_categories() {
    let c = catalogue();
    assert!((MIN_PRODUCTS..=MAX_PRODUCTS).contains(&c.products.len()));
    let tops: Vec<_> = c
        .categories
        .iter()
        .filter(|x| x.parent_id.is_none())
        .collect();
    assert_eq!(tops.len(), 8);
    let top_ids: HashSet<_> = tops.iter().map(|x| x.id).collect();
    let leaves: HashSet<_> = c
        .categories
        .iter()
        .filter(|x| x.parent_id.is_some_and(|p| top_ids.contains(&p)))
        .map(|x| x.id)
        .collect();
    assert_eq!(c.categories.len(), tops.len() + leaves.len());
    assert!(c.products.iter().all(|p| leaves.contains(&p.category_id)));
    let ids: HashSet<_> = c.products.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), c.products.len());
}

#[test]
fn ac1_no_category_is_food_groceries_or_vehicle() {
    for c in &catalogue().categories {
        for name in [&c.name_en, &c.name_es] {
            let n = name.to_lowercase();
            for bad in ["food", "grocer", "vehicle", "motorcycle", "comida"] {
                assert!(!n.contains(bad), "{name}");
            }
        }
    }
    let raw = TEMPLATES_JSON.to_lowercase();
    for bad in ["\"groceries", "\"vehicle", "\"motorcycle"] {
        assert!(!raw.contains(bad));
    }
}

#[test]
fn ac2_titles_have_attribute_material_item_and_variant_in_both_languages() {
    let t = templates();
    let mut pools: Vec<Pool> = Vec::new();
    for s in subs(&t) {
        let attrs = strings(s, "attributes", "en")
            .into_iter()
            .map(|a| a.to_lowercase())
            .collect();
        pools.push((
            attrs,
            strings(s, "materials", "en"),
            strings(s, "items", "en"),
            strings(s, "variants", "en"),
        ));
    }
    for p in &catalogue().products {
        let (head, variant) = p.title_en.rsplit_once(", ").expect("variant part");
        let ok = pools.iter().any(|(attrs, mats, items, vars)| {
            vars.contains(&variant)
                && items.iter().any(|i| {
                    head.strip_suffix(i).is_some_and(|rest| {
                        let rest = rest.trim_end().to_lowercase();
                        attrs.iter().any(|a| {
                            rest.strip_prefix(a.as_str())
                                .is_some_and(|m| mats.contains(&m.trim()))
                        })
                    })
                })
        });
        assert!(ok, "{}", p.title_en);
        assert!(
            p.title_es.contains(" de ") && p.title_es.contains(", "),
            "{}",
            p.title_es
        );
        for text in [
            &p.title_en,
            &p.title_es,
            &p.description_en,
            &p.description_es,
        ] {
            assert!(!text.trim().is_empty());
            assert!(!text.contains('{') && !text.contains('}'), "{text}");
        }
    }
}

#[test]
fn ac2_no_text_matches_the_blocklist_and_the_matcher_is_whole_word() {
    let b = Blocklist::parse(BLOCKLIST_TXT);
    for p in &catalogue().products {
        for text in [
            &p.title_en,
            &p.title_es,
            &p.description_en,
            &p.description_es,
        ] {
            assert!(!b.matches(text), "{text}");
        }
    }
    let b = Blocklist::parse("# c\nnike\nnew balance\n");
    assert!(b.matches("A NIKE shirt"));
    assert!(b.matches("the New  Balance sneaker"));
    assert!(!b.matches("a nikeish shirt"));
    assert!(!b.matches("new and balanced"));
}

fn band_of(t: &Value) -> HashMap<String, (i64, i64)> {
    subs(t)
        .into_iter()
        .map(|s| {
            let b = &s["band"];
            (
                s["slug"].as_str().unwrap().to_owned(),
                (
                    b["min_eur_minor"].as_i64().unwrap(),
                    b["max_eur_minor"].as_i64().unwrap(),
                ),
            )
        })
        .collect()
}

#[test]
fn ac3_prices_are_in_band_end_49_or_99_and_bias_low() {
    let t = templates();
    let bands = band_of(&t);
    let c = catalogue();
    let slug_of: HashMap<_, _> = c
        .categories
        .iter()
        .filter(|x| x.parent_id.is_some())
        .map(|x| x.id)
        .zip(subs(&t).iter().map(|s| s["slug"].as_str().unwrap()))
        .collect();
    let mut below_mid = 0usize;
    for p in &c.products {
        let (lo, hi) = bands[slug_of[&p.category_id]];
        assert!(
            (lo..=hi).contains(&p.price_eur_minor),
            "{}",
            p.price_eur_minor
        );
        assert!([49, 99].contains(&(p.price_eur_minor % 100)));
        if p.price_eur_minor <= (lo + hi) / 2 {
            below_mid += 1;
        }
    }
    assert!(below_mid * 2 > c.products.len(), "median in lower half");
}

#[test]
fn ac3_some_but_not_all_products_have_an_original_price_and_no_ratings() {
    let c = catalogue();
    let with: Vec<&ProductSeed> = c
        .products
        .iter()
        .filter(|p| p.original_price_eur_minor.is_some())
        .collect();
    assert!(!with.is_empty() && with.len() < c.products.len());
    let share = with.len() * 100 / c.products.len();
    assert!((15..=35).contains(&share), "share {share}");
    for p in &with {
        let o = p.original_price_eur_minor.unwrap();
        assert!(o > p.price_eur_minor);
        let discount = (o - p.price_eur_minor) * 100 / o;
        assert!((9..=61).contains(&discount), "discount {discount}");
    }
    assert!(
        c.products
            .iter()
            .all(|p| p.rating_count == 0 && p.rating_average.is_none() && p.images.is_empty())
    );
}

#[test]
fn ac3_two_runs_are_equal_and_render_identically() {
    let (a, b) = (catalogue(), catalogue());
    assert_eq!(a, b);
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

#[test]
fn ac3_a_product_depends_only_on_its_id_and_the_templates() {
    let base = catalogue();
    // Dropping the last subcategory's count to 71 removes one product and changes no other.
    let mut t = templates();
    let last = t["categories"].as_array().unwrap().len() - 1;
    let subs_n = t["categories"][last]["subcategories"]
        .as_array()
        .unwrap()
        .len()
        - 1;
    let n = t["categories"][last]["subcategories"][subs_n]["count"]
        .as_u64()
        .unwrap();
    t["categories"][last]["subcategories"][subs_n]["count"] = Value::from(n - 1);
    let fewer = generate_from(&t.to_string(), BLOCKLIST_TXT).unwrap();
    assert_eq!(fewer.products.len() + 1, base.products.len());
    let by_id: HashMap<_, _> = base.products.iter().map(|p| (p.id, p)).collect();
    for p in &fewer.products {
        assert_eq!(by_id[&p.id], p);
    }
}

#[test]
fn ac4_no_third_party_dataset_is_named() {
    for text in [TEMPLATES_JSON, BLOCKLIST_TXT] {
        let l = text.to_lowercase();
        assert!(!l.contains("dummyjson") && !l.contains("fakestore"));
    }
    let c = catalogue();
    let l = format!("{c:?}").to_lowercase();
    assert!(!l.contains("dummyjson") && !l.contains("fakestore") && !l.contains("http"));
}

fn code(r: Result<CatalogueSeed, simian_seed::generate::GenerateError>) -> String {
    let e = r.expect_err("must fail");
    assert_eq!(e.code(), "generate_invalid");
    e.to_string()
}

#[test]
fn ac2_a_brand_in_a_template_entry_is_rejected_naming_the_entry() {
    let t = TEMPLATES_JSON.replacen("\"shirt\"", "\"Nike shirt\"", 1);
    let msg = code(generate_from(&t, BLOCKLIST_TXT));
    assert!(msg.contains("brand in gen-clothing-tops item"), "{msg}");
}

#[test]
fn ac1_an_excluded_category_is_rejected() {
    let t = TEMPLATES_JSON.replacen("gen-sport\"", "groceries\"", 1);
    code(generate_from(&t, BLOCKLIST_TXT));
    let t = TEMPLATES_JSON.replacen("\"Home\"", "\"Food\"", 1);
    code(generate_from(&t, BLOCKLIST_TXT));
}

#[test]
fn ac1_a_total_outside_the_range_is_rejected() {
    // 32 subcategories: 62 each sum to 1,984 and 157 each to 5,024.
    for count in [62, 157] {
        let mut t = templates();
        for c in t["categories"].as_array_mut().unwrap() {
            for s in c["subcategories"].as_array_mut().unwrap() {
                s["count"] = Value::from(count);
            }
        }
        code(generate_from(&t.to_string(), BLOCKLIST_TXT));
    }
}

#[test]
fn ac1_invalid_json_is_rejected() {
    code(generate_from("{", BLOCKLIST_TXT));
}

#[test]
fn ac2_an_attribute_repeating_an_item_word_is_rejected() {
    let mut t = templates();
    let sub = &mut t["categories"][0]["subcategories"][0];
    let word = sub["items"][0]["en"]
        .as_str()
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_owned();
    sub["attributes"][0]["en"] = Value::from(word);
    let msg = code(generate_from(&t.to_string(), BLOCKLIST_TXT));
    assert!(msg.contains("attribute repeats an item word"), "{msg}");
}

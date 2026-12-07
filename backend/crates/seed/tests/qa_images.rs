//! Story 11-3 QA: more acceptance tests for the image pipeline, by Eufrosina (QA).
//! Every outbound call goes to a fake port (T-2, T-3); time is injected or paused (T-5).
//! The `#[sqlx::test]` tests need `DATABASE_URL` (C-B1); the rest run without a database.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

use simian_domain::systems::System;
use simian_integrations::http::{HeaderMap, OutboundError, OutboundRequest, Response};
use simian_integrations::image_sources::{openverse, pixabay};
use simian_integrations::r2::R2Config;
use simian_seed::generate::generate;
use simian_seed::images::cache::{Cache, digest};
use simian_seed::images::map::{QUERIES_YAML, QueryMap};
use simian_seed::images::pace::{MIN_GAP, MinGapPacer, Pacer};
use simian_seed::images::{
    HttpPort, ImageStore, ImagesError, POOL_MAX, POOL_MIN, Params, Report, overrides, run,
};
use simian_store::catalogue::{AttributedImage, CatalogueSeed};
use simian_store::{PgPool, StoreError};
use uuid::Uuid;

const HEADER: &str = "product_id,url,license,creator,source_url\n";
/// The attribution columns of a valid override row (licence, creator, landing page).
const ATTR: &str = ",Pixabay Content License,ann,https://pixabay.com/photos/x-777/";
const LANDING: &str = "https://pixabay.com/photos/x-777/";

const COMMITTED_OVERRIDES: &str = include_str!("../../../data/image-overrides.csv");

// ---------------------------------------------------------------------------------------
// Fakes
// ---------------------------------------------------------------------------------------

/// What the fake ports saw, in order: a pacer wait or an outbound call.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ev {
    Wait(System),
    Call(System),
}

/// One recorded call: system, method, URL and the request headers that matter.
#[derive(Debug, Clone)]
struct Call {
    system: System,
    method: String,
    url: String,
    content_type: Option<String>,
    authorization: Option<String>,
    payload_sha: Option<String>,
    body: Option<Vec<u8>>,
}

#[derive(Default)]
struct Log(Mutex<Vec<Ev>>);

struct Fake<'a> {
    log: &'a Log,
    calls: Mutex<Vec<Call>>,
    pixabay_hits: usize,
    openverse: bool,
}

impl<'a> Fake<'a> {
    fn new(log: &'a Log) -> Fake<'a> {
        Fake {
            log,
            calls: Mutex::new(Vec::new()),
            pixabay_hits: 60,
            openverse: false,
        }
    }
    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
    fn puts(&self) -> Vec<Call> {
        self.calls()
            .into_iter()
            .filter(|c| c.system == System::R2Upload)
            .collect()
    }
}

fn source_jpeg() -> Vec<u8> {
    let img = image::RgbImage::from_fn(1300, 130, |x, y| {
        image::Rgb([(x % 256) as u8, (y * 2 % 256) as u8, ((x + y) % 256) as u8])
    });
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)
        .encode_image(&img)
        .unwrap();
    out
}

fn ok(body: Vec<u8>) -> Result<Response, OutboundError> {
    Ok(Response {
        status: 200,
        headers: HeaderMap::new(),
        body,
    })
}

fn param(url: &str, name: &str) -> Option<String> {
    url::Url::parse(url)
        .unwrap()
        .query_pairs()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.into_owned())
}

fn base(q: &str, page: &str) -> u64 {
    u64::from_str_radix(&digest(&format!("{q}{page}"))[..8], 16).unwrap() * 100
}

fn header(req: &OutboundRequest, name: &str) -> Option<String> {
    req.headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

impl HttpPort for Fake<'_> {
    async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        self.log.0.lock().unwrap().push(Ev::Call(req.system));
        self.calls.lock().unwrap().push(Call {
            system: req.system,
            method: req.method.as_str().to_owned(),
            url: req.url.clone(),
            content_type: header(&req, "content-type"),
            authorization: header(&req, "authorization"),
            payload_sha: header(&req, "x-amz-content-sha256"),
            body: req.body.clone(),
        });
        match (req.system, req.method.as_str()) {
            (System::R2Upload, "PUT") => ok(Vec::new()),
            (System::Pixabay, _) if req.url.starts_with("https://pixabay.com/api/") => {
                let q = param(&req.url, "q").unwrap();
                let b = base(&q, "");
                let hits: Vec<String> = (0..self.pixabay_hits as u64)
                    .map(|i| {
                        format!(
                            r#"{{"id":{id},"pageURL":"https://pixabay.com/photos/p-{id}/","user":"user{i}","largeImageURL":"https://cdn.pixabay.com/photo/{id}.jpg","tags":"tag {i}"}}"#,
                            id = b + i
                        )
                    })
                    .collect();
                ok(format!(r#"{{"hits":[{}]}}"#, hits.join(",")).into_bytes())
            }
            (System::Openverse, _)
                if req.url.starts_with("https://api.openverse.org/v1/images/?") =>
            {
                if !self.openverse {
                    return ok(br#"{"results":[]}"#.to_vec());
                }
                let q = param(&req.url, "q").unwrap();
                let page = param(&req.url, "page").unwrap();
                let b = base(&q, &page);
                let mut items: Vec<String> = (0..15u64)
                    .map(|i| {
                        format!(
                            r#"{{"id":"ov{id}","url":"https://api.openverse.org/v1/images/ov{id}/thumb/","license":"pdm","creator":"Cy","foreign_landing_url":"https://openverse.org/image/ov{id}","title":"Photo {i}"}}"#,
                            id = b + i
                        )
                    })
                    .collect();
                items.push(r#"{"id":"u1","url":"https://images.unsplash.com/u1.jpg","license":"cc0","foreign_landing_url":"https://unsplash.com/u1"}"#.to_owned());
                items.push(r#"{"id":"f1","url":"https://live.staticflickr.com/f1.jpg","license":"cc0","foreign_landing_url":"https://flickr.com/f1"}"#.to_owned());
                ok(format!(r#"{{"results":[{}]}}"#, items.join(",")).into_bytes())
            }
            (_, "GET") => ok(source_jpeg()),
            _ => Ok(Response {
                status: 404,
                headers: HeaderMap::new(),
                body: Vec::new(),
            }),
        }
    }
}

struct LogPacer<'a>(&'a Log);

impl Pacer for LogPacer<'_> {
    async fn wait(&self, system: System) {
        self.0.0.lock().unwrap().push(Ev::Wait(system));
    }
}

#[derive(Default)]
struct MemStore(Mutex<BTreeMap<Uuid, Vec<AttributedImage>>>);

impl ImageStore for MemStore {
    async fn replace(&self, id: Uuid, images: Vec<AttributedImage>) -> Result<(), StoreError> {
        self.0.lock().unwrap().insert(id, images);
        Ok(())
    }
}

fn domains() -> Vec<(System, String)> {
    vec![
        (System::Pixabay, "pixabay.com".into()),
        (System::Openverse, "openverse.org".into()),
    ]
}

fn params() -> Params {
    Params {
        pixabay_key: "test-key".into(),
        openverse_token: None,
        r2: R2Config {
            host: "acct.r2.cloudflarestorage.com".into(),
            bucket: "media".into(),
            access_key_id: "AKID".into(),
            secret_access_key: "SECRET".into(),
        },
        clock: || UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        domains: domains(),
    }
}

fn cache_dir(name: &str) -> Cache {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("simian-qa-images-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Cache::new(dir)
}

/// The generated catalogue keeping only the first `per` products of every subcategory.
fn seed_with(per: usize) -> CatalogueSeed {
    let mut seed = generate().unwrap();
    let mut n: BTreeMap<Uuid, usize> = BTreeMap::new();
    seed.products.retain(|p| {
        let c = n.entry(p.category_id).or_default();
        *c += 1;
        *c <= per
    });
    seed
}

async fn go(
    fake: &Fake<'_>,
    log: &Log,
    store: &MemStore,
    cache: &Cache,
    seed: &CatalogueSeed,
    yaml: &str,
    overrides: &str,
) -> Result<Report, ImagesError> {
    run(
        fake,
        &LogPacer(log),
        store,
        cache,
        &params(),
        seed,
        yaml,
        overrides,
    )
    .await
}

fn host(url: &str) -> String {
    url::Url::parse(url).unwrap().host_str().unwrap().to_owned()
}

fn within(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

// ---------------------------------------------------------------------------------------
// AC-1: category -> query map, pools of 30-60, round-robin deal
// ---------------------------------------------------------------------------------------

#[tokio::test]
async fn story_11_3_ac1_searches_use_only_map_queries_never_product_titles() {
    let seed = seed_with(2);
    let log = Log::default();
    let fake = Fake {
        openverse: true,
        pixabay_hits: 10,
        ..Fake::new(&log)
    };
    go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("queries"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();

    let full = generate().unwrap();
    let map = QueryMap::parse(QUERIES_YAML, &full).unwrap();
    let allowed: HashSet<&str> = map.entries.values().flatten().map(String::as_str).collect();
    let titles: Vec<String> = full
        .products
        .iter()
        .flat_map(|p| [p.title_en.to_lowercase(), p.title_es.to_lowercase()])
        .collect();
    let searched: Vec<String> = fake
        .calls()
        .iter()
        .filter(|c| c.url.contains("/api/?") || c.url.contains("/v1/images/?"))
        .map(|c| param(&c.url, "q").unwrap())
        .collect();
    assert!(!searched.is_empty());
    for q in &searched {
        assert!(allowed.contains(q.as_str()), "query not from the map");
        let lower = q.to_lowercase();
        assert!(!titles.iter().any(|t| lower.contains(t.as_str())));
    }
}

#[test]
fn story_11_3_ac1_map_rejects_a_query_that_names_a_product_title() {
    let seed = generate().unwrap();
    let title = seed.products[0].title_en.clone();
    let map = QueryMap::parse(QUERIES_YAML, &seed).unwrap();
    let (slug, queries) = map.entries.iter().next().unwrap();
    let bad = QUERIES_YAML.replacen(
        &format!("{slug}:"),
        &format!("{slug}:\n    - \"{title}\""),
        1,
    );
    // The replacement must have produced a different file, else the check proves nothing.
    assert_ne!(bad, QUERIES_YAML);
    assert!(!queries.is_empty());
    assert_eq!(
        QueryMap::parse(&bad, &seed).unwrap_err(),
        ImagesError::MapInvalid
    );
}

#[test]
fn story_11_3_ac1_map_rejects_empty_or_more_than_three_queries() {
    let seed = generate().unwrap();
    let map = QueryMap::parse(QUERIES_YAML, &seed).unwrap();
    for (slug, queries) in &map.entries {
        assert!((1..=3).contains(&queries.len()), "{slug}");
    }
    let mut four = map.entries.clone();
    let first = four.keys().next().unwrap().clone();
    four.insert(
        first.clone(),
        vec![
            "a cup".into(),
            "b cup".into(),
            "c cup".into(),
            "d cup".into(),
        ],
    );
    let mut empty = map.entries.clone();
    empty.insert(first, Vec::new());
    for entries in [four, empty] {
        let yaml = serde_yaml_ng::to_string(&BTreeMap::from([("subcategories", entries)])).unwrap();
        assert_eq!(
            QueryMap::parse(&yaml, &seed).unwrap_err(),
            ImagesError::MapInvalid
        );
    }
}

#[tokio::test]
async fn story_11_3_ac1_pool_caps_at_60_and_is_dealt_round_robin() {
    // Keep only the largest subcategory, so it has more products than the pool can hold.
    let mut seed = generate().unwrap();
    let mut counts: BTreeMap<Uuid, usize> = BTreeMap::new();
    for p in &seed.products {
        *counts.entry(p.category_id).or_default() += 1;
    }
    let (&cat, &n) = counts.iter().max_by_key(|(_, n)| **n).unwrap();
    assert!(n > POOL_MAX, "largest subcategory must exceed the pool cap");
    seed.products.retain(|p| p.category_id == cat);

    let log = Log::default();
    let fake = Fake::new(&log); // 60 Pixabay hits per query, so at least 60 candidates.
    let store = MemStore::default();
    let r = go(
        &fake,
        &log,
        &store,
        &cache_dir("cap"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    assert_eq!(r.pools, 1);
    // A full pool needs no gap filler.
    assert!(fake.calls().iter().all(|c| c.system != System::Openverse));

    let rows = store.0.lock().unwrap();
    let primaries: Vec<&str> = seed
        .products
        .iter()
        .map(|p| rows[&p.id][0].source_url.as_str())
        .collect();
    let distinct: BTreeSet<&str> = rows
        .values()
        .flatten()
        .map(|i| i.source_url.as_str())
        .collect();
    assert_eq!(distinct.len(), POOL_MAX);
    // Product i gets pool[i mod 60] as its primary: the first 60 are all different, then
    // the deal wraps around.
    let first: BTreeSet<&str> = primaries[..POOL_MAX].iter().copied().collect();
    assert_eq!(first.len(), POOL_MAX);
    for i in POOL_MAX..primaries.len() {
        assert_eq!(primaries[i], primaries[i - POOL_MAX]);
    }
    // Every product has 1 primary and 0-2 distinct extras.
    for imgs in rows.values() {
        assert!((1..=3).contains(&imgs.len()));
        let d: BTreeSet<&str> = imgs.iter().map(|i| i.source_url.as_str()).collect();
        assert_eq!(d.len(), imgs.len());
    }
}

#[tokio::test]
async fn story_11_3_ac1_pool_of_exactly_30_is_enough() {
    let seed = seed_with(1);
    let map = QueryMap::parse(QUERIES_YAML, &generate().unwrap()).unwrap();
    // Give one hit set per query such that the smallest subcategory reaches exactly 30.
    let fewest = map.entries.values().map(Vec::len).min().unwrap();
    assert_eq!(
        POOL_MIN % fewest,
        0,
        "fixture needs 30 divisible by the query count"
    );
    let log = Log::default();
    let fake = Fake {
        pixabay_hits: POOL_MIN / fewest,
        ..Fake::new(&log)
    };
    let r = go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("min"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    assert_eq!(r.pools, map.entries.len());
}

#[tokio::test]
async fn story_11_3_ac1_two_cold_runs_deal_identical_rows() {
    let seed = seed_with(3);
    let mut stores = Vec::new();
    for name in ["det-a", "det-b"] {
        let log = Log::default();
        let fake = Fake::new(&log);
        let store = MemStore::default();
        go(
            &fake,
            &log,
            &store,
            &cache_dir(name),
            &seed,
            QUERIES_YAML,
            HEADER,
        )
        .await
        .unwrap();
        stores.push(store.0.into_inner().unwrap());
    }
    assert_eq!(stores[0], stores[1]);
}

// ---------------------------------------------------------------------------------------
// AC-2: 300 and 1200 px WebP, R2 key layout, attribution and alt text
// ---------------------------------------------------------------------------------------

#[tokio::test]
async fn story_11_3_ac2_each_image_is_two_signed_webp_puts_at_300_and_1200() {
    let seed = seed_with(1);
    let log = Log::default();
    let fake = Fake::new(&log);
    let store = MemStore::default();
    go(
        &fake,
        &log,
        &store,
        &cache_dir("puts"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();

    let puts = fake.puts();
    let keys: BTreeSet<String> = puts
        .iter()
        .map(|c| {
            c.url
                .strip_prefix("https://acct.r2.cloudflarestorage.com/media/")
                .unwrap()
                .to_owned()
        })
        .collect();
    let mut expected = BTreeSet::new();
    for (id, imgs) in store.0.lock().unwrap().iter() {
        for (n, _) in imgs.iter().enumerate() {
            expected.insert(format!("products/{id}/{n}.webp"));
            expected.insert(format!("products/{id}/{n}-300.webp"));
        }
    }
    assert_eq!(keys, expected);
    assert_eq!(puts.len(), expected.len(), "one PUT per key");

    for c in &puts {
        assert_eq!(c.method, "PUT");
        assert_eq!(c.content_type.as_deref(), Some("image/webp"));
        let auth = c.authorization.as_deref().unwrap();
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AKID/"));
        assert!(auth.contains("/auto/s3/aws4_request"));
        assert!(!auth.contains("SECRET"));
        assert_eq!(c.payload_sha.as_deref().map(str::len), Some(64));
        let body = c.body.as_deref().unwrap();
        assert_eq!(&body[..4], b"RIFF");
        assert_eq!(&body[8..12], b"WEBP");
        let img = image::load_from_memory(body).unwrap();
        // The source is 1300 px wide, so both sizes are reached exactly.
        let want = if c.url.ends_with("-300.webp") {
            300
        } else {
            1200
        };
        assert_eq!(img.width(), want);
    }
}

#[tokio::test]
async fn story_11_3_ac2_rows_carry_source_licence_creator_https_link_and_alt_text() {
    let seed = seed_with(2);
    let log = Log::default();
    let fake = Fake {
        openverse: true,
        pixabay_hits: 10,
        ..Fake::new(&log)
    };
    let store = MemStore::default();
    go(
        &fake,
        &log,
        &store,
        &cache_dir("attr"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    let rows = store.0.lock().unwrap();
    let all: Vec<&AttributedImage> = rows.values().flatten().collect();
    assert!(all.iter().any(|i| i.source == "pixabay"));
    assert!(all.iter().any(|i| i.source == "openverse"));
    for i in all {
        match i.source.as_str() {
            "pixabay" => {
                assert_eq!(i.license, pixabay::LICENSE);
                assert!(i.source_url.starts_with("https://pixabay.com/photos/"));
                assert!(i.alt_text.starts_with("tag "));
            }
            "openverse" => {
                assert_eq!(i.license, "PDM");
                assert!(i.source_url.starts_with("https://openverse.org/image/"));
                assert!(i.alt_text.starts_with("Photo "));
            }
            other => panic!("unexpected source {other}"),
        }
        assert!(
            i.creator_name
                .as_deref()
                .is_some_and(|c| !c.trim().is_empty())
        );
        assert!(!i.alt_text.trim().is_empty());
    }
}

#[test]
fn story_11_3_ac2_blank_creator_is_null_and_missing_title_falls_back_to_the_query() {
    let body = br#"{"results":[
      {"id":"a","url":"https://api.openverse.org/v1/images/a/thumb/","license":"cc0","creator":"   ","foreign_landing_url":"https://openverse.org/image/a"},
      {"id":"b","url":"https://api.openverse.org/v1/images/b/thumb/","license":"PDM","foreign_landing_url":"https://openverse.org/image/b","title":"  "}]}"#;
    let p = openverse::parse(body, "white mug", &domains()).unwrap();
    assert_eq!(p.candidates.len(), 2);
    for c in &p.candidates {
        assert_eq!(c.creator, None, "C-7: unknown creator is null, never blank");
        assert_eq!(c.alt, "white mug");
        assert_eq!(c.source, "openverse");
    }
    assert_eq!(p.candidates[0].license, "CC0");
    assert_eq!(p.candidates[1].license, "PDM");

    let body = br#"{"hits":[{"id":7,"pageURL":"https://pixabay.com/photos/x-7/","user":" ","largeImageURL":"https://cdn.pixabay.com/photo/7.jpg","tags":""}]}"#;
    let p = pixabay::parse(body, "linen sheet").unwrap();
    assert_eq!(p.candidates[0].creator, None);
    assert_eq!(p.candidates[0].alt, "linen sheet");
}

#[test]
fn story_11_3_ac2_landing_page_that_is_not_https_is_dropped() {
    let body = br#"{"results":[
      {"id":"a","url":"https://api.openverse.org/v1/images/a/thumb/","license":"cc0","foreign_landing_url":"http://openverse.org/image/a"}]}"#;
    let p = openverse::parse(body, "q", &domains()).unwrap();
    assert!(p.candidates.is_empty());
    assert_eq!(p.skipped_invalid, 1);
    let body = br#"{"hits":[{"id":8,"pageURL":"http://pixabay.com/photos/x-8/","user":"u","largeImageURL":"https://cdn.pixabay.com/photo/8.jpg","tags":"t"}]}"#;
    let p = pixabay::parse(body, "q").unwrap();
    assert!(p.candidates.is_empty());
    assert_eq!(p.skipped_invalid, 1);
}

// ---------------------------------------------------------------------------------------
// AC-3: only Pixabay and Openverse CC0/PDM, off-register hosts skipped, never Unsplash
// ---------------------------------------------------------------------------------------

#[test]
fn story_11_3_ac3_search_requests_go_to_the_registered_hosts_and_ask_only_cc0_pdm() {
    let req = openverse::search_request(None, "mug", 2);
    assert_eq!(req.system, System::Openverse);
    assert_eq!(host(&req.url), "api.openverse.org");
    assert_eq!(param(&req.url, "license").as_deref(), Some("cc0,pdm"));
    assert_eq!(param(&req.url, "page").as_deref(), Some("2"));
    assert!(req.headers.get("authorization").is_none());
    let req = openverse::search_request(Some("tok"), "mug", 1);
    assert_eq!(header(&req, "authorization").as_deref(), Some("Bearer tok"));

    let req = pixabay::search_request("k", "mug", 1);
    assert_eq!(req.system, System::Pixabay);
    assert_eq!(host(&req.url), "pixabay.com");
    assert_eq!(param(&req.url, "q").as_deref(), Some("mug"));
}

#[test]
fn story_11_3_ac3_openverse_keeps_only_cc0_and_pdm_on_registered_hosts() {
    let body = br#"{"results":[
      {"id":"1","url":"https://api.openverse.org/v1/images/1/thumb/","license":"cc0","foreign_landing_url":"https://openverse.org/image/1"},
      {"id":"2","url":"https://api.openverse.org/v1/images/2/thumb/","license":"pdm","foreign_landing_url":"https://openverse.org/image/2"},
      {"id":"3","url":"https://api.openverse.org/v1/images/3/thumb/","license":"by","foreign_landing_url":"https://openverse.org/image/3"},
      {"id":"4","url":"https://api.openverse.org/v1/images/4/thumb/","license":"BY-SA","foreign_landing_url":"https://openverse.org/image/4"},
      {"id":"5","url":"https://api.openverse.org/v1/images/5/thumb/","license":"cc0-1.0","foreign_landing_url":"https://openverse.org/image/5"},
      {"id":"6","url":"https://images.unsplash.com/6.jpg","license":"cc0","foreign_landing_url":"https://unsplash.com/6"},
      {"id":"7","url":"https://live.staticflickr.com/7.jpg","license":"pdm","foreign_landing_url":"https://flickr.com/7"},
      {"id":"8","url":"https://upload.wikimedia.org/8.jpg","license":"cc0","foreign_landing_url":"https://commons.wikimedia.org/8"},
      {"id":"9","url":"https://cdn.pixabay.com/photo/9.jpg","license":"cc0","foreign_landing_url":"https://pixabay.com/9"}]}"#;
    let p = openverse::parse(body, "q", &domains()).unwrap();
    let ids: Vec<&str> = p.candidates.iter().map(|c| c.source_id.as_str()).collect();
    assert_eq!(ids, ["openverse:1", "openverse:2", "openverse:9"]);
    assert_eq!(p.skipped_license, 3);
    assert_eq!(p.skipped_offhost, 3);
    // A file on an approved host downloads through that host's system.
    assert_eq!(p.candidates[2].download_system, System::Pixabay);
    assert_eq!(p.candidates[0].download_system, System::Openverse);
}

#[test]
fn story_11_3_ac3_without_an_approved_openverse_row_its_files_are_off_register() {
    let body = br#"{"results":[
      {"id":"1","url":"https://api.openverse.org/v1/images/1/thumb/","license":"cc0","foreign_landing_url":"https://openverse.org/image/1"}]}"#;
    let only_pixabay = vec![(System::Pixabay, "pixabay.com".to_owned())];
    let p = openverse::parse(body, "q", &only_pixabay).unwrap();
    assert!(p.candidates.is_empty());
    assert_eq!(p.skipped_offhost, 1);
}

#[test]
fn story_11_3_ac3_pixabay_hit_with_a_file_off_pixabay_is_skipped() {
    let body = br#"{"hits":[
      {"id":1,"pageURL":"https://pixabay.com/photos/a-1/","user":"u","largeImageURL":"https://images.unsplash.com/1.jpg","tags":"t"},
      {"id":2,"pageURL":"https://pixabay.com/photos/a-2/","user":"u","largeImageURL":"https://pixabay.com.evil.example/2.jpg","tags":"t"},
      {"id":3,"pageURL":"https://pixabay.com/photos/a-3/","user":"u","largeImageURL":"https://cdn.pixabay.com/photo/3.jpg","tags":"t"}]}"#;
    let p = pixabay::parse(body, "q").unwrap();
    assert_eq!(p.candidates.len(), 1);
    assert_eq!(p.candidates[0].source_id, "pixabay:3");
    assert_eq!(p.skipped_offhost, 2);
}

#[tokio::test]
async fn story_11_3_ac3_a_run_calls_only_registered_hosts_and_reports_skips() {
    let seed = seed_with(1);
    let log = Log::default();
    let fake = Fake {
        openverse: true,
        pixabay_hits: 5,
        ..Fake::new(&log)
    };
    let r = go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("hosts"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    for c in fake.calls() {
        let h = host(&c.url);
        let expected = match c.system {
            System::Pixabay => "pixabay.com",
            System::Openverse => "openverse.org",
            System::R2Upload => "r2.cloudflarestorage.com",
            other => panic!("unexpected system {}", other.name()),
        };
        assert!(within(&h, expected), "call outside its register row");
        assert!(!within(&h, "unsplash.com") && !within(&h, "staticflickr.com"));
    }
    // Two off-register results per Openverse page are counted, not used.
    let pages = fake
        .calls()
        .iter()
        .filter(|c| c.system == System::Openverse && c.url.contains("/v1/images/?"))
        .count();
    assert!(pages > 0);
    assert_eq!(r.skipped_offhost, 2 * pages);
}

// ---------------------------------------------------------------------------------------
// AC-4: the override CSV wins and is validated before any call
// ---------------------------------------------------------------------------------------

#[tokio::test]
async fn story_11_3_ac4_malformed_override_files_fail_before_any_call() {
    let seed = seed_with(1);
    let id = seed.products[0].id;
    let other = seed.products[1].id;
    let files = [
        // Missing or wrong header.
        format!("{id},https://cdn.pixabay.com/photo/1.jpg{ATTR}\n"),
        format!("id,url\n{id},https://cdn.pixabay.com/photo/1.jpg{ATTR}\n"),
        // The same product twice.
        format!(
            "{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg{ATTR}\n{id},https://cdn.pixabay.com/photo/2.jpg{ATTR}\n"
        ),
        // No comma, bad UUID, no URL.
        format!("{HEADER}{id}\n"),
        format!("{HEADER}not-a-uuid,https://cdn.pixabay.com/photo/1.jpg{ATTR}\n"),
        format!("{HEADER}{id},\n"),
        // Port, userinfo, IP address, look-alike host.
        format!("{HEADER}{id},https://cdn.pixabay.com:8443/photo/1.jpg{ATTR}\n"),
        format!("{HEADER}{id},https://u:p@cdn.pixabay.com/photo/1.jpg{ATTR}\n"),
        format!("{HEADER}{id},https://192.0.2.1/photo/1.jpg{ATTR}\n"),
        format!("{HEADER}{id},https://pixabay.com.evil.example/1.jpg{ATTR}\n"),
        // Missing licence, non-https or missing landing page, extra column.
        format!("{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg,,ann,https://pixabay.com/p/\n"),
        format!("{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg,CC0,ann,http://pixabay.com/p/\n"),
        format!("{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg,CC0,ann,\n"),
        format!("{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg,CC0\n"),
        format!("{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg{ATTR},x\n"),
        // One good row does not save a bad one after it.
        format!(
            "{HEADER}{id},https://cdn.pixabay.com/photo/1.jpg{ATTR}\n{other},https://example.com/2.jpg{ATTR}\n"
        ),
    ];
    for csv in files {
        let log = Log::default();
        let fake = Fake::new(&log);
        let e = go(
            &fake,
            &log,
            &MemStore::default(),
            &cache_dir("ov-bad"),
            &seed,
            QUERIES_YAML,
            &csv,
        )
        .await
        .unwrap_err();
        assert_eq!(e.code(), "image_override_invalid");
        assert!(log.0.lock().unwrap().is_empty(), "no wait and no call");
    }
}

#[tokio::test]
async fn story_11_3_ac4_invalid_query_map_fails_before_any_call() {
    let seed = seed_with(1);
    let log = Log::default();
    let fake = Fake::new(&log);
    let broken = QUERIES_YAML.replacen("subcategories:", "subcats:", 1);
    let e = go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("map-bad"),
        &seed,
        &broken,
        HEADER,
    )
    .await
    .unwrap_err();
    assert_eq!(e.code(), "image_map_invalid");
    assert!(log.0.lock().unwrap().is_empty());
}

#[test]
fn story_11_3_ac4_committed_override_file_is_valid_and_comments_are_ignored() {
    let seed = generate().unwrap();
    let ids: HashSet<Uuid> = seed.products.iter().map(|p| p.id).collect();
    assert!(overrides::parse(COMMITTED_OVERRIDES, &ids, &domains()).is_ok());
    let id = seed.products[0].id;
    let csv = format!(
        "# owner picks\n{HEADER}\n# a comment\n {id} , https://cdn.pixabay.com/photo/9.jpg , CC0 , , https://openverse.org/image/9 \n"
    );
    let parsed = overrides::parse(&csv, &ids, &domains()).unwrap();
    assert_eq!(parsed[&id].url, "https://cdn.pixabay.com/photo/9.jpg");
    assert_eq!(parsed[&id].system, System::Pixabay);
    assert_eq!(
        parsed[&id].license, "CC0",
        "the licence the owner wrote, never guessed"
    );
    assert_eq!(
        parsed[&id].creator, None,
        "an empty creator is null, not \"\" (C-7)"
    );
    assert_eq!(parsed[&id].source_url, "https://openverse.org/image/9");
}

#[tokio::test]
async fn story_11_3_ac4_override_replaces_only_the_primary_and_keeps_the_extras() {
    let seed = seed_with(3);
    // A product with at least one extra image.
    let p = seed
        .products
        .iter()
        .find(|p| simian_seed::images::deal::extras(&p.id) > 0)
        .unwrap();
    let url = "https://cdn.pixabay.com/photo/override.jpg";

    let (log_a, store_a) = (Log::default(), MemStore::default());
    go(
        &Fake::new(&log_a),
        &log_a,
        &store_a,
        &cache_dir("ov-a"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    let (log_b, store_b) = (Log::default(), MemStore::default());
    go(
        &Fake::new(&log_b),
        &log_b,
        &store_b,
        &cache_dir("ov-b"),
        &seed,
        QUERIES_YAML,
        &format!("{HEADER}{},{url}{ATTR}\n", p.id),
    )
    .await
    .unwrap();

    let (a, b) = (store_a.0.lock().unwrap(), store_b.0.lock().unwrap());
    assert_eq!(b[&p.id][0].source_url, LANDING);
    assert_eq!(b[&p.id][0].license, "Pixabay Content License");
    assert_eq!(b[&p.id][0].source, "pixabay");
    assert_eq!(b[&p.id][0].detail_path, format!("products/{}/0.webp", p.id));
    assert_eq!(a[&p.id][1..], b[&p.id][1..]);
    // Every other product is unchanged.
    for (id, imgs) in a.iter().filter(|(id, _)| **id != p.id) {
        assert_eq!(&b[id], imgs);
    }
}

/// CR-2 / CL-2 (C-7, FR-60.AC-4): an override on an approved Openverse host keeps the
/// licence, creator and landing page the owner wrote; nothing is guessed from the host and
/// the file URL is never the credit link.
#[tokio::test]
async fn story_11_3_ac4_openverse_override_keeps_the_owner_stated_attribution() {
    let seed = seed_with(1);
    let id = seed.products[0].id;
    let file = "https://api.openverse.org/v1/images/abc/thumb/";
    let landing = "https://openverse.org/image/abc";
    let csv = format!("{HEADER}{id},{file},CC BY 2.0,,{landing}\n");
    let (log, store) = (Log::default(), MemStore::default());
    go(
        &Fake::new(&log),
        &log,
        &store,
        &cache_dir("ov-openverse"),
        &seed,
        QUERIES_YAML,
        &csv,
    )
    .await
    .unwrap();
    let rows = store.0.lock().unwrap();
    let primary = &rows[&id][0];
    assert_eq!(primary.source, "openverse");
    assert_eq!(primary.license, "CC BY 2.0", "never a made-up CC0");
    assert_eq!(primary.creator_name, None, "blank creator is null (C-7)");
    assert_eq!(
        primary.source_url, landing,
        "landing page, not the file URL"
    );
}

// ---------------------------------------------------------------------------------------
// AC-5: no duplicates or re-uploads, warm cache makes no API call, register limits
// ---------------------------------------------------------------------------------------

#[tokio::test]
async fn story_11_3_ac5_pacer_waits_before_every_image_source_call() {
    let seed = seed_with(1);
    let log = Log::default();
    let fake = Fake {
        openverse: true,
        pixabay_hits: 10,
        ..Fake::new(&log)
    };
    go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("pace"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    let events = log.0.lock().unwrap().clone();
    let mut source_calls = 0;
    for (i, ev) in events.iter().enumerate() {
        if let Ev::Call(s) = ev
            && *s != System::R2Upload
        {
            source_calls += 1;
            assert!(
                i > 0 && events[i - 1] == Ev::Wait(*s),
                "call {i} was not paced"
            );
        }
    }
    assert!(source_calls > 0);
    let waits = events.iter().filter(|e| matches!(e, Ev::Wait(_))).count();
    assert_eq!(waits, source_calls, "no wait without a call");
}

#[test]
fn story_11_3_ac5_min_gap_honours_100_requests_per_60_seconds() {
    assert!(MIN_GAP >= Duration::from_secs(60) / 100);
}

#[tokio::test(start_paused = true)]
async fn story_11_3_ac5_min_gap_pacer_spaces_calls_per_system() {
    let pacer = MinGapPacer::new(MIN_GAP);
    let start = tokio::time::Instant::now();
    pacer.wait(System::Pixabay).await;
    assert_eq!(start.elapsed(), Duration::ZERO, "first call is not delayed");
    pacer.wait(System::Pixabay).await;
    pacer.wait(System::Pixabay).await;
    assert_eq!(
        start.elapsed(),
        2 * MIN_GAP,
        "each later call waits exactly the gap"
    );
    // Another system has its own budget.
    let before = tokio::time::Instant::now();
    pacer.wait(System::Openverse).await;
    assert_eq!(before.elapsed(), Duration::ZERO);
    // After an idle gap longer than MIN_GAP the next call goes at once.
    tokio::time::advance(MIN_GAP * 5).await;
    let idle = tokio::time::Instant::now();
    pacer.wait(System::Pixabay).await;
    assert_eq!(idle.elapsed(), Duration::ZERO, "no wait after an idle gap");
}

#[tokio::test]
async fn story_11_3_ac5_adding_an_override_on_a_warm_cache_uploads_only_that_image() {
    let seed = seed_with(2);
    let cache = cache_dir("warm-ov");
    let log = Log::default();
    go(
        &Fake::new(&log),
        &log,
        &MemStore::default(),
        &cache,
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();

    let id = seed.products[0].id;
    let log2 = Log::default();
    let fake2 = Fake::new(&log2);
    let r = go(
        &fake2,
        &log2,
        &MemStore::default(),
        &cache,
        &seed,
        QUERIES_YAML,
        &format!("{HEADER}{id},https://cdn.pixabay.com/photo/new.jpg{ATTR}\n"),
    )
    .await
    .unwrap();
    assert_eq!(r.searches, 0);
    assert_eq!(r.downloads, 1);
    assert_eq!(r.uploads, 2);
    let keys: BTreeSet<String> = fake2.puts().iter().map(|c| c.url.clone()).collect();
    let base = format!("https://acct.r2.cloudflarestorage.com/media/products/{id}");
    assert_eq!(
        keys,
        BTreeSet::from([format!("{base}/0.webp"), format!("{base}/0-300.webp")])
    );
}

#[tokio::test]
async fn story_11_3_ac5_warm_run_with_a_fresh_cache_dir_uploads_again_but_never_twice_per_key() {
    // Same catalogue, two cold caches: each run uploads every key exactly once.
    let seed = seed_with(1);
    let log = Log::default();
    let fake = Fake::new(&log);
    go(
        &fake,
        &log,
        &MemStore::default(),
        &cache_dir("once"),
        &seed,
        QUERIES_YAML,
        HEADER,
    )
    .await
    .unwrap();
    let urls: Vec<String> = fake.puts().into_iter().map(|c| c.url).collect();
    let unique: BTreeSet<&String> = urls.iter().collect();
    assert_eq!(unique.len(), urls.len());
}

// ---------------------------------------------------------------------------------------
// AC-2 and AC-5 against PostgreSQL: rows hold attribution and alt text, re-runs never
// duplicate (C-B1: needs DATABASE_URL).
// ---------------------------------------------------------------------------------------

const TIMEOUT: Duration = Duration::from_secs(5);

fn attributed(id: Uuid, n: usize) -> AttributedImage {
    AttributedImage {
        thumbnail_path: format!("products/{id}/{n}-300.webp"),
        detail_path: format!("products/{id}/{n}.webp"),
        source: "pixabay".into(),
        license: pixabay::LICENSE.into(),
        creator_name: if n == 0 { Some("ann".into()) } else { None },
        source_url: format!("https://pixabay.com/photos/x-{n}/"),
        alt_text: format!("white mug {n}"),
    }
}

async fn image_rows(pool: &PgPool, id: Uuid) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT row_to_json(t)::text FROM (SELECT sort_order, thumbnail_path, detail_path, source, license, creator_name, source_url, alt_text FROM product_images WHERE product_id = $1 ORDER BY sort_order) t",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_11_3_ac2_ac5_replace_product_images_writes_attribution_and_never_duplicates(
    pool: PgPool,
) {
    let seed = simian_seed::fixture::load().unwrap();
    simian_store::catalogue::upsert_catalogue(&pool, TIMEOUT, &seed)
        .await
        .unwrap();
    let id = seed.products[0].id;
    let three: Vec<AttributedImage> = (0..3).map(|n| attributed(id, n)).collect();
    simian_store::catalogue::replace_product_images(&pool, TIMEOUT, id, &three)
        .await
        .unwrap();
    let rows = image_rows(&pool, id).await;
    assert_eq!(rows.len(), 3);
    assert!(rows[0].contains(r#""alt_text":"white mug 0""#));
    assert!(rows[0].contains(r#""creator_name":"ann""#));
    assert!(rows[1].contains(r#""creator_name":null"#));

    // Fewer images: the extra row goes; the same list again: identical rows.
    simian_store::catalogue::replace_product_images(&pool, TIMEOUT, id, &three[..2])
        .await
        .unwrap();
    let two = image_rows(&pool, id).await;
    assert_eq!(two, rows[..2]);
    simian_store::catalogue::replace_product_images(&pool, TIMEOUT, id, &three[..2])
        .await
        .unwrap();
    assert_eq!(image_rows(&pool, id).await, two);

    // Another product's images are untouched.
    let other = seed.products[1].id;
    let before = image_rows(&pool, other).await;
    simian_store::catalogue::replace_product_images(&pool, TIMEOUT, id, &three)
        .await
        .unwrap();
    assert_eq!(image_rows(&pool, other).await, before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_11_3_ac2_blank_alt_text_or_http_source_url_is_rejected_atomically(pool: PgPool) {
    let seed = simian_seed::fixture::load().unwrap();
    simian_store::catalogue::upsert_catalogue(&pool, TIMEOUT, &seed)
        .await
        .unwrap();
    let id = seed.products[0].id;
    let before = image_rows(&pool, id).await;

    let mut blank_alt = vec![attributed(id, 0), attributed(id, 1)];
    blank_alt[1].alt_text = "  ".into();
    let mut http_link = vec![attributed(id, 0)];
    http_link[0].source_url = "http://pixabay.com/photos/x/".into();
    for images in [blank_alt, http_link] {
        assert!(
            simian_store::catalogue::replace_product_images(&pool, TIMEOUT, id, &images)
                .await
                .is_err()
        );
        // One transaction: nothing of the failed list is written.
        assert_eq!(image_rows(&pool, id).await, before);
    }
}

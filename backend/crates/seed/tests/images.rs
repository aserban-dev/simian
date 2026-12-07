//! Story 11-3: the image pipeline over fake ports (T-3: no test calls a real system).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

use simian_domain::systems::System;
use simian_integrations::http::{HeaderMap, Method, OutboundError, OutboundRequest, Response};
use simian_integrations::r2::R2Config;
use simian_seed::generate::generate;
use simian_seed::images::cache::{Cache, digest};
use simian_seed::images::map::QUERIES_YAML;
use simian_seed::images::pace::Pacer;
use simian_seed::images::{HttpPort, ImageStore, ImagesError, Params, Report, resize, run};
use simian_store::StoreError;
use simian_store::catalogue::{AttributedImage, CatalogueSeed};
use uuid::Uuid;

const OVERRIDES_HEADER: &str = "product_id,url,license,creator,source_url\n";
/// The attribution columns of a valid override row (licence, creator, landing page).
const ATTR: &str = ",Pixabay Content License,ann,https://pixabay.com/photos/x-777/";
const LANDING: &str = "https://pixabay.com/photos/x-777/";

fn exif_jpeg() -> Vec<u8> {
    let img = image::RgbImage::from_fn(1300, 120, |x, y| {
        image::Rgb([(x % 256) as u8, (y * 2) as u8, ((x + y) % 256) as u8])
    });
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)
        .encode_image(&img)
        .unwrap();
    // Splice an APP1 EXIF segment right after SOI.
    let payload = b"Exif\0\0MM\0*GPS-SECRET";
    let mut seg = vec![0xFF, 0xE1];
    seg.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    seg.extend_from_slice(payload);
    out.splice(2..2, seg);
    out
}

#[derive(Default)]
struct Fake {
    calls: Mutex<Vec<(System, Method, String)>>,
    puts: Mutex<Vec<(String, Vec<u8>)>>,
    /// Pixabay hits per search (60 by default).
    pixabay_hits: Mutex<Option<usize>>,
    openverse: bool,
}

impl Fake {
    fn count(&self, system: System) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.0 == system)
            .count()
    }
    fn total(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

fn ok(body: Vec<u8>) -> Result<Response, OutboundError> {
    Ok(Response {
        status: 200,
        headers: HeaderMap::new(),
        body,
    })
}

fn query_of(url: &str) -> String {
    url::Url::parse(url)
        .unwrap()
        .query_pairs()
        .find(|(k, _)| k == "q")
        .map(|(_, v)| v.into_owned())
        .unwrap()
}

fn base(q: &str, page: &str) -> u64 {
    u64::from_str_radix(&digest(&format!("{q}{page}"))[..8], 16).unwrap() * 100
}

impl HttpPort for Fake {
    async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        self.calls
            .lock()
            .unwrap()
            .push((req.system, req.method.clone(), req.url.clone()));
        match (req.system, req.method.as_str()) {
            (System::R2Upload, "PUT") => {
                self.puts
                    .lock()
                    .unwrap()
                    .push((req.url.clone(), req.body.clone().unwrap()));
                ok(Vec::new())
            }
            (System::Pixabay, _) if req.url.starts_with("https://pixabay.com/api/") => {
                let q = query_of(&req.url);
                let n = self.pixabay_hits.lock().unwrap().unwrap_or(60);
                let b = base(&q, "");
                let hits: Vec<String> = (0..n as u64)
                    .map(|i| {
                        format!(
                            r#"{{"id":{id},"pageURL":"https://pixabay.com/photos/p-{id}/","user":"user{i}","largeImageURL":"https://cdn.pixabay.com/photo/{id}.jpg","tags":"tag {i}, photo"}}"#,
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
                let q = query_of(&req.url);
                let page = url::Url::parse(&req.url)
                    .unwrap()
                    .query_pairs()
                    .find(|(k, _)| k == "page")
                    .unwrap()
                    .1
                    .into_owned();
                let b = base(&q, &page);
                let mut items = Vec::new();
                for i in 0..15u64 {
                    items.push(format!(
                        r#"{{"id":"ov{id}","url":"https://api.openverse.org/v1/images/ov{id}/thumb/","license":"cc0","creator":"Cy","foreign_landing_url":"https://openverse.org/image/ov{id}","title":"Photo {i}"}}"#,
                        id = b + i
                    ));
                }
                items.push(r#"{"id":"x1","url":"https://api.openverse.org/v1/images/x1/thumb/","license":"by","foreign_landing_url":"https://openverse.org/image/x1"}"#.to_owned());
                items.push(r#"{"id":"x2","url":"https://live.staticflickr.com/x2.jpg","license":"cc0","foreign_landing_url":"https://flickr.com/x2"}"#.to_owned());
                items.push(r#"{"id":"x3","url":"https://images.unsplash.com/x3.jpg","license":"pdm","foreign_landing_url":"https://unsplash.com/x3"}"#.to_owned());
                ok(format!(r#"{{"results":[{}]}}"#, items.join(",")).into_bytes())
            }
            (_, "GET") => ok(exif_jpeg()),
            _ => Ok(Response {
                status: 404,
                headers: HeaderMap::new(),
                body: Vec::new(),
            }),
        }
    }
}

#[derive(Default)]
struct RecordingPacer(Mutex<Vec<System>>);

impl Pacer for RecordingPacer {
    async fn wait(&self, system: System) {
        self.0.lock().unwrap().push(system);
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
        domains: vec![
            (System::Pixabay, "pixabay.com".into()),
            (System::Openverse, "openverse.org".into()),
        ],
    }
}

fn cache_dir(name: &str) -> Cache {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("simian-images-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Cache::new(dir)
}

/// The generated catalogue with only the first three products of every subcategory.
fn small_seed() -> CatalogueSeed {
    let mut seed = generate().unwrap();
    let mut per: BTreeMap<Uuid, usize> = BTreeMap::new();
    seed.products.retain(|p| {
        let n = per.entry(p.category_id).or_default();
        *n += 1;
        *n <= 3
    });
    seed
}

async fn go(
    fake: &Fake,
    pacer: &RecordingPacer,
    store: &MemStore,
    cache: &Cache,
    seed: &CatalogueSeed,
    overrides: &str,
) -> Result<Report, ImagesError> {
    run(
        fake,
        pacer,
        store,
        cache,
        &params(),
        seed,
        QUERIES_YAML,
        overrides,
    )
    .await
}

#[tokio::test]
async fn story_11_3_ac1_ac2_cold_run_builds_pools_resizes_uploads_and_attributes() {
    let seed = small_seed();
    let (fake, pacer, store, cache) = (
        Fake::default(),
        RecordingPacer::default(),
        MemStore::default(),
        cache_dir("cold"),
    );
    let r = go(&fake, &pacer, &store, &cache, &seed, OVERRIDES_HEADER)
        .await
        .unwrap();
    assert_eq!(r.pools, 32);
    assert_eq!(r.products, seed.products.len());
    let rows = store.0.lock().unwrap();
    assert_eq!(rows.len(), seed.products.len());
    let mut images = 0;
    for (id, imgs) in rows.iter() {
        assert!((1..=3).contains(&imgs.len()));
        for (n, i) in imgs.iter().enumerate() {
            images += 1;
            assert_eq!(i.detail_path, format!("products/{id}/{n}.webp"));
            assert_eq!(i.thumbnail_path, format!("products/{id}/{n}-300.webp"));
            assert_eq!(i.source, "pixabay");
            assert!(!i.license.trim().is_empty() && !i.alt_text.trim().is_empty());
            assert!(i.source_url.starts_with("https://"));
            assert!(i.creator_name.is_some());
        }
    }
    assert_eq!(r.images, images);
    let puts = fake.puts.lock().unwrap();
    assert_eq!(puts.len(), 2 * images);
    for (url, body) in puts.iter() {
        assert!(url.starts_with("https://acct.r2.cloudflarestorage.com/media/products/"));
        let img = image::load_from_memory(body).unwrap();
        let max = if url.ends_with("-300.webp") {
            300
        } else {
            1200
        };
        assert!(img.width() <= max);
        assert!(!body.windows(4).any(|w| w == b"Exif"));
    }
    // The pacer was asked before every image-source call.
    assert_eq!(
        pacer.0.lock().unwrap().len(),
        fake.count(System::Pixabay) + fake.count(System::Openverse)
    );
}

#[test]
fn story_11_3_ac2_resize_drops_exif_and_bounds_widths() {
    let jpeg = exif_jpeg();
    assert!(jpeg.windows(4).any(|w| w == b"Exif"));
    let e = resize::encode_pair(&jpeg).unwrap();
    for (bytes, max) in [(&e.thumb, 300), (&e.detail, 1200)] {
        assert!(!bytes.windows(4).any(|w| w == b"Exif"));
        assert!(!bytes.windows(10).any(|w| w == b"GPS-SECRET"));
        let img = image::load_from_memory(bytes).unwrap();
        assert!(img.width() <= max);
    }
    assert_eq!(image::load_from_memory(&e.thumb).unwrap().width(), 300);
}

#[tokio::test]
async fn story_11_3_ac3_openverse_fills_gaps_and_skips_licence_and_off_register_hosts() {
    let seed = small_seed();
    let fake = Fake {
        openverse: true,
        pixabay_hits: Mutex::new(Some(10)),
        ..Fake::default()
    };
    let (pacer, store, cache) = (
        RecordingPacer::default(),
        MemStore::default(),
        cache_dir("openverse"),
    );
    let r = go(&fake, &pacer, &store, &cache, &seed, OVERRIDES_HEADER)
        .await
        .unwrap();
    assert!(r.skipped_offhost >= 2 * 32);
    assert!(r.skipped_license >= 32);
    let rows = store.0.lock().unwrap();
    let all: Vec<&AttributedImage> = rows.values().flatten().collect();
    assert!(
        all.iter()
            .any(|i| i.source == "openverse" && i.license == "CC0")
    );
    assert!(
        !all.iter()
            .any(|i| i.source_url.contains("flickr") || i.source_url.contains("unsplash"))
    );
}

#[tokio::test]
async fn story_11_3_pool_short_fails_naming_no_url() {
    let seed = small_seed();
    let fake = Fake {
        pixabay_hits: Mutex::new(Some(10)),
        ..Fake::default()
    };
    let e = go(
        &fake,
        &RecordingPacer::default(),
        &MemStore::default(),
        &cache_dir("short"),
        &seed,
        OVERRIDES_HEADER,
    )
    .await
    .unwrap_err();
    assert_eq!(e, ImagesError::PoolShort);
    assert_eq!(e.code(), "image_pool_short");
    assert!(!e.to_string().contains("http"));
}

#[tokio::test]
async fn story_11_3_ac4_bad_overrides_fail_before_any_call() {
    let seed = small_seed();
    let known = seed.products[0].id;
    for row in [
        format!("{},https://cdn.pixabay.com/photo/1.jpg", Uuid::nil()),
        format!("{known},http://cdn.pixabay.com/photo/1.jpg{ATTR}"),
        format!("{known},https://images.unsplash.com/1.jpg{ATTR}"),
        format!("{known},https://live.staticflickr.com/1.jpg{ATTR}"),
    ] {
        let fake = Fake::default();
        let e = go(
            &fake,
            &RecordingPacer::default(),
            &MemStore::default(),
            &cache_dir("badov"),
            &seed,
            &format!("{OVERRIDES_HEADER}{row}\n"),
        )
        .await
        .unwrap_err();
        assert_eq!(e.code(), "image_override_invalid");
        assert_eq!(fake.total(), 0);
    }
}

#[tokio::test]
async fn story_11_3_ac4_good_override_becomes_the_primary_image() {
    let seed = small_seed();
    let id = seed.products[5].id;
    let url = "https://cdn.pixabay.com/photo/777.jpg";
    let (fake, store) = (Fake::default(), MemStore::default());
    go(
        &fake,
        &RecordingPacer::default(),
        &store,
        &cache_dir("goodov"),
        &seed,
        &format!("{OVERRIDES_HEADER}{id},{url}{ATTR}\n"),
    )
    .await
    .unwrap();
    let rows = store.0.lock().unwrap();
    assert_eq!(
        rows[&id][0].source_url, LANDING,
        "landing page, not the file URL"
    );
    assert_eq!(rows[&id][0].license, "Pixabay Content License");
    assert_eq!(rows[&id][0].creator_name.as_deref(), Some("ann"));
    assert!(
        fake.calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.2 == url && c.1 == Method::GET)
    );
}

#[tokio::test]
async fn story_11_3_ac5_warm_rerun_makes_no_image_call_and_no_put() {
    let seed = small_seed();
    let cache = cache_dir("warm");
    let (fake1, store1) = (Fake::default(), MemStore::default());
    go(
        &fake1,
        &RecordingPacer::default(),
        &store1,
        &cache,
        &seed,
        OVERRIDES_HEADER,
    )
    .await
    .unwrap();
    let (fake2, pacer2, store2) = (
        Fake::default(),
        RecordingPacer::default(),
        MemStore::default(),
    );
    let r = go(&fake2, &pacer2, &store2, &cache, &seed, OVERRIDES_HEADER)
        .await
        .unwrap();
    assert_eq!(fake2.total(), 0);
    assert!(pacer2.0.lock().unwrap().is_empty());
    assert_eq!((r.searches, r.downloads, r.uploads), (0, 0, 0));
    assert_eq!(*store1.0.lock().unwrap(), *store2.0.lock().unwrap());
}

#[test]
fn story_11_3_ac1_map_covers_every_subcategory_without_titles() {
    let seed = generate().unwrap();
    let m = simian_seed::images::map::QueryMap::parse(QUERIES_YAML, &seed).unwrap();
    assert_eq!(m.entries.len(), 32);
    let broken = QUERIES_YAML.replace("gen-home-textiles:", "gen-home-textilez:");
    assert_eq!(
        simian_seed::images::map::QueryMap::parse(&broken, &seed).unwrap_err(),
        ImagesError::MapInvalid
    );
}

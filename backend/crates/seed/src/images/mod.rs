//! `simian-seed images` (story 11-3, FR-58, FR-60): builds a 30-60 image pool per generated
//! subcategory from the committed query map (Pixabay first, Openverse `cc0`/`pdm` as gap
//! filler), deals the pools to the products, resizes each image to 300 and 1200 px WebP,
//! uploads both to R2 and writes attributed `product_images` rows with alt text.
//!
//! Every call goes through the ports [`HttpPort`] (production: `OutboundClient`), [`Pacer`]
//! and [`ImageStore`], so tests run the whole pipeline with fakes (T-3). Nothing prints a
//! URL, a key or a body (C-9); [`Report`] holds counts only.

pub mod cache;
pub mod deal;
pub mod map;
pub mod overrides;
pub mod pace;
pub mod resize;

use std::collections::{BTreeMap, HashSet};
use std::future::Future;
use std::time::SystemTime;

use simian_domain::systems::System;
use simian_integrations::http::{
    OutboundClient, OutboundError, OutboundRequest, Response, Transport,
};
use simian_integrations::image_sources::{self, Candidate, Parsed, openverse, pixabay};
use simian_integrations::r2::{self, R2Config};
use simian_store::StoreError;
use simian_store::catalogue::{AttributedImage, CatalogueSeed, ProductSeed};
use uuid::Uuid;

use self::cache::{Cache, digest};
use self::map::QueryMap;
use self::pace::Pacer;

/// Smallest and largest pool of a subcategory.
pub const POOL_MIN: usize = 30;
pub const POOL_MAX: usize = 60;
/// Openverse pages tried per query when the pool is short.
const OPENVERSE_PAGES: u32 = 3;

/// Why the image run failed; [`ImagesError::code`] is the only thing printed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImagesError {
    #[error("category query map invalid")]
    MapInvalid,
    #[error("image override file invalid")]
    OverrideInvalid,
    #[error("image pool too short")]
    PoolShort,
    #[error("image source answered unexpectedly")]
    SourceFailed,
    #[error("image could not be decoded")]
    Decode,
    #[error("image upload failed")]
    Upload,
    #[error("image cache unavailable")]
    Cache,
    #[error("outbound call to {system} failed: {error}")]
    Outbound {
        system: &'static str,
        error: OutboundError,
    },
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl ImagesError {
    pub fn code(&self) -> &'static str {
        match self {
            ImagesError::MapInvalid => "image_map_invalid",
            ImagesError::OverrideInvalid => "image_override_invalid",
            ImagesError::PoolShort => "image_pool_short",
            ImagesError::SourceFailed => "image_source_failed",
            ImagesError::Decode => "image_decode_failed",
            ImagesError::Upload => "image_upload_failed",
            ImagesError::Cache => "image_cache_failed",
            ImagesError::Outbound { error, .. } => error.code(),
            ImagesError::Store(e) => e.code(),
        }
    }
}

/// Sends one request through the outbound client.
pub trait HttpPort {
    fn send(&self, req: OutboundRequest) -> impl Future<Output = Result<Response, OutboundError>>;
}

impl<T: Transport> HttpPort for OutboundClient<T> {
    async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        OutboundClient::send(self, req).await
    }
}

/// Writes one product's image rows.
pub trait ImageStore {
    fn replace(
        &self,
        product_id: Uuid,
        images: Vec<AttributedImage>,
    ) -> impl Future<Output = Result<(), StoreError>>;
}

/// The production store: one transaction per product.
pub struct PgImageStore {
    pub pool: simian_store::PgPool,
    pub timeout: std::time::Duration,
}

impl ImageStore for PgImageStore {
    async fn replace(
        &self,
        product_id: Uuid,
        images: Vec<AttributedImage>,
    ) -> Result<(), StoreError> {
        simian_store::catalogue::replace_product_images(
            &self.pool,
            self.timeout,
            product_id,
            &images,
        )
        .await
    }
}

/// Everything a run needs besides the ports and the cache.
pub struct Params {
    pub pixabay_key: String,
    pub openverse_token: Option<String>,
    pub r2: R2Config,
    pub clock: fn() -> SystemTime,
    /// Approved image-source rows (`image_sources::approved_domains()`).
    pub domains: Vec<(System, String)>,
}

/// What a run did; counts only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub pools: usize,
    pub products: usize,
    pub images: usize,
    pub searches: usize,
    pub downloads: usize,
    pub uploads: usize,
    pub skipped_offhost: usize,
    pub skipped_license: usize,
}

struct Pipeline<'a, H, P, S> {
    http: &'a H,
    pacer: &'a P,
    store: &'a S,
    cache: &'a Cache,
    params: &'a Params,
    report: Report,
    manifest: BTreeMap<String, String>,
}

fn outbound(system: System, error: OutboundError) -> ImagesError {
    ImagesError::Outbound {
        system: system.name(),
        error,
    }
}

impl<H: HttpPort, P: Pacer, S: ImageStore> Pipeline<'_, H, P, S> {
    /// A search body from the cache, else from the source (paced).
    async fn search(
        &mut self,
        system: System,
        cache_key: String,
        req: OutboundRequest,
    ) -> Result<Vec<u8>, ImagesError> {
        let name = digest(&cache_key);
        if let Some(b) = self.cache.get("search", &name) {
            return Ok(b);
        }
        self.pacer.wait(system).await;
        let resp = self.http.send(req).await.map_err(|e| outbound(system, e))?;
        self.report.searches += 1;
        if resp.status != 200 {
            return Err(ImagesError::SourceFailed);
        }
        self.cache.put("search", &name, &resp.body)?;
        Ok(resp.body)
    }

    fn add(&mut self, pool: &mut Vec<Candidate>, seen: &mut HashSet<String>, parsed: Parsed) {
        self.report.skipped_offhost += parsed.skipped_offhost;
        self.report.skipped_license += parsed.skipped_license;
        for c in parsed.candidates {
            if pool.len() < POOL_MAX && seen.insert(c.source_id.clone()) {
                pool.push(c);
            }
        }
    }

    async fn build_pool(&mut self, queries: &[String]) -> Result<Vec<Candidate>, ImagesError> {
        let mut pool = Vec::new();
        let mut seen = HashSet::new();
        for q in queries {
            if pool.len() >= POOL_MAX {
                break;
            }
            let body = self
                .search(
                    System::Pixabay,
                    pixabay::cache_key(q, 1),
                    pixabay::search_request(&self.params.pixabay_key, q, 1),
                )
                .await?;
            let parsed = pixabay::parse(&body, q).map_err(|_| ImagesError::SourceFailed)?;
            self.add(&mut pool, &mut seen, parsed);
        }
        'gap: for q in queries {
            for page in 1..=OPENVERSE_PAGES {
                if pool.len() >= POOL_MIN {
                    break 'gap;
                }
                let body = self
                    .search(
                        System::Openverse,
                        openverse::cache_key(q, page),
                        openverse::search_request(self.params.openverse_token.as_deref(), q, page),
                    )
                    .await?;
                let parsed = openverse::parse(&body, q, &self.params.domains)
                    .map_err(|_| ImagesError::SourceFailed)?;
                self.add(&mut pool, &mut seen, parsed);
            }
        }
        if pool.len() < POOL_MIN {
            return Err(ImagesError::PoolShort);
        }
        Ok(pool)
    }

    /// Both WebP sizes of `c`, from the cache or built from the (cached) original.
    async fn encoded(&mut self, c: &Candidate) -> Result<resize::Encoded, ImagesError> {
        let name = digest(&c.source_id);
        let (thumb_name, detail_name) = (format!("{name}-300.webp"), format!("{name}-1200.webp"));
        if let (Some(thumb), Some(detail)) = (
            self.cache.get("webp", &thumb_name),
            self.cache.get("webp", &detail_name),
        ) {
            return Ok(resize::Encoded { thumb, detail });
        }
        let original = match self.cache.get("orig", &name) {
            Some(b) => b,
            None => {
                self.pacer.wait(c.download_system).await;
                let req = OutboundRequest::get(c.download_system, &c.download_url);
                let resp = self
                    .http
                    .send(req)
                    .await
                    .map_err(|e| outbound(c.download_system, e))?;
                self.report.downloads += 1;
                if resp.status != 200 {
                    return Err(ImagesError::SourceFailed);
                }
                self.cache.put("orig", &name, &resp.body)?;
                resp.body
            }
        };
        let enc = resize::encode_pair(&original)?;
        self.cache.put("webp", &thumb_name, &enc.thumb)?;
        self.cache.put("webp", &detail_name, &enc.detail)?;
        Ok(enc)
    }

    async fn upload(
        &mut self,
        key: String,
        source_id: &str,
        body: Vec<u8>,
    ) -> Result<(), ImagesError> {
        if self.manifest.get(&key).map(String::as_str) == Some(source_id) {
            return Ok(());
        }
        let req = r2::put_request(
            &self.params.r2,
            &key,
            "image/webp",
            body,
            (self.params.clock)(),
        )
        .map_err(|_| ImagesError::Upload)?;
        let resp = self
            .http
            .send(req)
            .await
            .map_err(|e| outbound(System::R2Upload, e))?;
        if !(200..300).contains(&resp.status) {
            return Err(ImagesError::Upload);
        }
        self.report.uploads += 1;
        self.manifest.insert(key, source_id.to_owned());
        Ok(())
    }

    async fn product(&mut self, p: &ProductSeed, picks: Vec<Candidate>) -> Result<(), ImagesError> {
        let mut rows = Vec::new();
        for (n, c) in picks.iter().enumerate() {
            let enc = self.encoded(c).await?;
            let detail_path = format!("products/{}/{n}.webp", p.id);
            let thumbnail_path = format!("products/{}/{n}-300.webp", p.id);
            self.upload(detail_path.clone(), &c.source_id, enc.detail)
                .await?;
            self.upload(thumbnail_path.clone(), &c.source_id, enc.thumb)
                .await?;
            rows.push(AttributedImage {
                thumbnail_path,
                detail_path,
                source: c.source.to_owned(),
                license: c.license.clone(),
                creator_name: c.creator.clone(),
                source_url: c.source_url.clone(),
                alt_text: c.alt.clone(),
            });
        }
        self.cache.save_manifest(&self.manifest)?;
        self.report.images += rows.len();
        self.store.replace(p.id, rows).await?;
        self.report.products += 1;
        Ok(())
    }
}

/// Runs the whole pipeline over `seed` (the generated catalogue). The query map and the
/// override file are validated first, so a bad file fails before any outbound call.
#[allow(clippy::too_many_arguments)]
pub async fn run<H: HttpPort, P: Pacer, S: ImageStore>(
    http: &H,
    pacer: &P,
    store: &S,
    cache: &Cache,
    params: &Params,
    seed: &CatalogueSeed,
    queries_yaml: &str,
    overrides_csv: &str,
) -> Result<Report, ImagesError> {
    let queries = QueryMap::parse(queries_yaml, seed)?;
    let ids: HashSet<Uuid> = seed.products.iter().map(|p| p.id).collect();
    let overrides = overrides::parse(overrides_csv, &ids, &params.domains)?;

    let mut by_slug: BTreeMap<&str, Vec<&ProductSeed>> = BTreeMap::new();
    for slug in queries.entries.keys() {
        by_slug.entry(slug.as_str()).or_default();
    }
    for p in &seed.products {
        let slug = queries
            .entries
            .keys()
            .find(|s| crate::fixture::category_id(s) == p.category_id)
            .ok_or(ImagesError::MapInvalid)?;
        by_slug.entry(slug.as_str()).or_default().push(p);
    }

    let mut pl = Pipeline {
        http,
        pacer,
        store,
        cache,
        params,
        report: Report::default(),
        manifest: cache.load_manifest(),
    };
    for (slug, products) in by_slug {
        if products.is_empty() {
            continue;
        }
        let pool = pl.build_pool(&queries.entries[slug]).await?;
        pl.report.pools += 1;
        for (i, p) in products.into_iter().enumerate() {
            let mut picks: Vec<Candidate> = deal::slots(pool.len(), i, &p.id)
                .into_iter()
                .map(|k| pool[k].clone())
                .collect();
            if let Some(o) = overrides.get(&p.id) {
                picks[0] = Candidate {
                    source_id: format!("override:{}", digest(&o.url)),
                    source: o.system.name(),
                    license: o.license.clone(),
                    creator: o.creator.clone(),
                    source_url: o.source_url.clone(),
                    download_url: o.url.clone(),
                    download_system: o.system,
                    alt: p.title_en.clone(),
                };
            }
            pl.product(p, picks).await?;
        }
    }
    Ok(pl.report)
}

/// Image-run settings, read only from `SIMIAN_*` variables (C-4). Never printed.
#[derive(Clone)]
pub struct ImagesConfig {
    pub pixabay_key: String,
    pub openverse_token: Option<String>,
    pub r2: R2Config,
    pub cache_dir: String,
}

impl std::fmt::Debug for ImagesConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImagesConfig").finish_non_exhaustive()
    }
}

impl ImagesConfig {
    pub fn from_lookup(
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<ImagesConfig, crate::config::ConfigError> {
        use crate::config::ConfigError;
        let get = |k: &str| {
            lookup(k)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let need = |k: &'static str| get(k).ok_or(ConfigError::Missing(k));
        let host = need("SIMIAN_R2_ENDPOINT_HOST")?;
        if !r2::is_endpoint_host(&host) {
            return Err(ConfigError::Invalid("SIMIAN_R2_ENDPOINT_HOST"));
        }
        Ok(ImagesConfig {
            pixabay_key: need("SIMIAN_PIXABAY_API_KEY")?,
            openverse_token: get("SIMIAN_OPENVERSE_TOKEN"),
            r2: R2Config {
                host,
                bucket: need("SIMIAN_R2_BUCKET")?,
                access_key_id: need("SIMIAN_R2_ACCESS_KEY_ID")?,
                secret_access_key: need("SIMIAN_R2_SECRET_ACCESS_KEY")?,
            },
            cache_dir: get("SIMIAN_IMAGE_CACHE_DIR").unwrap_or_else(|| ".image-cache".to_owned()),
        })
    }
}

/// The production run: generates the catalogue, applies migrations, then runs the pipeline
/// with the real client, pacer and database.
pub async fn run_production(
    pool: &simian_store::PgPool,
    timeout: std::time::Duration,
    cfg: ImagesConfig,
) -> Result<Report, crate::SeedError> {
    use std::sync::Arc;
    let seed = crate::generate::generate()?;
    simian_store::migrate(pool, crate::MIGRATION_TIMEOUT).await?;
    let rows = simian_store::flags::load_all(pool, timeout).await?;
    let (flags, _) = simian_domain::flags::Flags::from_rows(rows);
    let state = simian_store::systems::PgSystemState::new(pool.clone(), timeout);
    let client = OutboundClient::new(Arc::new(flags), Arc::new(state)).map_err(|error| {
        crate::SeedError::Outbound {
            system: "outbound_client",
            error,
        }
    })?;
    let params = Params {
        pixabay_key: cfg.pixabay_key,
        openverse_token: cfg.openverse_token,
        r2: cfg.r2,
        clock: SystemTime::now,
        domains: image_sources::approved_domains(),
    };
    let overrides = include_str!("../../../../data/image-overrides.csv");
    let report = run(
        &client,
        &pace::MinGapPacer::new(pace::MIN_GAP),
        &PgImageStore {
            pool: pool.clone(),
            timeout,
        },
        &Cache::new(cfg.cache_dir),
        &params,
        &seed,
        map::QUERIES_YAML,
        overrides,
    )
    .await?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigError;

    const VARS: [(&str, &str); 5] = [
        ("SIMIAN_R2_ENDPOINT_HOST", "acct.r2.cloudflarestorage.com"),
        ("SIMIAN_PIXABAY_API_KEY", "pk"),
        ("SIMIAN_R2_BUCKET", "media"),
        ("SIMIAN_R2_ACCESS_KEY_ID", "akid"),
        ("SIMIAN_R2_SECRET_ACCESS_KEY", "sek"),
    ];

    fn cfg(over: &[(&str, &str)]) -> Result<ImagesConfig, ConfigError> {
        ImagesConfig::from_lookup(|k| {
            over.iter()
                .chain(VARS.iter())
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_owned())
        })
    }

    #[test]
    fn story_11_3_images_config_maps_trims_and_validates() {
        let c = cfg(&[
            ("SIMIAN_R2_SECRET_ACCESS_KEY", " sek\n"),
            ("SIMIAN_OPENVERSE_TOKEN", "  "),
        ])
        .unwrap();
        assert_eq!(c.pixabay_key, "pk");
        assert_eq!(c.r2.bucket, "media");
        assert_eq!(c.r2.access_key_id, "akid");
        assert_eq!(c.r2.secret_access_key, "sek");
        assert_eq!(c.openverse_token, None);
        assert_eq!(c.cache_dir, ".image-cache");
        assert!(!format!("{c:?}").contains("sek") && !format!("{c:?}").contains("pk"));
        for (name, _) in VARS {
            assert!(matches!(cfg(&[(name, " ")]), Err(ConfigError::Missing(n)) if n == name));
        }
        for bad in ["https://acct.r2.cloudflarestorage.com", "evil.com"] {
            assert!(matches!(
                cfg(&[("SIMIAN_R2_ENDPOINT_HOST", bad)]),
                Err(ConfigError::Invalid("SIMIAN_R2_ENDPOINT_HOST"))
            ));
        }
    }

    #[test]
    fn story_11_3_outbound_refusal_exits_3_and_names_the_system() {
        let e = crate::SeedError::from(ImagesError::Outbound {
            system: "pixabay",
            error: OutboundError::Blocked,
        });
        assert_eq!(e.exit_code(), 3);
        assert!(e.message().contains("pixabay"));
    }
}

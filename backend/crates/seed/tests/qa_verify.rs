//! Story 11-4 QA additions (Eufrosina (QA)): `simian-seed verify` beyond the developer's
//! tests: the CDN host follows configuration only (AC-2), no output line carries a URL or
//! host (C-9), and the command line end to end against a seeded database (AC-1, AC-2).
//! No test calls a real system (T-3): the fake port answers in-process, and the binary is
//! refused before any I/O because no `cdn_public` row allows `verify.invalid`. The
//! `sqlx::test` cases need `DATABASE_URL` (C-B1).

use std::process::{Command, Output};
use std::sync::Mutex;
use std::time::Duration;

use simian_domain::systems::System;
use simian_integrations::http::{HeaderMap, Method, OutboundError, OutboundRequest, Response};
use simian_seed::images::HttpPort;
use simian_seed::verify::{VerifyConfig, run};
use simian_store::PgPool;
use simian_store::catalogue::ProductImagePaths;
use uuid::Uuid;

const TIMEOUT: Duration = Duration::from_secs(5);

/// Answers by a fixed rule and records every request URL.
struct Fake {
    urls: Mutex<Vec<String>>,
    answer: fn(&str) -> Result<u16, OutboundError>,
}

impl Fake {
    fn new(answer: fn(&str) -> Result<u16, OutboundError>) -> Fake {
        Fake {
            urls: Mutex::new(Vec::new()),
            answer,
        }
    }
}

impl HttpPort for Fake {
    async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        assert_eq!(req.system, System::CdnPublic);
        assert_eq!(req.method, Method::HEAD);
        self.urls.lock().unwrap().push(req.url.clone());
        (self.answer)(&req.url).map(|status| Response {
            status,
            headers: HeaderMap::new(),
            body: Vec::new(),
        })
    }
}

fn product(n: u128, paths: &[&str]) -> ProductImagePaths {
    ProductImagePaths {
        product_id: Uuid::from_u128(n),
        paths: paths.iter().map(|p| (*p).to_owned()).collect(),
    }
}

#[tokio::test]
async fn ac2_the_cdn_host_comes_only_from_configuration() {
    let products = vec![
        product(1, &["products/1/0-300.webp", "products/1/0.webp"]),
        product(2, &["products/2/0-300.webp"]),
    ];
    // The default R2 public host and an owner's custom domain: switching needs config only.
    for (raw, host) in [
        ("https://pub-0123.r2.dev", "pub-0123.r2.dev"),
        ("https://cdn.custom.example/", "cdn.custom.example"),
    ] {
        let cfg =
            VerifyConfig::from_lookup(|k| (k == "SIMIAN_CDN_BASE_URL").then(|| raw.to_owned()))
                .unwrap();
        let fake = Fake::new(|_| Ok(200));
        let report = run(&fake, &cfg.cdn_base, &products).await.unwrap();
        assert!(report.passed(), "{raw}");
        let urls = fake.urls.lock().unwrap().clone();
        assert_eq!(urls.len(), 3, "{raw}");
        for url in &urls {
            let parsed = url::Url::parse(url).unwrap();
            assert_eq!(parsed.scheme(), "https");
            assert_eq!(parsed.host_str(), Some(host), "{url}");
            assert_eq!(parsed.port(), None);
            assert!(!parsed.path().starts_with("//"), "{url}");
        }
    }
}

#[tokio::test]
async fn ac1_no_output_line_carries_a_url_or_the_cdn_host() {
    const HOST: &str = "cdn.secret-host.example";
    let products = vec![
        product(1, &["products/1/a.webp", "products/1/b.webp"]),
        product(2, &[]),
        product(3, &["products/3/a.webp"]),
        product(4, &["products/4/a.webp"]),
    ];
    let fake = Fake::new(|url| {
        if url.ends_with("/1/a.webp") {
            Ok(404)
        } else if url.ends_with("/1/b.webp") {
            Err(OutboundError::Timeout)
        } else if url.contains("/3/") {
            Ok(200)
        } else {
            Err(OutboundError::Blocked)
        }
    });
    let report = run(&fake, &format!("https://{HOST}"), &products)
        .await
        .unwrap();
    let outcome = report.outcome();
    assert_eq!(outcome.exit_code, 3);
    let lines: Vec<&String> = outcome.stdout.iter().chain(outcome.stderr.iter()).collect();
    // Two offenders, the no_image line, the summary and the stop line.
    assert_eq!(lines.len(), 5, "{lines:?}");
    for line in lines {
        assert!(!line.contains("https://"), "{line}");
        assert!(!line.contains(HOST), "{line}");
        assert!(!line.contains('\n'), "{line}");
    }
}

// ---- the command line against a seeded database ----

/// The URL of the per-test database: `DATABASE_URL` with its database name replaced.
fn test_db_url(db: &str) -> String {
    let base = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let (head, query) = match base.split_once('?') {
        Some((h, q)) => (h.to_string(), format!("?{q}")),
        None => (base.clone(), String::new()),
    };
    let scheme_end = head.find("://").map_or(0, |i| i + 3);
    let path_start = head[scheme_end..]
        .find('/')
        .map_or(head.len(), |i| scheme_end + i);
    format!("{}/{db}{query}", &head[..path_start])
}

async fn verify_cli(pool: &PgPool, cdn_base: &str) -> Output {
    let db: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(pool)
        .await
        .unwrap();
    let url = test_db_url(&db);
    let cdn = cdn_base.to_owned();
    // A generous DB timeout: the suite shares one server.
    tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_simian-seed"))
            .arg("verify")
            .env("SIMIAN_DATABASE_URL", url)
            .env("SIMIAN_DB_TIMEOUT_MS", "30000")
            .env("SIMIAN_CDN_BASE_URL", cdn)
            .output()
            .expect("run simian-seed")
    })
    .await
    .unwrap()
}

/// No `cdn_public` row allows `verify.invalid`, so the first HEAD is refused before I/O:
/// today `outbound_not_approved` (exit 3); once the owner approves a row for another
/// domain, `outbound_host_not_allowed` (exit 1). Either way the command fails naming
/// `cdn_public` and still prints its summary.
#[sqlx::test(migrations = "../../migrations")]
async fn ac1_ac2_cli_verify_on_a_seeded_catalogue_fails_naming_cdn_public(pool: PgPool) {
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    let out = verify_cli(&pool, "https://verify.invalid").await;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let code = out.status.code();
    assert!(matches!(code, Some(1 | 3)), "{code:?} {stderr}");
    assert!(stderr.contains("system=cdn_public"), "{stderr}");
    if code == Some(3) {
        assert!(stderr.contains("outbound_not_approved"), "{stderr}");
    }
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        vec!["simian-seed: verify products=48 paths=1 offenders=0"],
        "{stdout}"
    );
    assert!(!stdout.contains("verify.invalid") && !stderr.contains("verify.invalid"));
    assert!(!stderr.contains("postgres://"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_cli_verify_on_an_empty_catalogue_exits_1_seed_verify_no_products(pool: PgPool) {
    let out = verify_cli(&pool, "https://verify.invalid").await;
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("seed_verify_no_products"), "{stderr}");
    assert!(!stderr.contains("verify.invalid"));
}

/// A product without any image is an offender even before any CDN call is made: with only
/// image-less products the command lists each one and exits 1 without a request.
#[sqlx::test(migrations = "../../migrations")]
async fn ac1_cli_verify_lists_every_product_without_an_image_and_exits_1(pool: PgPool) {
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    sqlx::query("DELETE FROM product_images")
        .execute(&pool)
        .await
        .unwrap();
    let out = verify_cli(&pool, "https://verify.invalid").await;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 49, "{stdout}");
    assert!(
        lines[..48]
            .iter()
            .all(|l| l.starts_with("offender ") && l.ends_with(" no_image"))
    );
    assert_eq!(
        lines[48],
        "simian-seed: verify products=48 paths=0 offenders=48"
    );
    assert_eq!(
        stderr.trim_end(),
        "simian-seed: error seed_verify_failed offenders=48"
    );
}

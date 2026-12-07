//! Story 11-4: `simian-seed verify` over a fake [`HttpPort`] (T-3: no test calls a real
//! system). The `sqlx::test` cases need `DATABASE_URL` (C-B1).

use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

use simian_domain::systems::System;
use simian_integrations::http::{HeaderMap, Method, OutboundError, OutboundRequest, Response};
use simian_seed::config::ConfigError;
use simian_seed::images::HttpPort;
use simian_seed::verify::{Offender, Reason, VerifyConfig, VerifyError, run};
use simian_store::PgPool;
use simian_store::catalogue::ProductImagePaths;
use uuid::Uuid;

const BASE: &str = "https://cdn.simian.example";
const TIMEOUT: Duration = Duration::from_secs(5);

/// Answers each path by a fixed rule and records every request.
struct Fake {
    calls: Mutex<Vec<(System, Method, String)>>,
    answer: fn(&str) -> Result<u16, OutboundError>,
}

impl Fake {
    fn new(answer: fn(&str) -> Result<u16, OutboundError>) -> Fake {
        Fake {
            calls: Mutex::new(Vec::new()),
            answer,
        }
    }
    fn urls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|c| c.2.clone())
            .collect()
    }
}

impl HttpPort for Fake {
    async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        self.calls
            .lock()
            .unwrap()
            .push((req.system, req.method.clone(), req.url.clone()));
        (self.answer)(&req.url).map(|status| Response {
            status,
            headers: HeaderMap::new(),
            body: Vec::new(),
        })
    }
}

fn id(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn product(n: u128, images: usize) -> ProductImagePaths {
    ProductImagePaths {
        product_id: id(n),
        paths: (0..images)
            .flat_map(|i| {
                [
                    format!("products/{n}/{i}-300.webp"),
                    format!("products/{n}/{i}.webp"),
                ]
            })
            .collect(),
    }
}

#[tokio::test]
async fn ac1_no_image_and_404_are_reported_and_every_other_path_is_still_checked() {
    let products = vec![product(1, 2), product(2, 0), product(3, 1)];
    let fake = Fake::new(|url| {
        Ok(if url.ends_with("/products/1/0.webp") {
            404
        } else {
            200
        })
    });
    let report = run(&fake, BASE, &products).await.unwrap();
    // 4 paths of product 1 and 2 of product 3; product 2 is never requested.
    assert_eq!(fake.urls().len(), 6);
    assert_eq!(report.products, 3);
    assert_eq!(report.paths, 6);
    assert_eq!(
        report.offenders,
        vec![
            Offender {
                product_id: id(1),
                reason: Reason::Status {
                    status: 404,
                    path: "products/1/0.webp".into()
                },
            },
            Offender {
                product_id: id(2),
                reason: Reason::NoImage,
            },
        ]
    );
    assert!(!report.passed());
    let lines: Vec<String> = report.offenders.iter().map(|o| o.to_string()).collect();
    assert_eq!(
        lines,
        vec![
            format!("offender {} http_404 products/1/0.webp", id(1)),
            format!("offender {} no_image", id(2)),
        ]
    );
    // C-9: an offender line never carries the full URL.
    assert!(lines.iter().all(|l| !l.contains("https://")));
}

#[tokio::test]
async fn ac1_request_errors_are_offenders_and_the_run_goes_on() {
    let products = vec![product(1, 2)];
    let fake = Fake::new(|url| {
        if url.ends_with("/0-300.webp") {
            Err(OutboundError::Timeout)
        } else if url.ends_with("/0.webp") {
            Err(OutboundError::Redirect)
        } else if url.ends_with("/1-300.webp") {
            Err(OutboundError::Connect)
        } else {
            Err(OutboundError::Transport)
        }
    });
    let report = run(&fake, BASE, &products).await.unwrap();
    assert_eq!(fake.urls().len(), 4);
    let lines: Vec<String> = report.offenders.iter().map(|o| o.to_string()).collect();
    assert_eq!(
        lines,
        vec![
            format!("offender {} outbound_timeout products/1/0-300.webp", id(1)),
            format!("offender {} outbound_redirect products/1/0.webp", id(1)),
            format!("offender {} outbound_connect products/1/1-300.webp", id(1)),
            format!("offender {} outbound_transport products/1/1.webp", id(1)),
        ]
    );
}

#[tokio::test]
async fn ac1_ac2_all_200_sends_one_head_per_path_as_cdn_public_and_passes() {
    let products = vec![product(1, 1), product(2, 2)];
    let fake = Fake::new(|_| Ok(200));
    // A trailing `/` on the base is joined without a double slash.
    let report = run(&fake, "https://cdn.simian.example/", &products)
        .await
        .unwrap();
    assert!(report.passed());
    assert_eq!((report.products, report.paths), (2, 6));
    let calls = fake.calls.lock().unwrap().clone();
    assert!(
        calls
            .iter()
            .all(|(s, m, _)| *s == System::CdnPublic && *m == Method::HEAD)
    );
    let expected: Vec<String> = products
        .iter()
        .flat_map(|p| p.paths.iter().map(|path| format!("{BASE}/{path}")))
        .collect();
    assert_eq!(fake.urls(), expected);
}

#[tokio::test]
async fn ac1_any_non_200_status_is_an_offender() {
    let fake = Fake::new(|url| Ok(if url.ends_with("-300.webp") { 204 } else { 500 }));
    let report = run(&fake, BASE, &[product(7, 1)]).await.unwrap();
    let lines: Vec<String> = report.offenders.iter().map(|o| o.to_string()).collect();
    assert_eq!(
        lines,
        vec![
            format!("offender {} http_204 products/7/0-300.webp", id(7)),
            format!("offender {} http_500 products/7/0.webp", id(7)),
        ]
    );
}

#[tokio::test]
async fn ac2_a_refused_system_stops_at_the_first_call_and_exits_3_naming_cdn_public() {
    let at = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
    for (error, exit) in [
        (OutboundError::NotApproved, 3),
        (OutboundError::Blocked, 3),
        (OutboundError::Throttled { retry_at: at }, 3),
        (OutboundError::SwitchedOff, 1),
        (OutboundError::HostNotAllowed, 1),
        (OutboundError::StateUnavailable, 1),
    ] {
        let fake = Fake {
            calls: Mutex::new(Vec::new()),
            answer: match error {
                OutboundError::NotApproved => |_| Err(OutboundError::NotApproved),
                OutboundError::Blocked => |_| Err(OutboundError::Blocked),
                OutboundError::Throttled { .. } => |_| {
                    Err(OutboundError::Throttled {
                        retry_at: UNIX_EPOCH + Duration::from_secs(1_900_000_000),
                    })
                },
                OutboundError::SwitchedOff => |_| Err(OutboundError::SwitchedOff),
                OutboundError::HostNotAllowed => |_| Err(OutboundError::HostNotAllowed),
                _ => |_| Err(OutboundError::StateUnavailable),
            },
        };
        let report = run(&fake, BASE, &[product(1, 2), product(2, 1)])
            .await
            .unwrap();
        assert_eq!(fake.urls().len(), 1, "{error:?}");
        assert_eq!(report.stopped, Some(error));
        assert!(!report.passed());
        let outcome = report.outcome();
        assert_eq!(outcome.exit_code, exit, "{error:?}");
        let line = outcome.stderr.unwrap();
        assert!(
            line.starts_with(&format!(
                "simian-seed: error {} system=cdn_public",
                error.code()
            )),
            "{line}"
        );
    }
}

#[tokio::test]
async fn ac1_offenders_found_before_a_refusal_are_still_listed() {
    let fake = Fake::new(|url| {
        if url.contains("/products/1/") {
            Ok(404)
        } else {
            Err(OutboundError::Blocked)
        }
    });
    let report = run(&fake, BASE, &[product(1, 1), product(2, 1), product(3, 1)])
        .await
        .unwrap();
    assert_eq!(fake.urls().len(), 3);
    let outcome = report.outcome();
    assert_eq!(outcome.exit_code, 3);
    assert_eq!(
        outcome.stdout,
        vec![
            format!("offender {} http_404 products/1/0-300.webp", id(1)),
            format!("offender {} http_404 products/1/0.webp", id(1)),
            "simian-seed: verify products=3 paths=3 offenders=2".to_owned(),
        ]
    );
    assert_eq!(
        outcome.stderr.as_deref(),
        Some("simian-seed: error outbound_blocked system=cdn_public")
    );
}

#[tokio::test]
async fn ac1_command_output_exits_1_with_offenders_and_0_when_clean() {
    let products = vec![product(1, 1), product(2, 0)];
    let bad = run(&Fake::new(|_| Ok(200)), BASE, &products).await.unwrap();
    let outcome = bad.outcome();
    assert_eq!(outcome.exit_code, 1);
    assert_eq!(
        outcome.stdout,
        vec![
            format!("offender {} no_image", id(2)),
            "simian-seed: verify products=2 paths=2 offenders=1".to_owned(),
        ]
    );
    assert_eq!(
        outcome.stderr.as_deref(),
        Some("simian-seed: error seed_verify_failed offenders=1")
    );

    let good = run(&Fake::new(|_| Ok(200)), BASE, &products[..1])
        .await
        .unwrap();
    let outcome = good.outcome();
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(outcome.stderr, None);
    assert_eq!(
        outcome.stdout,
        vec!["simian-seed: verify products=1 paths=2 offenders=0".to_owned()]
    );
}

#[tokio::test]
async fn ac1_empty_catalogue_is_seed_verify_no_products() {
    let fake = Fake::new(|_| Ok(200));
    let err = run(&fake, BASE, &[]).await.unwrap_err();
    assert_eq!(err, VerifyError::NoProducts);
    let e = simian_seed::SeedError::from(err);
    assert_eq!(e.code(), "seed_verify_no_products");
    assert_eq!(e.exit_code(), 1);
    assert!(fake.urls().is_empty());
}

fn cfg(value: Option<&str>) -> Result<VerifyConfig, ConfigError> {
    VerifyConfig::from_lookup(|k| {
        assert_eq!(k, "SIMIAN_CDN_BASE_URL");
        value.map(str::to_owned)
    })
}

#[test]
fn ac2_cdn_base_url_must_be_a_plain_https_origin() {
    for ok in ["https://cdn.simian.example", "https://cdn.simian.example/"] {
        assert_eq!(cfg(Some(ok)).unwrap().cdn_base, BASE, "{ok}");
    }
    for missing in [None, Some(""), Some("  ")] {
        assert_eq!(
            cfg(missing),
            Err(ConfigError::Missing("SIMIAN_CDN_BASE_URL"))
        );
    }
    for bad in [
        "http://cdn.simian.example",
        "cdn.simian.example",
        "https://",
        "https:///",
        "https://cdn.simian.example:443",
        "https://cdn.simian.example:8443/",
        "https://user@cdn.simian.example",
        "https://user:pw@cdn.simian.example",
        "https://cdn.simian.example/images",
        "https://cdn.simian.example/?a=1",
        "https://cdn.simian.example?a=1",
        "https://cdn.simian.example#x",
        "https://cdn.simian.example//",
        "ftp://cdn.simian.example",
    ] {
        assert_eq!(
            cfg(Some(bad)),
            Err(ConfigError::Invalid("SIMIAN_CDN_BASE_URL")),
            "{bad}"
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_store_lists_every_product_with_its_paths_in_order(pool: PgPool) {
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    let all = simian_store::catalogue::list_product_image_paths(&pool, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(all.len(), 48);
    let ids: Vec<Uuid> = all.iter().map(|p| p.product_id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    for p in &all {
        let expected: Vec<String> =
            simian_store::catalogue::product_images(&pool, TIMEOUT, p.product_id)
                .await
                .unwrap()
                .into_iter()
                .flat_map(|i| [i.thumbnail_path, i.detail_path])
                .collect();
        assert_eq!(p.paths, expected);
    }

    // A product whose images are gone is still listed, with no paths.
    let bare = all[0].product_id;
    sqlx::query("DELETE FROM product_images WHERE product_id = $1")
        .bind(bare)
        .execute(&pool)
        .await
        .unwrap();
    let after = simian_store::catalogue::list_product_image_paths(&pool, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(after.len(), 48);
    assert_eq!(after[0].product_id, bare);
    assert!(after[0].paths.is_empty());
}

/// The production path writes no catalogue row and is refused before any I/O while `cdn_public`
/// is not approved, switched off or off its pinned host (the base below is never a row
/// domain).
#[sqlx::test(migrations = "../../migrations")]
async fn ac2_production_verify_is_refused_before_io_and_writes_no_catalogue_row(pool: PgPool) {
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM product_images")
        .fetch_one(&pool)
        .await
        .unwrap();
    let cfg = VerifyConfig {
        cdn_base: "https://verify.invalid".into(),
    };
    let report = simian_seed::verify::run_production(&pool, TIMEOUT, cfg)
        .await
        .unwrap();
    assert_eq!(report.paths, 1);
    assert!(report.offenders.is_empty());
    assert!(
        matches!(
            report.stopped,
            Some(
                OutboundError::NotApproved
                    | OutboundError::SwitchedOff
                    | OutboundError::HostNotAllowed
            )
        ),
        "{:?}",
        report.stopped
    );
    let outcome = report.outcome();
    assert!(outcome.stderr.unwrap().contains("system=cdn_public"));
    assert_ne!(outcome.exit_code, 0);
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM product_images")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(before, after);
}

//! Story 2-3 QA tests (Eufrosina (QA)): the reqwest transport's fixed rules (AC-3,
//! AC-4) and the `dev-sources` gate (AC-5), complementing `tests.rs`. Local loopback
//! sockets only; no external system is contacted.

use std::sync::Arc;
use std::time::Duration;

use simian_domain::flags::Flags;
use simian_domain::systems::System;

use super::*;

/// The body of `ReqwestTransport::new`, where every reqwest client is built.
fn transport_builder_source() -> &'static str {
    let src = include_str!("mod.rs");
    let start = src
        .find("pub fn new() -> Result<ReqwestTransport, OutboundError>")
        .expect("ReqwestTransport::new");
    let end = start + src[start..].find("\nfn classify").expect("end of impl");
    &src[start..end]
}

// ---- AC-4: no redirects, no proxy, fixed honest User-Agent ----

#[test]
fn story_2_3_ac4_user_agent_is_fixed_and_honest() {
    assert_eq!(USER_AGENT, format!("simian/{}", env!("CARGO_PKG_VERSION")));
    for fake in ["Mozilla", "Chrome", "Safari", "curl", "python", "Go-http"] {
        assert!(!USER_AGENT.contains(fake), "User-Agent impersonates {fake}");
    }
}

#[test]
fn story_2_3_ac4_every_client_has_no_redirect_no_proxy_and_the_fixed_user_agent() {
    let body = transport_builder_source();
    assert_eq!(
        include_str!("mod.rs")
            .matches("reqwest::Client::builder()")
            .count(),
        1,
        "reqwest clients are built in one place only"
    );
    for rule in [
        ".redirect(reqwest::redirect::Policy::none())",
        ".no_proxy()",
        ".user_agent(USER_AGENT)",
        ".https_only(true)",
    ] {
        assert!(body.contains(rule), "client builder lacks {rule}");
    }
    // A caller cannot replace the fixed User-Agent per request.
    let send = include_str!("mod.rs");
    assert!(send.contains("headers.remove(reqwest::header::USER_AGENT)"));
}

#[tokio::test]
async fn story_2_3_ac4_transport_refuses_plain_http_without_connecting() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let t = ReqwestTransport::new().unwrap();
    let e = t
        .send(&OutboundRequest::get(
            System::Fcm,
            format!("http://127.0.0.1:{port}/"),
        ))
        .await
        .unwrap_err();
    assert_eq!(e, TransportError::Other);
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock,
        "plain http must not open a connection"
    );
}

#[tokio::test]
async fn story_2_3_ac4_transport_connects_directly_and_speaks_tls() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let t = ReqwestTransport::new().unwrap();
    let send = tokio::spawn(async move {
        t.send(&OutboundRequest::get(
            System::Fcm,
            format!("https://127.0.0.1:{port}/"),
        ))
        .await
    });
    // Safety bound only; the assertion is on what arrives, not on timing (T-5).
    let (stream, _) = tokio::time::timeout(Duration::from_secs(30), listener.accept())
        .await
        .expect("the transport connected to the target directly")
        .unwrap();
    let mut first = [0u8; 1];
    loop {
        stream.readable().await.unwrap();
        match stream.try_read(&mut first) {
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(e) => panic!("read: {e}"),
        }
    }
    assert_eq!(first[0], 0x16, "first record is a TLS handshake");
    drop(stream);
    assert!(send.await.unwrap().is_err());
}

// ---- AC-3: the per-variant timeouts reach the client ----

#[test]
fn story_2_3_ac3_client_builder_applies_the_variant_timeouts() {
    let body = transport_builder_source();
    assert!(body.contains("for &system in System::ALL"));
    assert!(body.contains(".connect_timeout(p.connect_timeout)"));
    assert!(body.contains(".timeout(p.request_timeout)"));
}

// ---- AC-1: the production client refuses unapproved variants ----

#[tokio::test]
async fn story_2_3_ac1_production_client_refuses_variants_without_an_approved_row() {
    let c = OutboundClient::new(
        Arc::new(Flags::default()),
        Arc::new(super::tests::FakeState::default()),
    )
    .unwrap();
    for &s in System::ALL {
        let approved = register::find(register::embedded(), s.name()).is_some_and(|r| r.approved());
        if approved {
            continue;
        }
        let e = c
            .send(OutboundRequest::get(s, "https://127.0.0.1/"))
            .await
            .unwrap_err();
        assert_eq!(e, OutboundError::NotApproved, "{}", s.name());
    }
}

// ---- AC-5: dev-only variants compile only under `dev-sources` ----

#[cfg(not(feature = "dev-sources"))]
#[test]
fn story_2_3_ac5_dev_variants_absent_without_dev_sources() {
    let names: Vec<&str> = System::ALL.iter().map(|s| s.name()).collect();
    for dev in ["dummyjson", "fakestoreapi", "lorem_picsum"] {
        assert!(!names.contains(&dev), "{dev} compiled without dev-sources");
    }
}

#[cfg(feature = "dev-sources")]
#[test]
fn story_2_3_ac5_dev_variants_present_with_dev_sources() {
    let names: Vec<&str> = System::ALL.iter().map(|s| s.name()).collect();
    for dev in ["dummyjson", "fakestoreapi", "lorem_picsum"] {
        assert!(names.contains(&dev), "{dev} missing under dev-sources");
    }
}

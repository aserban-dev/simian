//! Cloudflare R2 upload by AWS Signature V4 (region `auto`, service `s3`), story 11-3.
//! [`put_request`] only builds the signed `PUT`; the seed sends it through
//! [`crate::http::OutboundClient`] as system `r2_upload`. The timestamp is injected (T-5).
//! The secret key never leaves this function: nothing here logs or prints (C-9).

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use simian_domain::systems::System;

use crate::http::{HeaderName, HeaderValue, OutboundRequest};

const REGION: &str = "auto";
/// Every R2 S3 endpoint host ends with this: `<account_id>.r2.cloudflarestorage.com` or the
/// jurisdiction form `<account_id>.eu.r2.cloudflarestorage.com`.
pub const HOST_SUFFIX: &str = ".r2.cloudflarestorage.com";

/// Whether `host` is a bare R2 endpoint host: no scheme, path, port or userinfo, and a
/// non-empty label before [`HOST_SUFFIX`].
pub fn is_endpoint_host(host: &str) -> bool {
    host.strip_suffix(HOST_SUFFIX).is_some_and(|account| {
        !account.is_empty()
            && account
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
    })
}
const SERVICE: &str = "s3";

/// Where and as whom to upload. Never printed (see the redacting `Debug`).
#[derive(Clone)]
pub struct R2Config {
    /// `<account_id>.r2.cloudflarestorage.com` (or the `.eu.` form).
    pub host: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl std::fmt::Debug for R2Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("R2Config").finish_non_exhaustive()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The request could not be signed. HMAC-SHA256 takes a key of any length, so this is not
/// expected; it is returned rather than panicking (C-B6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("r2 request could not be signed")]
pub struct SignError;

fn hmac(key: &[u8], data: &str) -> Result<Vec<u8>, SignError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| SignError)?;
    mac.update(data.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

/// The SigV4 signing key for a `YYYYMMDD` date.
pub fn signing_key(
    secret: &str,
    date: &str,
    region: &str,
    service: &str,
) -> Result<Vec<u8>, SignError> {
    let k = hmac(format!("AWS4{secret}").as_bytes(), date)?;
    let k = hmac(&k, region)?;
    let k = hmac(&k, service)?;
    hmac(&k, "aws4_request")
}

/// `YYYYMMDDTHHMMSSZ` of `t` (UTC).
pub fn amz_date(t: SystemTime) -> String {
    let secs = t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    // Civil date from days since 1970-01-01 (Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn encode_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A signed `PUT https://<host>/<bucket>/<key>` of `body`. `key` is a slash-separated object
/// key such as `products/<id>/0.webp`. The request is marked idempotent: a same-key rewrite
/// stores the same bytes.
pub fn put_request(
    cfg: &R2Config,
    key: &str,
    content_type: &str,
    body: Vec<u8>,
    now: SystemTime,
) -> Result<OutboundRequest, SignError> {
    let stamp = amz_date(now);
    let date = &stamp[..8];
    let path = format!(
        "/{}/{}",
        encode_segment(&cfg.bucket),
        key.split('/')
            .map(encode_segment)
            .collect::<Vec<_>>()
            .join("/")
    );
    let payload_hash = hex(&Sha256::digest(&body));
    let signed = "content-type;host;x-amz-content-sha256;x-amz-date";
    let canonical = format!(
        "PUT\n{path}\n\ncontent-type:{content_type}\nhost:{}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{stamp}\n\n{signed}\n{payload_hash}",
        cfg.host
    );
    let scope = format!("{date}/{REGION}/{SERVICE}/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}",
        hex(&Sha256::digest(canonical.as_bytes()))
    );
    let k = signing_key(&cfg.secret_access_key, date, REGION, SERVICE)?;
    let signature = hex(&hmac(&k, &to_sign)?);
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed}, Signature={signature}",
        cfg.access_key_id
    );
    let mut req = OutboundRequest::new(
        System::R2Upload,
        crate::http::Method::PUT,
        format!("https://{}{path}", cfg.host),
    )
    .body(body)
    .idempotent();
    for (name, value) in [
        ("content-type", content_type.to_owned()),
        ("x-amz-content-sha256", payload_hash),
        ("x-amz-date", stamp),
        ("authorization", authorization),
    ] {
        // A header that cannot be sent would break the signature: refuse, never drop it.
        let v = HeaderValue::from_str(&value).map_err(|_| SignError)?;
        req = req.header(HeaderName::from_static(name), v);
    }
    Ok(req)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn signing_key_matches_the_aws_documented_example() {
        let k = signing_key(
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            "20150830",
            "us-east-1",
            "iam",
        )
        .unwrap();
        assert_eq!(
            hex(&k),
            "c4afb1cc5771d871763a393e44b703571b55cc28424d1a5e86da6ed3c154a4b9"
        );
    }

    #[test]
    fn endpoint_host_is_a_bare_r2_host() {
        assert!(is_endpoint_host("acct.r2.cloudflarestorage.com"));
        assert!(is_endpoint_host("acct.eu.r2.cloudflarestorage.com"));
        for bad in [
            ".r2.cloudflarestorage.com",
            "r2.cloudflarestorage.com",
            "acct.r2.cloudflarestorage.com:443",
            "https://acct.r2.cloudflarestorage.com",
            "u@acct.r2.cloudflarestorage.com",
            "acct.r2.cloudflarestorage.com/x",
            "evil.com",
        ] {
            assert!(!is_endpoint_host(bad), "{bad}");
        }
    }

    #[test]
    fn amz_date_formats_utc() {
        let t = UNIX_EPOCH + Duration::from_secs(1_433_116_800 + 3 * 3600 + 4 * 60 + 5);
        assert_eq!(amz_date(t), "20150601T030405Z");
        assert_eq!(amz_date(UNIX_EPOCH), "19700101T000000Z");
    }

    #[test]
    fn put_request_is_signed_for_region_auto_service_s3() {
        let cfg = R2Config {
            host: "acct.r2.cloudflarestorage.com".into(),
            bucket: "media".into(),
            access_key_id: "AKID".into(),
            secret_access_key: "sek".into(),
        };
        let now = UNIX_EPOCH + Duration::from_secs(1_433_116_800);
        let a = put_request(&cfg, "products/x/0.webp", "image/webp", vec![1, 2], now).unwrap();
        let b = put_request(&cfg, "products/x/0.webp", "image/webp", vec![1, 2], now).unwrap();
        assert_eq!(
            a.url,
            "https://acct.r2.cloudflarestorage.com/media/products/x/0.webp"
        );
        let auth = a.headers.get("authorization").unwrap().to_str().unwrap();
        assert!(auth.starts_with(
            "AWS4-HMAC-SHA256 Credential=AKID/20150601/auto/s3/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature="
        ));
        assert_eq!(a.headers, b.headers);
        // Expected values computed independently (Python hashlib/hmac, SigV4 as documented).
        assert_eq!(
            a.headers.get("x-amz-content-sha256").unwrap(),
            "a12871fee210fb8619291eaea194581cbd2531e4b23759d225f6806923f63222"
        );
        assert!(auth.ends_with(
            "Signature=6dcb8c0fb1165075036843d5f2adc783c4e2eb4f77bebdfb4f1c19110834c359"
        ));
        let bad = R2Config {
            access_key_id: "AK\nID".into(),
            ..cfg.clone()
        };
        assert_eq!(
            put_request(&bad, "k", "image/webp", vec![], now).err(),
            Some(SignError)
        );
        assert!(!format!("{cfg:?}").contains("sek"));
    }
}

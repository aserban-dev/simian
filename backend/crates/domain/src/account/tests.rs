use super::*;

const PROJECT: &str = "simian-dev";
const NOW: i64 = 1_800_000_000;

fn good() -> Claims {
    Claims {
        iss: format!("{ISSUER_PREFIX}{PROJECT}"),
        aud: PROJECT.to_string(),
        sub: "uid-123".to_string(),
        exp: NOW + 3600,
        iat: NOW - 10,
    }
}

#[test]
fn story_4_2_ac1_valid_claims_return_uid() {
    let c = good();
    assert_eq!(validate_claims(&c, PROJECT, NOW), Ok("uid-123"));
}

#[test]
fn story_4_2_ac1_iat_equal_to_now_is_accepted() {
    let c = Claims { iat: NOW, ..good() };
    assert!(validate_claims(&c, PROJECT, NOW).is_ok());
}

#[test]
fn story_4_2_ac2_bad_issuer_is_refused() {
    for iss in [
        "https://securetoken.google.com/other".to_string(),
        "https://evil.example/simian-dev".to_string(),
        format!("{ISSUER_PREFIX}{PROJECT}/"),
        String::new(),
    ] {
        let c = Claims { iss, ..good() };
        assert_eq!(
            validate_claims(&c, PROJECT, NOW),
            Err(TokenError::BadIssuer)
        );
    }
}

#[test]
fn story_4_2_ac2_empty_project_id_refuses_everything() {
    let c = Claims {
        iss: ISSUER_PREFIX.to_string(),
        aud: String::new(),
        ..good()
    };
    assert_eq!(validate_claims(&c, "", NOW), Err(TokenError::BadIssuer));
}

#[test]
fn story_4_2_ac2_bad_audience_is_refused() {
    let c = Claims {
        aud: "other".to_string(),
        ..good()
    };
    assert_eq!(
        validate_claims(&c, PROJECT, NOW),
        Err(TokenError::BadAudience)
    );
}

#[test]
fn story_4_2_ac2_bad_subject_is_refused() {
    for sub in [String::new(), "x".repeat(MAX_UID_LEN + 1)] {
        let c = Claims { sub, ..good() };
        assert_eq!(
            validate_claims(&c, PROJECT, NOW),
            Err(TokenError::BadSubject)
        );
    }
    let c = Claims {
        sub: "x".repeat(MAX_UID_LEN),
        ..good()
    };
    assert!(validate_claims(&c, PROJECT, NOW).is_ok());
}

#[test]
fn story_4_2_ac2_expired_token_is_refused() {
    for exp in [NOW, NOW - 1] {
        let c = Claims { exp, ..good() };
        assert_eq!(validate_claims(&c, PROJECT, NOW), Err(TokenError::Expired));
    }
}

#[test]
fn story_4_2_ac2_future_iat_is_refused() {
    let c = Claims {
        iat: NOW + 1,
        ..good()
    };
    assert_eq!(
        validate_claims(&c, PROJECT, NOW),
        Err(TokenError::IssuedInFuture)
    );
}

#[test]
fn story_4_2_ac5_error_codes_are_stable_and_distinct() {
    let all = [
        TokenError::Missing,
        TokenError::Malformed,
        TokenError::UnknownKey,
        TokenError::BadSignature,
        TokenError::BadIssuer,
        TokenError::BadAudience,
        TokenError::BadSubject,
        TokenError::Expired,
        TokenError::IssuedInFuture,
        TokenError::Deleted,
        TokenError::KeysUnavailable,
    ];
    let mut codes: Vec<_> = all.iter().map(|e| e.code()).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), all.len());
}

#[test]
fn story_4_2_ac4_empty_patch_is_detected() {
    assert!(PreferencesPatch::default().is_empty());
    let p = PreferencesPatch {
        notifications_enabled: Some(true),
        ..Default::default()
    };
    assert!(!p.is_empty());
}

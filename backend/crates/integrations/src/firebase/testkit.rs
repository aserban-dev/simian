//! Test-only helpers (feature `testkit`): RSA keys generated at test time (no key is
//! ever committed), RS256 token signing and an in-memory [`KeySource`].

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::rand::SystemRandom;
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use rsa::RsaPrivateKey;
use rsa::pkcs8::EncodePrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::Value;

use super::{KeyFetchError, KeyFuture, KeySet, KeySource, PublicKey};

/// An RSA-2048 key pair that signs RS256 tokens.
pub struct TestKey {
    pair: RsaKeyPair,
    public: PublicKey,
}

impl TestKey {
    pub fn generate() -> TestKey {
        let private = RsaPrivateKey::new(&mut rand_core::OsRng, 2048).expect("generate key");
        let der = private.to_pkcs8_der().expect("pkcs8");
        let pair = RsaKeyPair::from_pkcs8(der.as_bytes()).expect("ring accepts key");
        let public = PublicKey {
            n: private.n().to_bytes_be(),
            e: private.e().to_bytes_be(),
        };
        TestKey { pair, public }
    }

    pub fn public(&self) -> PublicKey {
        self.public.clone()
    }

    /// `header.payload.signature` with the given JSON header and claims.
    pub fn sign(&self, header: &Value, claims: &Value) -> String {
        let enc = |v: &Value| URL_SAFE_NO_PAD.encode(v.to_string());
        let input = format!("{}.{}", enc(header), enc(claims));
        let mut sig = vec![0u8; self.pair.public().modulus_len()];
        self.pair
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                input.as_bytes(),
                &mut sig,
            )
            .expect("sign");
        format!("{input}.{}", URL_SAFE_NO_PAD.encode(sig))
    }
}

/// A [`KeySource`] whose keys the test sets; counts fetches and can be made to fail.
#[derive(Default)]
pub struct MemoryKeySource {
    set: Mutex<KeySet>,
    fetches: AtomicUsize,
    failing: AtomicBool,
}

impl MemoryKeySource {
    pub fn new(set: KeySet) -> MemoryKeySource {
        MemoryKeySource {
            set: Mutex::new(set),
            ..Default::default()
        }
    }

    pub fn set(&self, set: KeySet) {
        *self.set.lock().unwrap() = set;
    }

    pub fn set_failing(&self, failing: bool) {
        self.failing.store(failing, Ordering::SeqCst);
    }

    pub fn fetches(&self) -> usize {
        self.fetches.load(Ordering::SeqCst)
    }
}

impl KeySource for MemoryKeySource {
    fn fetch(&self) -> KeyFuture<'_> {
        Box::pin(async move {
            self.fetches.fetch_add(1, Ordering::SeqCst);
            if self.failing.load(Ordering::SeqCst) {
                return Err(KeyFetchError);
            }
            Ok(self.set.lock().unwrap().clone())
        })
    }
}

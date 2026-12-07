//! The local cache of a seed run (`SIMIAN_IMAGE_CACHE_DIR`): search responses, originals,
//! encoded WebPs and the upload manifest (R2 key -> source id). A second run over the same
//! directory makes no image-API call and no upload (story 11-3, AC-5), and honours the
//! "one-time seed, never a re-crawl" condition of the Pixabay register row.

use std::collections::BTreeMap;
use std::path::PathBuf;

use sha1::{Digest, Sha1};

use super::ImagesError;

/// Lower-case hex SHA-1 of `s`: a file name that is safe whatever `s` holds.
pub fn digest(s: &str) -> String {
    Sha1::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    pub fn new(dir: impl Into<PathBuf>) -> Cache {
        Cache { dir: dir.into() }
    }

    fn path(&self, kind: &str, name: &str) -> PathBuf {
        self.dir.join(kind).join(name)
    }

    pub fn get(&self, kind: &str, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.path(kind, name)).ok()
    }

    pub fn put(&self, kind: &str, name: &str, bytes: &[u8]) -> Result<(), ImagesError> {
        let p = self.path(kind, name);
        let dir = p.parent().ok_or(ImagesError::Cache)?;
        std::fs::create_dir_all(dir).map_err(|_| ImagesError::Cache)?;
        // Write then rename, so an interrupted run never leaves a half file that looks cached.
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, bytes).map_err(|_| ImagesError::Cache)?;
        std::fs::rename(&tmp, &p).map_err(|_| ImagesError::Cache)
    }

    pub fn load_manifest(&self) -> BTreeMap<String, String> {
        std::fs::read(self.dir.join("manifest.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save_manifest(&self, manifest: &BTreeMap<String, String>) -> Result<(), ImagesError> {
        let bytes = serde_json::to_vec(manifest).map_err(|_| ImagesError::Cache)?;
        self.put("", "manifest.json", &bytes)
    }
}

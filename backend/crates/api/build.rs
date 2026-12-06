//! Embeds `docs/source-register.md` and `contract/client-integrations.yaml` (AD-21,
//! ADR 0045). Outside the repository (the image is built with context `backend/`), a
//! missing file embeds as empty text, so `GET /config` forces every external key false
//! (fail-closed) instead of failing the build.

use std::path::Path;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = Path::new(&manifest).join("../../..");
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    for (src, dst) in [
        ("docs/source-register.md", "source-register.md"),
        (
            "contract/client-integrations.yaml",
            "client-integrations.yaml",
        ),
    ] {
        let path = root.join(src);
        println!("cargo:rerun-if-changed={}", path.display());
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(Path::new(&out).join(dst), text).expect("write OUT_DIR");
    }
}

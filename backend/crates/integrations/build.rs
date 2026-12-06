//! Embeds `docs/source-register.md` for the outbound client's approval check (S-1,
//! ADR 0043 item 1). Outside the repository (the image is built with context `backend/`),
//! a missing file embeds as empty text, so every system is refused (fail-closed).

use std::path::Path;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let path = Path::new(&manifest).join("../../../docs/source-register.md");
    println!("cargo:rerun-if-changed={}", path.display());
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    std::fs::write(Path::new(&out).join("source-register.md"), text).expect("write OUT_DIR");
}

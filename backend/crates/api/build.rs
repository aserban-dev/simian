fn main() {
    // DB-backed tests run only when SIMIAN_TEST_DATABASE_URL is set at build time;
    // otherwise they are compiled with `#[ignore]` and reported as ignored.
    println!("cargo::rustc-check-cfg=cfg(simian_db)");
    println!("cargo::rerun-if-env-changed=SIMIAN_TEST_DATABASE_URL");
    if std::env::var_os("SIMIAN_TEST_DATABASE_URL").is_some_and(|v| !v.is_empty()) {
        println!("cargo::rustc-cfg=simian_db");
    }
}

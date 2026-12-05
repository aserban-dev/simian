# backend

Rust Cargo workspace for the simian API (axum, tokio, sqlx/PostgreSQL, tracing). Toolchain pinned in `rust-toolchain.toml`; dependency versions pinned in `Cargo.lock`.

## Commands (run in `backend/`)

- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Test: `cargo test --workspace`
- DB-backed tests: set `SIMIAN_TEST_DATABASE_URL` to a disposable PostgreSQL 17 database, then `cargo test --workspace`. Without it they are compiled with `#[ignore]` and reported as ignored (see `crates/api/build.rs`).
- Run the API: `cargo run -p simian-api` with `SIMIAN_DATABASE_URL` (required), `SIMIAN_BIND_ADDR` (default `0.0.0.0:8080`) and `SIMIAN_DB_TIMEOUT_MS` (default 2000).

## Crates and dependency directions (AD-1, AD-2)

| Crate | Path | May depend on |
|---|---|---|
| `simian-domain` | `crates/domain` | no workspace crate; pure rules and ports, no I/O |
| `simian-store` | `crates/store` | `simian-domain` (sqlx adapters; each table has one owning module) |
| `simian-integrations` | `crates/integrations` | `simian-domain` (external-system adapters) |
| `simian-api` (lib + `simian-api` bin) | `crates/api` | `simian-domain`, `simian-store`, `simian-integrations` |
| `simian-seed` (`simian-seed` bin) | `crates/seed` | `simian-domain`, `simian-store`, `simian-integrations` |

`crates/api/tests/dependency_direction.rs` enforces this table from `cargo metadata`; a new crate needs a row in its `ALLOWED` list. `api` never depends on `seed`, and the API has no seeding code path.

## Rules

- Config comes only from `SIMIAN_*` environment variables; nothing secret in code or tests (C-4).
- Every DB call has its own timeout (C-8): use `simian_store::ping`-style `tokio::time::timeout` wrappers and the pool's `acquire_timeout`.
- Logging (C-9): log with `info!(event = "…", …)` using only the allowlisted fields in `crates/api/src/telemetry.rs` (`ALLOWED_FIELDS`). The JSON layer drops every other field, including the free-text message, so never rely on message text. `route` is the `MatchedPath` template. Never log URLs, DB URLs, headers, bodies, raw paths or user data.
- Errors are `application/problem+json` `{type, title, status, code}`.
- Migrations: `migrations/NNNN_snake_name.sql`, forward-only (no `.down.sql`/`.up.sql`), numbers unique and increasing. The API applies pending ones at startup through `simian_store::MIGRATOR` with advisory locking on; a migration failure exits non-zero. Seeding is never a migration.
- Tests are named with the AC id they cover (T-1); no sleeps or wall-clock assertions (T-5).

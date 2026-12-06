# backend

Rust Cargo workspace for the simian API (axum, tokio, sqlx/PostgreSQL, tracing). Toolchain pinned in `rust-toolchain.toml`; dependency versions pinned in `Cargo.lock`.

## Commands (run in `backend/`)

- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Test: `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`
- DB-backed tests use `#[sqlx::test]` (C-B1): set `DATABASE_URL` to a PostgreSQL 17 server whose user may create databases; each test gets its own fresh database. Without `DATABASE_URL` those tests fail, they are not skipped; `--no-fail-fast` still runs every other test binary.
- Checked queries (`sqlx::query!`, C-B5) build offline from `.sqlx/` (workspace root). With `DATABASE_URL` set at build time and `SQLX_OFFLINE` unset, they are checked against that database instead; the `sqlx::test` server is not migrated, so set `SQLX_OFFLINE=true` when running tests. After adding or changing a query, run `cargo sqlx prepare --workspace` (sqlx-cli 0.9, `--no-default-features --features rustls,postgres`) with `DATABASE_URL` pointing at a migrated database, and commit `.sqlx/`.
- Pitfall: neither the orchestrator's `tests` gate nor CI runs these cargo commands yet, and nothing there provides `DATABASE_URL`. Run them yourself before handing off. Adding them to the `sdlc-commands` block in `AGENTS.md` and a PostgreSQL-backed CI job is an owner action (Epic 12).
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
- Library errors are `thiserror` enums with a stable `code()` (C-B6); `api` maps them once to `application/problem+json` `{type, title, status, code}`.
- Migrations: `migrations/NNNN_snake_name.sql`, forward-only (no `.down.sql`/`.up.sql`), numbers unique and increasing. The API applies pending ones at startup through `simian_store::MIGRATOR` with advisory locking on; a migration failure exits non-zero. Seeding is never a migration.
- Tests are named with the AC id they cover (T-1); no sleeps or wall-clock assertions (T-5).

## Jobs runner (story 2-5, AD-7, ADR 0032)

| Layer | Path | Holds |
|---|---|---|
| Rules | `crates/domain/src/jobs/` | `JobKind`, `semantics(kind)` (the only place that knows a kind's delivery semantics), `decide`, `reap`, full-jitter `backoff` (cap 1 h), `POLL_INTERVAL` (30 s), `STUCK_AFTER` (10 min), `THROTTLE_RETENTION` (24 h) |
| SQL | `crates/store/src/jobs/` | `claim_due` (`FOR UPDATE SKIP LOCKED`, claim committed before the handler runs), `delete`, `mark_failed`, `reschedule`, `claim_stuck`, `enqueue`, `prune_throttle_events` |
| Runner | `crates/api/src/jobs/` | `JobHandler` trait, `Runner{handlers, jitter}`, `run_once`, `reap_once`, `spawn` (started from `main.rs`) |

- Tables `jobs` and `system_throttle_events` come from `migrations/0002_jobs.sql`.
- A new job kind needs: a `CHECK` value in a new migration, a `JobKind` variant, and a row in `semantics(kind)`. The runner and the reaper must never name a kind's semantics themselves; `crates/api/tests/jobs.rs` checks this (AC-2).
- A kind with no registered handler is treated as `Unavailable`: it stays `pending` and spends no attempt. No real handlers exist yet (stories 7.2 and 9.1 add them).
- Job logs use only the C-9 fields `event`, `job_kind`, `job_id`, `attempt`, `error_code` (events `job_failed`, `job_retry`, `job_stuck`).
- Pitfall: the `.sqlx/` files for the job queries were written by hand, and the DB-backed job tests have never run against PostgreSQL. Run `cargo sqlx prepare --workspace --check` and the tests with `DATABASE_URL` before building on them.
- Known gaps (deferred in the story): the store guards match only `id` and `state='sending'`, so a late update after a reaper reclaim can hit another claim's row; handlers have no timeout, panic supervision or shutdown drain; `failed` rows are never pruned; the `user_id` FK with `ON DELETE CASCADE` is added by the story that creates `users`.

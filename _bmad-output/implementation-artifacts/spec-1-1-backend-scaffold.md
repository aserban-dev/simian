---
title: 'Backend Cargo workspace with health probes, migrations and logging'
type: 'feature'
created: '2026-12-05'
status: 'done'
baseline_revision: '2815b4cc03819e13ac9df377aa815676b47f569d'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
  - '{project-root}/docs/standards/coding.md'
warnings: []
deferred:
  - summary: >-
      Backend fmt, clippy and tests are not run by the story gate or CI, and the DB-backed AC-2 (200 with live DB) and AC-3 (concurrent migrate) tests are always ignored.
    evidence: |-
      AGENTS.md sdlc-commands runs only the orchestrator pytest; .github/workflows has no cargo job; nothing sets DATABASE_URL (round 5: DB tests use sqlx::test). Owner step-12 PR and Epic 12 should add the cargo commands and a Postgres-backed job.
    location: >-
      AGENTS.md sdlc-commands; .github/workflows/ci.yml
    severity: medium
  - summary: >-
      The concurrent-migration test passes trivially on an already-migrated database; it should use a fresh schema or database per run.
    evidence: |-
      Both migrate calls are no-ops on a rerun, so the advisory lock is never contended. Cannot be verified here: no PostgreSQL available locally.
    location: >-
      backend/crates/api/tests/migrations.rs
    severity: medium (unverified)
  - summary: >-
      backend/CLAUDE.md should say the story gate does not yet run the backend checks.
    evidence: |-
      Agent-context file edit; deferred per triage rules until the owner wires the commands into sdlc-commands.
    location: >-
      backend/CLAUDE.md
    severity: low
---

<intent-contract>

## Intent

**Problem:** There is no backend code yet; every later backend story needs the hexagonal Cargo workspace (AD-1, AD-2), health probes (AD-17), startup migrations and C-9 logging in place.

**Approach:** Create `backend/` as a Cargo workspace with crates `domain`, `store`, `integrations`, `api` (lib + `simian-api` binary) and `seed` (`simian-seed` binary stub), an axum router with `/healthz` and `/readyz`, sqlx migrations run at startup through the advisory-locking `Migrator`, and a custom `tracing` JSON layer that emits only C-9 fields.

## Boundaries & Constraints

**Always:** newest stable crate versions and Rust toolchain at scaffold (pinned in `Cargo.lock`, `rust-toolchain.toml`); config only from `SIMIAN_*` env vars; DB calls have their own timeout (C-8); logged `route` is the `MatchedPath` template; tests named with the AC id (T-1); no sleeps or wall-clock assertions (T-5).

**Never:** no catalogue tables, OpenAPI file, seed CLI commands, outbound HTTP client or CI jobs (later stories); no logging of URLs, DB URLs, headers, bodies, raw paths or free-text `message`; no reversible (`.down.sql`) migrations; no secrets in code or tests.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Liveness | `GET /healthz`, any DB state | 200 | none |
| Ready | `GET /readyz`, DB answers `SELECT 1` | 200 | none |
| Not ready | `GET /readyz`, DB unreachable or slow (> timeout) | 503 `application/problem+json` with `code: unavailable` | logged with `error_code`, never the DB URL |
| Startup | pending migrations | applied once under `pg_advisory_lock` before serving | migration failure exits non-zero |
| Bad log field | event with `user_id = …` or a message | field dropped from JSON output | none |

</intent-contract>

## Code Map

- `backend/` -- new; no existing backend code in the repo. Root `.gitignore` does not ignore Rust `target/`.
- `.github/workflows/ci.yml` -- no Rust jobs yet; product CI jobs are added in Epic 12 (out of scope).
- `AGENTS.md` `sdlc-commands` -- gate runs only orchestrator tests; adding backend commands is the owner's step-12 TODO (owner PR), not this story.
- Architecture: `_bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/ARCHITECTURE-SPINE.md` lines 30, 56, 70 (crates), 185 (probes), 238-241 (config, logging, migrations), 252-253 (versions).

## Tasks & Acceptance

**Execution:**
- `backend/rust-toolchain.toml` -- pin channel 1.100.1 with rustfmt, clippy -- AC-5
- `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.gitignore` -- workspace, shared `[workspace.dependencies]`, ignore `/target` -- AC-1, AC-5
- `backend/crates/domain` -- empty pure crate, no workspace deps -- AC-1
- `backend/crates/store` -- `connect`, `ping` (with timeout), `migrate` (embedded `Migrator`, locking on) -- AC-2, AC-3
- `backend/crates/integrations` -- empty crate depending on `domain` -- AC-1
- `backend/crates/api` -- `Config` from env, `telemetry` JSON layer with allowlist, `app()` router with probes and request-log middleware, `main` -- AC-2, AC-3, AC-4
- `backend/crates/seed` -- `simian-seed` stub binary on `domain`, `store`, `integrations` -- AC-1
- `backend/migrations/0001_baseline.sql` -- first forward-only numbered migration (no tables) -- AC-3
- `backend/crates/api/tests/` -- dependency-direction test (via `cargo metadata`, plus synthetic violation cases), probe tests, log-field tests, migration naming test; DB-backed tests are `#[sqlx::test]` against `DATABASE_URL` (C-B1, round 5) -- AC-1..AC-4
- `backend/CLAUDE.md` -- build, lint, test commands and crate rules -- AC-5

**Acceptance Criteria:**
- Given the workspace, when `cargo test` runs, then the direction test passes for the real graph and reports violations for a graph where `domain` depends on `store` or `api` on `seed` (AC-1).
- Given the router, when `GET /healthz`, then 200; when `GET /readyz` with an unreachable DB, then 503; with a live DB, then 200 (AC-2).
- Given a live DB, when migrations run twice concurrently, then both succeed and `_sqlx_migrations` holds each version once; migration files match `NNNN_name.sql` with unique increasing numbers and no `.down.sql` (AC-3).
- Given requests and startup events, when logs are captured, then every JSON line has only C-9 keys, and an event carrying `user_id` or a message emits neither (AC-4).
- Given `backend/`, then `Cargo.lock`, `rust-toolchain.toml` and `CLAUDE.md` with commands exist (AC-5).

## Spec Change Log

## Review Triage Log

### 2026-12-05 — Review pass
- verdicts: 34 findings — high 0, medium 4, low 27, false 1, maybe-false 2
- findings:
  - `false` `reject` (blind) Cargo.lock missing from diff — only the review diff left it out; `backend/Cargo.lock` is committed.
  - `medium` `patch` (blind) `migrate` has no timeout (C-8); a held advisory lock hangs startup — `simian_store::migrate(pool, timeout)` wraps `MIGRATOR.run` in `tokio::time::timeout`; `prepare` passes `MIGRATION_TIMEOUT` (300 s).
  - `low` `patch` (blind) Unreachable DB at startup is logged as `migration_failed` — `prepare` now pings before migrating and reports `db_connect_failed`; test updated.
  - `low` `reject` (blind) 404s are not logged; the `"unmatched"` fallback cannot run — logging unmatched requests is not asked for; changing the layer would lose `MatchedPath`.
  - `low` `reject` (blind) `request_id` is not propagated to other lines or a response header — no AC asks for it, and adding it means a new span or header.
  - `medium` `patch` (blind) Service filter drops INFO from `simian_integrations`, `simian_seed` and `simian_domain` — new `telemetry::filter()` lists every workspace crate at INFO; `init` uses it.
  - `maybe-false` `defer` (blind) Concurrent-migration test is trivial on an already-migrated DB — needs a live PostgreSQL to settle; deferred as medium (unverified).
  - `low` `patch` (blind) Timeout probe test does not check `db_timeout` vs `db_unavailable` — added `ac4_readiness_timeout_logs_db_timeout_code`.
  - `low` `reject` (blind) Config edge cases (empty URL, bad bind addr, overflow) are untested — the parse paths are trivial std parsing; tests add little.
  - `low` `reject` (blind) Timestamp test only checks shape; epoch fallback — the formatter is a fixed `format_description`; a format failure cannot occur for a valid `OffsetDateTime`.
  - `low` `reject` (blind) Pool not closed on shutdown; `simian-seed` uses `eprintln!` — dropping the pool closes connections; the seed CLI is story 1-5.
  - `low` `defer` (blind) `backend/CLAUDE.md` should say the gate does not run the backend checks — agent-context file edit; deferred.
  - `medium` `patch` (edge) `migrate` unbounded when the lock is held — same fix as the blind finding.
  - `low` `patch` (edge) `db_connect_failed` almost never logged — same fix as the blind finding (ping before migrate).
  - `low` `patch` (edge) `.DS_Store` in `migrations/` fails the naming test — `migration_files` skips dotfiles.
  - `maybe-false` `defer` (edge) Concurrent-migration test trivial on a migrated DB — same deferral.
  - `low` `reject` (edge) A row with `success = false` counts as applied — sqlx refuses to run on a dirty migration, so `migrate` itself fails first.
  - `low` `patch` (edge) Empty `SIMIAN_TEST_DATABASE_URL` enables the DB tests — `build.rs` now requires a non-empty value.
  - `low` `reject` (edge) Built with the var, then run without it, panics — the `expect` names the variable; that is a clear developer error.
  - `low` `reject` (edge) Non-UTF-8 env value reported as missing — unlikely, and the fix adds a branch.
  - `low` `reject` (edge) Empty optional env var is `config_invalid`, not the default — fails loudly with the variable name; acceptable.
  - `low` `reject` (edge) Huge `SIMIAN_DB_TIMEOUT_MS` defeats C-8 — operator-set config; a clamp adds a new rule nobody asked for.
  - `low` `reject` (edge) No shutdown grace limit — the container runtime enforces its own grace period.
  - `low` `reject` (edge) No `CatchPanicLayer` — the handlers cannot panic today; adds a dependency feature.
  - `low` `reject` (edge) f64/i128 fields written as strings — no allowlisted field is a float or 128-bit.
  - `medium` `patch` (edge, claim) CLAUDE.md says every DB call has a timeout, but `migrate` had none — fixed by the `migrate` timeout.
  - `low` `defer` (verification-gap) Gate and CI do not run backend checks; DB tests always ignored — owner step-12 PR and Epic 12; deferred.
  - `low` `patch` (verification-gap) `telemetry::init` filter untested — added `ac4_service_filter_keeps_workspace_info_and_drops_foreign_info`.
  - `low` `patch` (verification-gap) Readiness `error_code` never asserted — added `ac4_readiness_timeout_logs_db_timeout_code`.
  - `low` `reject` (verification-gap) `route_layer` makes `"unmatched"` unreachable — same as the blind finding.
  - `low` `defer` (intent) AC-2 live-DB 200 path runs only with a DB — same deferral as the gate/CI finding.
  - `low` `defer` (intent) AC-3 is shown by a flag and naming checks; startup order is untested without a DB — same deferral.
  - `low` `reject` (intent) AC-4 guards the writer, not call sites — the output can only carry C-9 keys, and the tests fail on any other key; the filter part is patched above.
  - `low` `reject` (intent) `backend/.gitignore` is outside `touches` — it is needed to keep `target/` out of git, and it lives under `backend/`.

### Round 5 (review blockers CL-1..CL-3)

- CL-1 (C-B1) patch: `crates/api/build.rs` and the `cfg(simian_db)` gate removed; `ac2_readyz_is_200_with_live_db` and `ac3_concurrent_migrations_apply_each_version_once` are `#[sqlx::test(migrations = false)]`; the AC-3 test now migrates a fresh database from two pools, checks the applied version set equals `MIGRATOR` and that each applied once and succeeded.
- CL-2 (C-B5) patch: `ping` uses `sqlx::query_scalar!(r#"SELECT 1 AS "one!""#)`; offline metadata committed at `backend/.sqlx/`.
- CL-3 (C-B6) patch: `StoreError`, `ConfigError`, `StartupError` derive `thiserror::Error`; `StartupError` variants carry the `StoreError` source.
- Follow-up review (4 layers) patches: close the two extra pools in the AC-3 test; `.sqlx/` at the workspace root so `cargo sqlx prepare --workspace` updates it; `backend/CLAUDE.md` documents `--no-fail-fast` and `SQLX_OFFLINE=true` for test runs.
- `defer`: no gate or CI runs cargo or provides `DATABASE_URL` (owner step-12 PR / Epic 12). The `_sqlx_migrations` query in the AC-3 test stays an unchecked test-only `query_as`: it reads sqlx's own bookkeeping table, which does not exist in the unmigrated `sqlx::test` server, so a checked macro could not be verified online. Logging the inner `StoreError` code at startup and a `prepare()`-level migration test are left for a later story.
- `reject`: rerun-if-changed for `.sqlx` (sqlx macros track their inputs); exact-cause assertion in the AC-4 startup test (refused vs timed-out depends on the OS).

## Design Notes

Log shape: `{"ts":"2026-12-05T10:00:00.000Z","level":"INFO","target":"simian_api::http","event":"http_request","request_id":"…","route":"/healthz","method":"GET","status":200,"duration_ms":1}`. Code logs with `info!(event = "…", …)`; `message` is dropped so free text cannot leak data. sqlx's `Migrator::run` takes `pg_advisory_lock` itself when `locking` is true (default); a test asserts it stays on.

## Verification

**Commands:**
- `cargo fmt --all --check` (in `backend/`) -- expected: clean
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: no warnings
- `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all pass; without `DATABASE_URL` the 2 `sqlx::test` tests fail (round 5)

## Auto Run Result

Status: done (round 2; round 1 timed out, so this round restored its discarded patch, verified it and ran the review).

**Summary:** Added the `backend/` Cargo workspace with five crates (`domain`, `store`, `integrations`, `api`, `seed`) and AD-2 dependency directions enforced by a test. It provides `/healthz` and `/readyz` probes, startup sqlx migrations under the advisory lock (now time-bounded), and a C-9 allowlist JSON `tracing` layer.

**Files:**
- `backend/rust-toolchain.toml`: pins Rust 1.100.1 with rustfmt and clippy.
- `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.gitignore`: workspace, pinned dependencies, ignores `/target`.
- `backend/crates/domain`, `backend/crates/integrations`: empty crates with their dependency directions in place.
- `backend/crates/store`: `connect`, `ping`, `migrate` (each with a timeout) and the embedded `MIGRATOR`.
- `backend/crates/api`:
  - `Config` read from `SIMIAN_*` variables.
  - The `telemetry` JSON layer and its filter.
  - The router with the probes and request logging.
  - `prepare` and `main`.
  - Tests for AC-1 to AC-4.
- `backend/crates/seed`: `simian-seed` stub binary.
- `backend/migrations/0001_baseline.sql`: first forward-only migration.
- `backend/CLAUDE.md`: commands and crate rules.

**Review:** 34 findings in total.
- **Patched:** 4 medium findings and 6 low ones. They come down to six fixes:
  - a `migrate` timeout;
  - a ping before migrating;
  - a service filter that covers every crate, plus a test for it;
  - a `db_timeout` assertion;
  - the migration test skips dotfiles;
  - `build.rs` ignores an empty variable.
- **Deferred:** 3 items. See `deferred` in the frontmatter.
- **Rejected:** 1 false finding and 19 low findings. The reasons are in the triage log.

**Follow-up review recommended:** true, because 2 or more medium findings were patched (4 medium, 6 low). The unverified risk: the `migrate` timeout and the concurrent-migration path only run against a live PostgreSQL, and none was available here.

**Verification (in `backend/`):**
- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 19 passed, 0 failed. 2 were ignored: `ac2_readyz_is_200_with_live_db` and `ac3_concurrent_migrations_apply_each_version_once`, because `SIMIAN_TEST_DATABASE_URL` was not set and there is no local PostgreSQL or Docker daemon.

**Matrix audit:**
- Covered by tests that ran:
  - Liveness: `ac2_healthz_is_200_without_db`.
  - Not ready: `ac2_readyz_is_503_*` and `ac4_readiness_timeout_logs_db_timeout_code`.
  - Bad log field: `ac4_drops_user_id_and_message`.
- Startup migration failure exiting non-zero: covered on the failure path by `ac4_startup_failure_logs_code_not_db_url`. The live apply is in the DB-gated test.
- Ready (live DB): covered only by the DB-gated test. The spec puts it behind `SIMIAN_TEST_DATABASE_URL`.

**Residual risks:**
- Backend checks are not yet in `sdlc-commands` or CI. That is the owner's step-12 change.
- The DB-backed tests have never run.

**Round 3 (ci_green feedback):** The `merge_pr` blocker was not caused by the story code. CI was green, and that is why GitHub answered `gh pr merge --auto` with "Pull request is in clean status": it refuses auto-merge on a PR that can be merged right away. The fix belongs to the orchestrator, a protected path (AD-26), so it is proposed for owner review:
- `orchestrator/src/sdlc/adapters/gh.py`: on that one refusal, merge directly. The merge is still `--squash`, still pinned with `--match-head-commit`, and never uses `--admin`.
- Tests: `test_real_merge_clean_status_merges_directly`, plus a `merge_auto_error` option in the `gh` stub.

The story code under `backend/` is unchanged.

**Round 4 (rebase conflict):** The integrate rebase onto `origin/main` hit two conflicts. Neither one was in `backend/`:
- `orchestrator/` (the round-3 fix): main already has an equivalent "clean status" merge fix (proposal #18, `56dce15`). The branch now drops its duplicate and keeps main's version.
- `_bmad-output/implementation-artifacts/epic-1-context.md`: this file is generated, and main already had a newer copy from story 1-2. The branch keeps main's copy.

The branch is rebased on `origin/main` (`2f821b3`). On the rebased tree:
- The gate commands pass: orchestrator pytest (453 passed, 1 skipped) and the `web/tests` unittests (39 OK).
- The backend checks pass: `cargo fmt --check`, `clippy -D warnings` and `cargo test --workspace`.

**Round 4 (re-run):** `origin/main` moved to `203e91c` (stories 1-2 learn, 6-1, 1-7). Those commits touch only `mobile/` and other stories' artifacts, so they share no file with this branch. The branch is rebased onto `203e91c` with no conflicts. On the rebased tree:
- The gate commands pass: orchestrator pytest (453 passed, 1 skipped) and the `web/tests` unittests (OK).
- The backend checks pass: `cargo fmt --check`, `clippy -D warnings` and `cargo test --workspace` (2 DB-gated tests ignored).
- AC-1 to AC-5 each have tests whose names start with `acN_` (T-1). No new tests were needed.

### Round 5 result

Status: done. Verified locally against a throwaway PostgreSQL 18 on 127.0.0.1 (no external system): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` (online query check), `cargo test --workspace`: 27 passed, 0 failed, 0 ignored, including both `sqlx::test` tests. Offline build (no `DATABASE_URL`) compiles from `.sqlx/`.

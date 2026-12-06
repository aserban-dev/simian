---
title: 'flags table reloaded every 60 s, GET /config and simian-seed flags set'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'bac3d917e2f64aa59299a713cdcbc2c75876aaf3'
review_loop_iteration: 0
followup_review_recommended: true
context: []
warnings: ['oversized']
deferred:
  - summary: >-
      The api image is built with context backend/, so the embedded register and client-integrations mapping are empty there and every external client key is forced false in production.
    evidence: |-
      deploy/api/Dockerfile says "Build context: backend/"; crates/api/build.rs embeds empty text when the files are missing (fail-closed by design). Pacala (DevOps) must widen the context or copy the two files before any system is approved. Story 2-3 has the same need for the register.
    location: >-
      backend/crates/api/build.rs
    severity: medium
  - summary: >-
      Row names in contract/client-integrations.yaml are not checked against register rows.
    evidence: |-
      The register table is empty, so there is nothing to compare against yet. When Veronel (Security & Compliance) drafts rows, a test should check that every mapped row name exists in the register.
    location: >-
      contract/client-integrations.yaml
    severity: low
  - summary: >-
      The flags_reload_failed and flags_invalid log events have no test.
    evidence: |-
      crates/api/tests/flags.rs checks the snapshot behaviour only; logging.rs has a capture helper that could check both events.
    location: >-
      backend/crates/api/src/config/flags.rs
    severity: low
  - summary: >-
      AGENTS.md and backend/CLAUDE.md still describe GET /config as pending and do not mention simian-seed flags set or the mapping file.
    evidence: |-
      Agent-context files; Aglaia (Knowledge Keeper) updates them after merge.
    severity: low
---

<intent-contract>

## Intent

**Problem:** The owner cannot switch an integration off without a release (NFR-S6, S-8), and `GET /config` (contract of story 2-1) is still pending.

**Approach:** Add the `flags(key, value jsonb)` table, a pure key catalogue in `domain` (client family, one `systems.<system>.enabled` per backend `System` variant, `ratelimit.*` limits), a `simian-seed flags set` command that validates and upserts, an API cache reloaded every 60 s, and the public `GET /config` that forces a client key `false` unless all register rows its adapters name in `contract/client-integrations.yaml` are `Approved` (AD-15, AD-21, ADR 0040, ADR 0045).

## Boundaries & Constraints

**Always:** key catalogue and validation are pure `domain` code; SQL only in `store::flags` (checked `sqlx::query!`); the API never writes `flags`; approval is fail-closed (register or mapping missing at build, row missing, or status not `Approved …` → key `false`); a limit is accepted only in `1..=default` and the effective value is `min(stored, default)`; a reload failure keeps the last snapshot and logs only C-9 fields; `/config` serves exactly the `ClientConfig` shape and drops `x-simian-pending`.

**Never:** an HTTP write path for flags; `systems.*` keys in `/config`; network calls; `OutboundClient`, blocks, holds (stories 2-3, 2-4); mobile changes (story 2-6); `systems.<system>.rate` keys (no register limits exist to lower from).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| set switch | `flags set maps.enabled false` | row upserted; exit 0 | — |
| unknown key | `flags set foo.bar true` | nothing written | exit 1, `flag_unknown` |
| wrong type | `flags set maps.enabled 1` | nothing written | exit 1, `flag_invalid` |
| raise limit | `flags set ratelimit.user_burst 31` | nothing written | exit 1, `flag_invalid` |
| empty table | no rows | switches `true`, limits = AD-14 defaults, then approval forcing | — |
| bad row in DB | `maps.enabled = "x"` written by hand | key uses its default | logged `flag_invalid` |
| unapproved | register has no `Approved` row for `maps` adapter | `maps.enabled: false` | — |
| reload fails | DB down at tick | previous snapshot kept | warn `flags_reload_failed` |

</intent-contract>

## Code Map

- `backend/crates/api/src/config.rs` -- bootstrap env config; becomes the parent of new submodules `config/flags.rs` and `config/client.rs` (file module + dir is valid Rust; the touch list names `api/src/config/`).
- `backend/crates/api/src/lib.rs:26-68` -- `AppState` (add `flags`), `ROUTES` (add `GET /config`), `prepare` (load flags at startup, new `StartupError::Flags`).
- `backend/crates/api/src/main.rs` -- spawn the reloader beside the jobs runner.
- `backend/crates/api/tests/{contract_config,contract_routes,logging,catalogue,probes}.rs` -- construct `AppState` literally; add the `flags` field. `contract_config.rs:150-170` asserts pending/404 and must flip to served.
- `backend/crates/store/src/lib.rs:40` -- `bounded` timeout helper (C-8) to reuse.
- `backend/crates/seed/src/main.rs` -- argv dispatch; add `flags set <key> <json>`.
- `backend/openapi/simian.yaml` -- `GET /config` carries `x-simian-pending: 2-2-flags-config`; remove it.
- `deploy/api/Dockerfile` -- build context is `backend/`, so repo-root files (register, contract) are absent there: the api `build.rs` embeds them when present and an empty string otherwise (fail-closed).
- `docs/source-register.md` -- empty table today: every client key is forced `false`.

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0004_flags.sql` -- create `flags(key text PK, value jsonb NOT NULL)`.
- `backend/crates/domain/src/systems.rs` -- `System` enum with `ALL` and `name()` (AD-16 production variants).
- `backend/crates/domain/src/flags/mod.rs` -- `FlagKind`, `kind(key)`, `keys()`, `validate`, `Flags::from_rows`, `switch`, `limit`, register parser `approved_systems`, mapping parser types.
- `backend/crates/store/src/flags/mod.rs` + `.sqlx/` -- `load_all`, `set`.
- `backend/crates/seed/src/flags/mod.rs` + `main.rs` -- `flags set`.
- `contract/client-integrations.yaml` -- client key → adapters → register rows.
- `backend/crates/api/build.rs`, `src/config/{flags,client}.rs`, `lib.rs`, `main.rs` -- cache, reloader, handler, route.
- tests named `story_2_2_acN_*`.

**Acceptance Criteria:**
- Given the API crate, when its source is scanned, then it never calls `store::flags::set` (AC-1); given a running cache, when `reload_once` runs after a row changes, then the snapshot changes, and `RELOAD_INTERVAL` is 60 s (AC-1).
- Given every `System` variant, then the catalogue holds `systems.<name>.enabled` (AC-2).
- Given an empty register, when `GET /config` is called, then 200 with every client switch `false` and the body matches `ClientConfig`; given a register approving all mapped rows and `maps.enabled=false`, then only `maps.enabled` is false (AC-3).
- Given a limit above its default, then `validate` rejects it, and the catalogue maxima equal the contract's `RateLimits` maxima (AC-4).

## Spec Change Log

## Review Triage Log

## Design Notes

Register rows are identified by the register's `System` column (snake_case names drafted by Veronel (Security & Compliance)). `tips.enabled` maps to both store-billing adapters and is forced off unless both are approved. `reviews.write_enabled` names no adapter (no external system) and is never forced. Each mapping entry lists adapters; each adapter lists rows, and Firebase-based adapters include the `firebase` row.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- clean.
- `cd backend && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- all non-DB tests pass (DB tests need `DATABASE_URL`; none available locally).

### 2026-12-06 — Review pass

Reduced review because of the $5 run budget: only the Blind Hunter layer ran. Edge Case Hunter, Verification Gap and Intent Alignment were skipped.

- verdicts: 13 findings — high 0, medium 3, low 7, false 3, maybe-false 0
- findings:
  - `[medium]` `[patch]` The register parser read columns by position and needed an exact, case-sensitive `Approved`, unlike the guard. Fixed: `approved_systems` now finds the columns by header name, strips backticks and `*`, and compares case-insensitively. The unit test covers a reordered header, a backticked status and a `Retired` row.
  - `[medium]` `[defer]` When the image is built from `backend/`, the register and mapping are missing, so every key is off without a message. Deferred to Pacala (DevOps); see `deferred`.
  - `[low]` `[defer]` The mapping's row names are not checked against the register. The register is empty today, so there is nothing to check against yet.
  - `[false]` `[reject]` "An approval needs a rebuild": that is what ADR 0045 decides (approval is embedded at build time; switching off stays instant).
  - `[low]` `[reject]` "There is no `flags unset` or `flags list`": the ACs do not ask for them, and setting the default value again works.
  - `[low]` `[reject]` "`flags_invalid` repeats and names no key": a C-9 allowlist change is out of scope, and the bad row can be found with `simian-seed` or SQL.
  - `[low]` `[reject]` "No audit trail of switch changes": no AC or rule asks for one.
  - `[medium]` `[patch]` `flags set` applied migrations as a side effect. Fixed: `simian_seed::flags::set` no longer migrates.
  - `[low]` `[patch]` The check that the API never writes flags was easy to get around. Fixed: it now also searches for `UPDATE flags` and `DELETE FROM flags`.
  - `[low]` `[defer]` The two log events have no test.
  - `[false]` `[reject]` "`client_config` can drop a key without notice": `story_2_2_ac3_get_config_serves_exactly_the_client_config_shape` asserts that the served leaf set equals the contract's, so a dropped key fails that test.
  - `[low]` `[reject]` "`/config` is rebuilt on every request and has no Cache-Control": the work is cheap, the client caches it for 5 min (AD-15), and no AC asks for headers.
  - `[false]` `[defer]` The docs are stale. These are agent-context files, so they go to Aglaia (Knowledge Keeper) after merge.

## Auto Run Result

Status: done

**Summary:** Added the `flags` table, the pure flag catalogue in `domain`, `simian-seed flags set`, an API cache reloaded every 60 s, and the public `GET /config`. A client switch is forced `false` unless every register row its adapters name in `contract/client-integrations.yaml` is `Approved`. Removed `x-simian-pending` from `GET /config`.

**Files:**
- `backend/migrations/0004_flags.sql`: the `flags(key, value jsonb)` table.
- `backend/crates/domain/src/systems.rs`: the `System` enum (AD-16 production variants), with `name()` and `switch_key()`.
- `backend/crates/domain/src/flags/mod.rs`: the key catalogue, `validate` (limits may only be lowered), `Flags`, the register parser and `client_switches`.
- `backend/crates/store/src/flags/mod.rs` and 2 `.sqlx/` files (written by hand): `load_all` and `set`.
- `backend/crates/seed/src/flags/mod.rs` and `main.rs`: the `flags set <key> <json>` command, which validates before connecting to the database.
- `backend/crates/api/build.rs`: embeds the register and the mapping, or empty text when they are missing (fail-closed).
- `backend/crates/api/src/config/{flags,client}.rs`, `config.rs`, `lib.rs`, `main.rs`: `FlagsCache`, `reload_once`, `spawn_reloader`, `GET /config` in `ROUTES`, the flags load at startup (`flags_load_failed`), and the `flags` field on `AppState`.
- `contract/client-integrations.yaml`: client key → adapters → register rows.
- `backend/openapi/simian.yaml`: the pending marker is removed.
- Tests: `contract_config.rs` (served shape, forced false, mapping coverage, limit maximums equal the contract's, API never writes flags, 60 s), `flags.rs` (database: reload, failed reload), `seed/tests/cli.rs` and `seed.rs` (flags set), and domain unit tests. The `AppState` construction in 4 other test files gained the new field.

**Review:** 3 patches (2 medium, 1 low), 4 deferred, 6 rejected (reasons in the triage log). Follow-up review recommended: **true**. Two medium findings were patched, and the database-backed tests and hand-written `.sqlx/` files have never run against PostgreSQL. The Edge Case and Verification Gap layers were also skipped.

**Verification:** `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean. With `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`, every test that needs no database passes. The DB tests (the new `flags.rs` and `story_2_2_ac1_flags_set_upserts_one_validated_row`, plus the existing catalogue, jobs, migrations and probe tests) fail locally with "DATABASE_URL must be set", because no PostgreSQL or Docker is available here. CI job `backend` runs them.

**Residual risks:** the `.sqlx/` files are unverified (`cargo sqlx prepare --workspace --check` was not run). The Docker build context leaves all external keys off (deferred). The `System` variants and the register row names are assumptions until Veronel (Security & Compliance) drafts the register rows.

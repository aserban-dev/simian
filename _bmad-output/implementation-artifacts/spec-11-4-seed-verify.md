---
title: 'Story 11-4: simian-seed verify checks every product image on the CDN'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: 'd5b9a1461c73efcf1e2ff9133a18f710aabb6c9e'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/backend/CLAUDE.md']
warnings: []
deferred:
  - summary: >-
      A 403 or 451 on one CDN path makes OutboundClient block cdn_public (S-5), so verify stops with exit 3 instead of listing an http_403 offender, and the owner must run systems unblock cdn_public.
    evidence: |-
      OutboundClient classifies 403/451 as Blocked for every system (story 2-4, ADR 0043 item 8); verify treats Blocked as a refusal of the system, as the spec matrix says. A missing object on an R2 custom domain normally answers 404, so this needs a WAF or a private object. Changing the client policy for cdn_public is outside this story.
    location: >-
      backend/crates/integrations/src/http/mod.rs (403/451 classification); backend/crates/seed/src/verify/mod.rs refuses_system
    severity: medium
---

<intent-contract>

## Intent

**Problem:** Nothing checks that every product in a seeded environment has an image that the CDN actually serves, so SM-3 (100% of products have an image returning HTTP 200) and FR-61.AC-4 have no check.

**Approach:** A new `simian-seed verify` command reads every product and its image paths from the database, sends one `HEAD` per stored `thumbnail_path` and `detail_path` to the configured CDN base URL through `OutboundClient` as `System::CdnPublic`, and exits non-zero with one line per offender (product without images, or path not answered 200).

## Boundaries & Constraints

**Always:** the CDN base URL comes only from `SIMIAN_CDN_BASE_URL` (same name as the mobile config): `https`, a host, no userinfo, port, query or fragment; a trailing `/` is optional. Every request goes through the `images::HttpPort` port (production: `OutboundClient`), so the register row `cdn_public` must be `Approved` and its `Domain` must equal the configured host, else the call is refused before I/O. Output is product ids, stored relative paths, counts and codes only, never a full URL, header or body (C-9). Verify only reads: no migrations, no writes.

**Never:** a call to any other system or host; following redirects; retries beyond `OutboundClient`'s own; editing `docs/source-register.md` (the owner adds the `cdn_public` row when the custom domain is set, AC-2).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| All good | every product has ≥1 image, every path HEAD 200 | stdout `simian-seed: verify products=N paths=M offenders=0`, exit 0 | — |
| No images | a product with no `product_images` row | stdout line `offender <product_id> no_image` | exit 1, stderr `simian-seed: error seed_verify_failed offenders=K` |
| Bad status | a path answers 404 (or any non-200) | `offender <product_id> http_404 <path>` | exit 1, other paths still checked |
| Request error | `Timeout`, `Connect`, `Transport`, `Redirect` for one path | `offender <product_id> <outbound code> <path>` | exit 1, other paths still checked |
| System refused | `NotApproved`, `SwitchedOff`, `HostNotAllowed`, `Blocked`, `Throttled`, `StateUnavailable` | run stops at once | `error <code> system=cdn_public`; exit 3 for NotApproved/Blocked/Throttled, else 1 |
| Empty catalogue | zero products | — | exit 1 `seed_verify_no_products` |
| Bad config | `SIMIAN_CDN_BASE_URL` missing, `http://`, with port/query | — | exit 1 `config_missing`/`config_invalid` naming the variable, before any DB or HTTP call |

</intent-contract>

## Code Map

- `backend/crates/seed/src/images/mod.rs:84` -- `HttpPort` trait (impl for `OutboundClient`); reuse it, do not add a second port.
- `backend/crates/seed/src/images/mod.rs:443` -- `run_production`: pattern for building `OutboundClient::new(Arc::new(flags), Arc::new(PgSystemState))` from `flags::load_all`.
- `backend/crates/seed/src/lib.rs` -- `SeedError` (`code`, `exit_code` 3 for Blocked/NotApproved/Throttled, `message` names system); add a `Verify` variant and `From<VerifyError>`.
- `backend/crates/seed/src/main.rs` -- CLI dispatch and `USAGE`; add `verify`.
- `backend/crates/seed/src/config.rs` -- `ConfigError::{Missing, Invalid}` naming the variable.
- `backend/crates/integrations/src/http/{mod.rs,policy.rs}` -- `OutboundRequest::new(system, Method::HEAD, url)`; `CdnPublic` pin = register row `Domain`, exact; HEAD is retried as idempotent.
- `backend/crates/store/src/catalogue/mod.rs:215` -- `product_images` pattern (`bounded`, `query!`); add one query listing all products LEFT JOIN images.
- `backend/.sqlx/` -- add the new query's offline file (generate with an online build and `SQLX_OFFLINE_DIR`, or `cargo sqlx prepare`).
- `docs/source-register.md` -- has no `cdn_public` row: production verify exits 3 `outbound_not_approved` until the owner adds it (read-only for agents).

## Tasks & Acceptance

**Execution:**
- `backend/crates/store/src/catalogue/mod.rs` + `.sqlx/` -- `ProductImagePaths {product_id, paths: Vec<String>}` and `list_product_image_paths(pool, timeout)` ordered by product id then `sort_order` (thumbnail then detail) -- one read for verify.
- `backend/crates/seed/src/verify/mod.rs` -- `VerifyConfig::from_lookup`, `VerifyError`, `Offender`, `Report`, generic `run(http, cdn_base, products)` and `run_production(pool, timeout, cfg)`.
- `backend/crates/seed/src/lib.rs`, `main.rs` -- wire `simian-seed verify`, print offenders and summary, exit codes.
- `backend/crates/seed/tests/verify.rs` -- AC-tagged tests with a fake `HttpPort`, plus a `sqlx::test` for the store read.
- `backend/crates/seed/tests/cli.rs` -- usage lists `verify`; missing/invalid `SIMIAN_CDN_BASE_URL` exits 1 before any DB call.

**Acceptance Criteria:**
- Given products where one has no image and one path answers 404, when verify runs, then every other path is still requested, the report lists exactly those two offenders with product id and reason, and the command exits non-zero (AC-1).
- Given every path answers 200, when verify runs, then each request is a `HEAD` as `System::CdnPublic` to `<SIMIAN_CDN_BASE_URL>/<path>` and it exits 0 (AC-1, AC-2).
- Given the outbound client refuses `cdn_public` (not approved, blocked or throttled), when verify runs, then it stops at the first call and exits 3 naming `cdn_public` (AC-2).
- Given `SIMIAN_CDN_BASE_URL` is missing or not a plain https origin, when verify starts, then it exits 1 naming the variable before any DB or HTTP call (AC-2).

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 25 findings — high 0, medium 6, low 11, false 8, maybe-false 0
- findings:
  - `[medium]` `[patch]` (blind) a refusal partway through drops offenders already found — `run` now returns `Ok(Report)` with `stopped: Some(error)`; `Report::outcome` lists earlier offenders and exits with the refusal's code; test `ac1_offenders_found_before_a_refusal_are_still_listed`.
  - `[low]` `[reject]` (blind) one bad stored path (absolute, `?`, `#`) aborts as HostNotAllowed or changes the URL — paths are written only by the seed (fixture `is_relative_path`, pipeline `products/{id}/{n}.webp`); a guard adds a branch for a state no writer produces.
  - `[low]` `[reject]` (blind) offender lines print raw DB text (newline injection) — same writers as above; no free-text path exists.
  - `[medium]` `[patch]` (blind) main.rs output and exit code untested; `seed_verify_failed` is a bare literal — moved into `Report::outcome` (stdout lines, stderr line, exit code); test `ac1_command_output_exits_1_with_offenders_and_0_when_clean`.
  - `[false]` `[reject]` (blind) base keeps the raw authority, not the normalised host — `policy::check_url` re-parses with `url` (lowercased, IDNA) before the pin, so an uppercase host still matches.
  - `[low]` `[patch]` (blind) "verify only reads / writes nothing" is untrue: OutboundClient may write holds, throttle events and blocks — module doc and test name corrected to "no catalogue row".
  - `[low]` `[reject]` (blind) production test accepts three refusal codes — deliberate, so it stays offline and green after the owner approves a `cdn_public` row; exact codes are covered with the fake port.
  - `[low]` `[patch]` (blind) `VerifyError::Store` (and `Outbound`) never built by `run` — deleted; `SeedError::Verify` now uses `#[from]`.
  - `[low]` `[reject]` (blind) no progress output or deadline over ~14k HEADs — the spec accepts a minutes-long owner-run step; progress adds surface.
  - `[false]` `[reject]` (blind) `.sqlx` nullable `[false,false,false]` on LEFT JOIN columns — the `?` overrides decide nullability, the file was generated online by sqlx, and the DB test with an image-less product passes.
  - `[low]` `[reject]` (blind) image-less product mid-list untested — grouping compares the last product id, independent of position; the `all[0]` case runs the same branch.
  - `[medium]` `[defer]` (edge) 403/451 on one path blocks cdn_public and stops the run — client S-5 policy (story 2-4), matches the spec matrix; deferred in frontmatter.
  - `[medium]` `[patch]` (edge) partial offenders dropped on Throttled/Blocked — same root cause as the first blind row; patched there.
  - `[low]` `[reject]` (edge) empty or `/`-prefixed path sends a HEAD to the CDN root — same as the blind bad-path row.
  - `[false]` `[reject]` (edge) duplicate `sort_order` makes order unstable — `product_images` has PRIMARY KEY (product_id, sort_order).
  - `[medium]` `[defer]` (edge claim) not every non-200 becomes an offender (403/451, long 429) — same root cause as the 403/451 row; deferred.
  - `[low]` `[patch]` (edge claim) "no writes" claim vs system-state writes — same root cause as the blind doc row; patched.
  - `[low]` `[patch]` (edge claim) test claims "writes nothing" but counts only product_images — renamed `..._writes_no_catalogue_row`, same patch.
  - `[medium]` `[patch]` (gap) offender exit code and output untested — same root cause as the blind main.rs row; patched.
  - `[false]` `[reject]` (intent) verify should run inside the seed command — the architecture lists `verify` as its own `simian-seed` subcommand (spine line 338; epic context "Subcommands: seed, verify, reviews, flags").
  - `[false]` `[reject]` (intent) every-path check is stricter than SM-3's "≥1 image" — FR-61.AC-4 and the story AC make any `cdn_path` not answering 200 an offender.
  - `[low]` `[reject]` (intent) production path can only refuse until the owner adds the `cdn_public` row — that is AC-2 as written; the register is owner-only.
  - `[false]` `[reject]` (intent) no `Proposed` register row drafted — register files are bookkeeping on story branches; recorded in the Auto Run Result for the owner.
  - `[false]` `[reject]` (intent) edits outside `touches` — the store query, CLI wiring and tests are the minimum to reach the feature (C-B5 puts SQL in `store`).
  - `[false]` `[reject]` (intent) "every product" includes fixture rows — not a divergence; the intent names every product.

## Design Notes

Offender lines go to stdout so the owner can redirect the list; the summary error goes to stderr. Paths are joined as `base.trim_end_matches('/') + "/" + path`; stored paths are relative (fixture `is_relative_path`, story 11-3 `products/{id}/{n}.webp`). Checks run sequentially: about 14k HEADs for 2,304 products is minutes, acceptable for an owner-run step, and needs no new dependency.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean.
- `cd backend && DATABASE_URL=postgres://simian:simian@127.0.0.1:25499/simian SQLX_OFFLINE=true cargo test -p simian-seed --no-fail-fast` -- expected: all pass (local `postgres:16` container `simian-11-4-pg`; its user may create databases).
- New `.sqlx/` file: build once online against a migrated database (`DATABASE_URL=… SQLX_OFFLINE_DIR=$PWD/.sqlx cargo check -p simian-store`, after applying `migrations/` e.g. via `simian-seed seed --fixture`), then `SQLX_OFFLINE=true cargo check --workspace` -- expected: builds offline.

## Auto Run Result

Status: done.

- Change: new `simian-seed verify` (story 11-4, FR-61.AC-4, SM-3). It reads `SIMIAN_CDN_BASE_URL` (plain https origin) before any DB call, lists every product and its thumbnail and detail paths in one store query, sends one `HEAD` per path as `System::CdnPublic` through `OutboundClient`, and prints `offender <product_id> no_image | http_<status> <path> | <outbound code> <path>` lines plus a `products= paths= offenders=` summary. Offenders exit 1 (`seed_verify_failed`). A refusal of `cdn_public` stops the run, still lists the offenders found so far, and exits 3 for not approved, blocked or throttled (else 1). An empty catalogue is `seed_verify_no_products`.
- Files:
  - `backend/crates/seed/src/verify/mod.rs` -- config, `Report`/`Outcome`, generic `run`, `run_production`.
  - `backend/crates/seed/src/lib.rs`, `main.rs` -- `SeedError::Verify`, the `verify` command and usage.
  - `backend/crates/store/src/catalogue/mod.rs` and `backend/.sqlx/query-643905b0….json` -- `ProductImagePaths`, `list_product_image_paths` (sqlx file generated online against a migrated postgres:16).
  - `backend/crates/seed/tests/verify.rs` (11 tests), `tests/cli.rs` (usage, missing or invalid `SIMIAN_CDN_BASE_URL`).
- Review: all 4 layers ran. Patched: 2 medium entries (offenders dropped on an early stop; untested command outcome) and 2 low (the no-write doc claim, unused error variants); an `expect()` in store code was also removed before review (C-B6). Deferred: 1 (a 403/451 blocks `cdn_public`, client policy). Rejected: see the triage log. The orchestrating agent applied the patches itself instead of re-engaging the implementer, to save run budget.
- Follow-up review recommended: true. Two medium entries were patched on this first pass. The unverified risk: `Report::outcome` and the early-stop path have run only against the fake port, never against a real `OutboundClient` answering 429 or 403.
- Verification: `cargo fmt --all --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` ok. `DATABASE_URL=<local postgres:16> SQLX_OFFLINE=true cargo test -p simian-seed --no-fail-fast`: all pass except `seed.rs` `ac3_two_seed_runs_give_an_identical_dump` and `ac4_rerun_keeps_row_counts`, which timed out once under parallel load and pass when `--test seed` runs alone (a file this story does not touch). Every I/O matrix row has a passing test.
- Owner actions and docs (bookkeeping, not done here): a real run exits 3 `outbound_not_approved` until the owner adds an `Approved` `cdn_public` register row whose `Domain` equals the `SIMIAN_CDN_BASE_URL` host (AC-2). `backend/CLAUDE.md` should document `simian-seed verify`, `SIMIAN_CDN_BASE_URL`, its output and its exit codes (Aglaia (Knowledge Keeper)).
- Residual risks: about 14k sequential HEADs take minutes and print nothing until the end; a CDN 403/451 blocks `cdn_public` (deferred).

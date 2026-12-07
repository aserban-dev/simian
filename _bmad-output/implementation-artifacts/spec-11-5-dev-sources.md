---
title: 'Story 11-5: dev-sources feature with DummyJSON, FakeStoreAPI and Lorem Picsum fixtures'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '542862693b0738eee3a5df67e4bab9b4875b8f7b'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/backend/CLAUDE.md']
warnings: ['oversized']
deferred:
  - summary: >-
      No command turns the dev adapters into placeholder data a developer can load; only request builders and parsers exist.
    evidence: |-
      Intent audit 2026-12-07. The ACs (compile gating, CI gate) are met and C-1 limits work to them. Settle by asking the owner whether a dev-only seed command (simian-seed built with --features dev-sources) is wanted; it must never write to R2 or a staging/prod database.
    location: >-
      backend/crates/seed/
    severity: medium (unverified)
---

<intent-contract>

## Intent

**Problem:** The `dev-sources` cargo feature exists (story 2-3: `System::{Dummyjson, Fakestoreapi, LoremPicsum}` and their host policies) but there are no adapters for the three dev sources, `simian-seed` cannot opt into them, and nothing stops a public build from enabling the feature (FR-62.AC-2, FR-65.AC-2, FR-58.AC-7).

**Approach:** Add request builders and response parsers for the three dev sources in `simian_integrations::image_sources::dev`, compiled only under `dev-sources`, tested against small recorded fixtures. Add an opt-in `dev-sources` feature to `simian-seed`. Add a test, run by CI job `backend`, that fails when a public build (`simian-api` with default features, `simian-seed` with default features, the deploy Dockerfile or a deploy workflow) enables `dev-sources`; CI also builds and tests the dev adapters with the feature on.

## Boundaries & Constraints

**Always:** nothing in `dev/` sends a request; every call is an `OutboundRequest` for `OutboundClient` (C-12, C-B6); URLs only on the pinned hosts of story 2-3 (`dummyjson.com`, `fakestoreapi.com`, `picsum.photos`); fixtures hold only the fields the parsers read, no brands, no personal data (T-2); money parsed as integer minor units without floats (C-6); missing values are `None` (C-7); no `unwrap`/`expect` outside tests (C-B6).

**Never:** a test that calls a real system (T-3); `dev-sources` in any crate's `default` features or in a non-optional dependency declaration; a seed command or data path that writes dev records or images to R2, the database or the repo (register rows: dev only); following redirects (Lorem Picsum images 302 to `fastly.picsum.photos`; the backend client refuses redirects, ADR 0043).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| DummyJSON page | fixture `{"products":[...],"total":..}` | `DevProduct`s with title, description, category, price minor units, image URLs | — |
| FakeStoreAPI list | fixture `[...]` | `DevProduct`s, one image each | — |
| Picsum list | fixture `[{"id":"0",...}]` | `Placeholder`s with author, https source URL, sized `picsum.photos/id/{id}/{w}/{h}` URL | — |
| Bad record | blank title, negative/3-decimal price, http URL | record skipped and counted `skipped_invalid` | — |
| Bad body | not JSON / wrong shape | `ParseError` | caller maps to its own error |
| Public build enables feature | `simian-api`'s resolved features include `dev-sources`, or Dockerfile/deploy workflow passes `--features dev-sources`/`--all-features` | gate test fails naming the offender | CI job `backend` red |

</intent-contract>

## Code Map

- `backend/crates/domain/src/systems.rs:100-130` -- dev `System` variants under `#[cfg(feature = "dev-sources")]` (read only).
- `backend/crates/integrations/Cargo.toml:9-10` -- `dev-sources = ["simian-domain/dev-sources"]` (exists).
- `backend/crates/integrations/src/http/policy.rs:68-73` -- dev host pins: `api("dummyjson.com")`, `api("fakestoreapi.com")`, `images(Host("picsum.photos"), subdomains)`; `within()` for host checks.
- `backend/crates/integrations/src/image_sources/mod.rs` -- `ParseError`, `is_https`; add `#[cfg(feature = "dev-sources")] pub mod dev;`.
- `backend/crates/integrations/src/image_sources/pixabay.rs` -- pattern for request builder (`form_urlencoded`) + parser + counts.
- `backend/crates/api/tests/dependency_direction.rs` -- pattern for running `cargo` from a test (`env!("CARGO")`, `--offline`).
- `deploy/api/Dockerfile:9` -- public build: `cargo build --release --locked --bin simian-api`.
- `.github/workflows/ci.yml` job `backend` -- fmt, clippy, tests.

## Tasks & Acceptance

**Execution:**
- `backend/crates/integrations/src/image_sources/dev/{mod.rs,dummyjson.rs,fakestoreapi.rs,lorem_picsum.rs}` -- `DevProduct`, `Placeholder`, `DevParsed`, decimal price parser; request builders and parsers per source -- AC-1.
- `backend/crates/integrations/src/image_sources/dev/fixtures/{dummyjson,fakestoreapi,lorem_picsum}/*.json` -- invented, brand-free recorded shapes (T-2).
- `backend/crates/integrations/src/image_sources/mod.rs` -- gated `pub mod dev;`; a test (without the feature) that the declaration is cfg-gated.
- `backend/crates/integrations/tests/dev_sources_gate.rs` -- AC-2 gate: `cargo tree -e features` of `simian-api` and `simian-seed` (default features) shows no `dev-sources`; no workspace manifest puts it in `default`; `deploy/**/Dockerfile*` and `.github/workflows/deploy*.yml` never pass `dev-sources` or `--all-features`; checker unit-tested on bad inputs.
- `backend/crates/seed/Cargo.toml` -- `[features] dev-sources = ["simian-integrations/dev-sources"]` (opt-in only).
- `.github/workflows/ci.yml` -- backend job: explicit "Public builds do not enable dev-sources" step running the gate test; clippy and tests of `simian-integrations` and `simian-seed` lib with `--features dev-sources`.

**Acceptance Criteria:**
- Given a build without `dev-sources`, when compiled, then `image_sources::dev` and the dev `System` variants do not exist; given `--features dev-sources`, then the three adapters build requests only on their pinned hosts and parse the fixtures (AC-1).
- Given a public build configuration that enables `dev-sources` (resolved feature, `default` list, Dockerfile or deploy workflow flag), when CI job `backend` runs, then the gate test fails naming the offender; given today's configuration, it passes (AC-2).

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 28 findings — high 0, medium 4, low 21, false 2, maybe-false 1
- findings:
  - `[medium]` `[patch]` (blind) a record with a missing or mistyped `id` fails the whole page, against the matrix row "Bad record" — each record is now deserialized on its own (`dev::records`) and counted `skipped_invalid`; fixtures and tests cover a string id, a missing id and a numeric Picsum id.
  - `[false]` `[reject]` (blind) Lorem Picsum ignores the register's "request the final URL" — the backend never sends a sized `picsum.photos` URL (only `/v2/list`, which answers 200), so no `outbound_redirect` can occur; the redirect note is recorded in Design Notes.
  - `[low]` `[patch]` (blind) `DevProduct.price_minor` has no currency — renamed `price_usd_minor` with a doc line that it is never an `*_eur_minor` amount (C-6).
  - `[low]` `[reject]` (blind) DummyJSON accepts no images while FakeStoreAPI requires one — each follows its source's shape; no caller depends on it.
  - `[low]` `[reject]` (blind) no paging stop rule — there is no caller yet; adding one adds API surface no AC asks for (C-1).
  - `[low]` `[patch]` (blind) manifest checker: `default-tls` read as `default`, indirect defaults, `#` in strings — the key is now matched exactly (test added); indirect defaults are caught by the `cargo tree` check for the two public packages, and `#` in a feature string does not occur in these manifests.
  - `[low]` `[reject]` (blind) deploy checker flags comments and selects workflows by name — failing on a comment is the safe side; the only public build workflow is `deploy-api.yml`.
  - `[low]` `[reject]` (blind) seed feature has no consumer, so its CI test step adds nothing — the story's touches name `seed/Cargo.toml`; the clippy step still compiles seed with the feature.
  - `[low]` `[reject]` (blind) the AC-1 cfg test checks text only — the dev modules name `System::Dummyjson` etc., which do not exist without the feature, so an ungated module fails to compile anyway.
  - `[low]` `[reject]` (blind) `https_within` duplicates `policy::check_url` — `check_url` takes a `SystemPolicy` and the pin; merging them is a refactor outside this story.
  - `[low]` `[reject]` (blind) `source` is a `&'static str` and `Placeholder.source_url` accepts any https host — mirrors `Candidate`; the landing page is never fetched.
  - `[medium]` `[patch]` (edge) DummyJSON: a malformed record fails the page — same root cause as the first blind row; patched.
  - `[medium]` `[patch]` (edge) FakeStoreAPI: a malformed element fails the list — same root cause; patched.
  - `[medium]` `[patch]` (edge) Lorem Picsum: a numeric id fails the page — same root cause; patched.
  - `[low]` `[reject]` (edge) a bad width or height counts every record invalid — a caller bug that is visible in the counts; a guard adds a branch for a case with no caller.
  - `[low]` `[reject]` (edge) `list_request(0)` — no caller; documented as 1-based.
  - `[low]` `[reject]` (edge) DummyJSON paging duplicates — no caller pages yet.
  - `[low]` `[reject]` (edge) `cargo tree` sees only the host target — CI runs on Linux, the deploy target; `--target all` offline would need every platform's crates.
  - `[low]` `[reject]` (edge) a deploy workflow could pass the feature through a helper script — no such script exists; `cargo tree` still covers manifests.
  - `[low]` `[patch]` (edge) a feature key starting with `default` — same root cause as the blind manifest row; patched.
  - `[low]` `[reject]` (edge) dotted `x.optional = true` keys give a false positive — fails on the safe side; no manifest uses dotted dependency keys.
  - `[low]` `[reject]` (edge) `#` inside a quoted string — as in the blind manifest row.
  - `[low]` `[reject]` (edge) spec says `cargo tree -e features`, the code reads `--format '{f};{p}'` — the fix is a spec edit; the code's method is the stricter one.
  - `[low]` `[reject]` (edge) the AC-2 claim misses indirect flags in scripts — as the script row above.
  - `[low]` `[reject]` (intent) AC-1 is shown by a text test, not a compile probe — as the blind cfg-test row.
  - `[low]` `[reject]` (intent) AC-2 checks configuration, not the act of a public build — the deploy build runs only the checked Dockerfile command; a guard inside the deploy path is an owner-review workflow change.
  - `[maybe-false]` `[defer]` (intent) no command gives a developer placeholder data yet; only adapters exist — the ACs (AC-1, AC-2) are met and C-1 limits work to them; settle by asking the owner whether a dev seed command is wanted.
  - `[false]` `[reject]` (intent) files outside the declared touches — `image_sources/mod.rs` must declare the module, `integrations/Cargo.toml` needs `raw_value`, and the gate test belongs with the crate; touches are not exclusive.

## Design Notes

Lorem Picsum images always answer 302 to a signed `fastly.picsum.photos` URL, and `OutboundError::Redirect` carries no `Location`, so the backend cannot download them. The adapter therefore only lists placeholders (`/v2/list` answers 200 JSON) and builds sized `picsum.photos` URLs for dev clients that follow redirects themselves (layout and skeleton testing). DummyJSON images are on `cdn.dummyjson.com`, off the `api` pin, so they are carried as URLs only (structure, FR-58.AC-7).

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- clean.
- `cargo clippy -p simian-integrations -p simian-seed --all-targets --features simian-integrations/dev-sources,simian-seed/dev-sources -- -D warnings` -- clean.
- `cargo test -p simian-integrations` and `cargo test -p simian-integrations --features dev-sources` -- pass.

## Auto Run Result

Status: done.

- Change: dev-only adapters for DummyJSON, FakeStoreAPI and Lorem Picsum in `simian_integrations::image_sources::dev`, compiled only under `dev-sources` (AC-1). Each builds `OutboundRequest`s on its pinned host and parses recorded, brand-free fixtures. Prices become integer USD minor units without floats, bad records are skipped and counted, and Lorem Picsum only lists placeholders and builds sized URLs, because its images redirect and the backend refuses redirects. `simian-seed` gains an opt-in `dev-sources` feature. The gate test `crates/integrations/tests/dev_sources_gate.rs` fails, naming the offender, when `simian-api` or `simian-seed` with default features resolves `dev-sources`, when a workspace manifest puts it in `default` or a non-optional dependency, or when a deploy Dockerfile or deploy workflow passes it or `--all-features`. CI job `backend` runs it as "Public builds do not enable dev-sources", and also runs clippy and tests with the feature on (AC-2).
- Files: `backend/crates/integrations/src/image_sources/dev/{mod,dummyjson,fakestoreapi,lorem_picsum}.rs` (adapters), `dev/fixtures/{dummyjson,fakestoreapi,lorem_picsum}/*.json` (fixtures, T-2), `image_sources/mod.rs` (gated `pub mod dev;` and an AC-1 test), `integrations/Cargo.toml` (`serde_json` `raw_value`), `integrations/tests/dev_sources_gate.rs` (AC-2 gate), `seed/Cargo.toml` (opt-in feature), `.github/workflows/ci.yml` (three backend steps).
- Review: 28 findings. Patched: 1 medium entry (a malformed record failed the whole page; 4 rows) and 2 low entries (the price field is now `price_usd_minor`; the gate matches the `default` key exactly). Deferred: 1 (no dev seed command; medium, unverified). Rejected: 21 low and 2 false, with reasons in the triage log. The patches were applied directly rather than by the implementation subagent, to stay within the run budget.
- Follow-up review recommended: false (patched: high 0, medium 1, low 2).
- Verification: `cargo fmt --all --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` ok; `cargo clippy -p simian-integrations -p simian-seed --all-targets --features simian-integrations/dev-sources,simian-seed/dev-sources -- -D warnings` ok; `cargo test -p simian-integrations` (53 + 6 gate tests) and `--features dev-sources` (69 + 6) pass. The implementer also checked that the gate fails with `default = ["dev-sources"]` in `simian-seed`, naming the manifest line. The DB-backed workspace tests were not run (no `DATABASE_URL`); this story does not touch them.
- Residual risks: the `ci.yml` change is in `review_paths`, so the PR waits for owner review. The gate reads deploy files by name (`deploy/**/Dockerfile*`, `.github/workflows/deploy*.yml`); a new public build file needs to match or be added. `backend/CLAUDE.md` (bookkeeping, for Aglaia (Knowledge Keeper)) should describe `image_sources::dev`, `simian-seed`'s `dev-sources` feature and the gate test.

---
title: 'CI jobs for backend, mobile, contract and terraform checks'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '9d60a94de24a851eea14fc20f3e1cdc420e6f776'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/backend/CLAUDE.md', '{project-root}/mobile/CLAUDE.md', '{project-root}/terraform/CLAUDE.md']
warnings: []
deferred:
  - summary: >-
      The orchestrator test edits (relaxed 1-9 needs assert, new test_ci_story_12_3.py) are in a protected path, so they are reverted on the story branch and the tests gate stays red until the owner merges the proposal.
    evidence: |-
      orchestrator/tests/test_ci_story_1_9.py:141 asserts set(ci.needs) == {orchestrator, secret-scan, vulnerability-scan}; orchestrator/ is in protected_paths.
    location: >-
      orchestrator/tests/test_ci_story_1_9.py:141
    severity: medium
  - summary: >-
      The Flutter SDK is cloned by mutable git tag with no commit-SHA check (S-12).
    evidence: |-
      The commit SHA of tag 3.35.7 could not be obtained offline; pin and check it with git rev-parse HEAD.
    location: >-
      .github/workflows/ci.yml (mobile, api-client Install Flutter)
    severity: medium
  - summary: >-
      No real GitHub Actions run has proven the four jobs green, or that they fit their timeouts without caches.
    evidence: |-
      Only static parsing and local runs of step scripts were possible; the first PR run settles it.
    location: >-
      .github/workflows/ci.yml
    severity: medium (unverified)
  - summary: >-
      Runner JDK is unpinned, and generate.sh's dart pub get may rewrite pubspec.lock under the CI SDK, which would make the client diff fail spuriously.
    evidence: |-
      Settled by the first api-client run on ubuntu-latest.
    location: >-
      .github/workflows/ci.yml (api-client)
    severity: medium (unverified)
  - summary: >-
      The approvals staleness check is a notice until story 2-6 adds mobile/tool/gen_approvals.dart; 2-6 should make the tool's absence fail.
    evidence: |-
      mobile/tool does not exist; ADR 0045 fixes the path.
    location: >-
      .github/workflows/ci.yml (mobile, Approvals are up to date)
    severity: low
  - summary: >-
      AGENTS.md lines saying CI does not run cargo, flutter, dart test or the client diff become wrong once this merges (Aglaia (Knowledge Keeper)).
    evidence: |-
      AGENTS.md product bullets for backend/, mobile/, mobile/packages/simian_api/.
    location: >-
      AGENTS.md
    severity: low
  - summary: >-
      install-terraform.sh depends on keyserver and releases.hashicorp.com availability (pre-existing).
    evidence: |-
      A third-party outage now turns the required ci check red, not only the path-filtered terraform workflow.
    location: >-
      .github/scripts/install-terraform.sh
    severity: low
---

<intent-contract>

## Intent

**Problem:** CI (`.github/workflows/ci.yml`) checks only the orchestrator and runs the secret and vulnerability scans. No product change (Rust backend, Flutter app, generated API client, Terraform) is built or tested before merge (story 12-3, AC-1).

**Approach:** Add four jobs to `ci.yml`: `backend`, `mobile`, `api-client` and `terraform`. Add each to `needs` of the aggregate `ci` job, so a red product check turns the single required check red. Use only the commands the component `CLAUDE.md` files document.

## Boundaries & Constraints

**Always:** keep the workflow read-only (`permissions: contents: read`, no job-level permissions); every `uses:` pinned to a commit SHA (S-12); no `secrets.` and no password literal (S-10); in `ci.yml`, no URL host other than `github.com` (T-3, existing test); toolchain versions come from the repo pins (`backend/rust-toolchain.toml`, `mobile/.fvmrc`, `TERRAFORM_VERSION` as in `terraform.yml`); `ci` keeps `if: !cancelled()` and treats failure, cancelled or skipped as a failure.

**Never:** run `terraform plan/apply` or use cloud credentials in `ci.yml`; call Firebase, RevenueCat or any product external system; add third-party actions whose SHA is not already in the repo; edit `AGENTS.md` `sdlc-commands` (AC-2 is an owner PR); hand-edit generated code.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| All green | clean PR | the four product jobs and `ci` pass | none |
| Rust failure | unformatted code, clippy warning or failing test | `backend` fails, so `ci` fails | `--no-fail-fast` reports every failing test binary |
| Stale client | YAML changed, client not regenerated | `api-client` fails and lists the changed files | `git status --porcelain` shows the diff |
| Approvals generator absent | `mobile/tool/gen_approvals.dart` not yet added (story 2-6) | step prints a `::notice::` and passes | it checks for staleness automatically once the tool lands |
| Stale approvals | register changed, `approvals.g.dart` not regenerated | `mobile` fails | `gen_approvals.dart --check` exit code |
| Terraform invalid | a root fails `fmt -check` or `validate` | `terraform` fails, so `ci` fails | none |

</intent-contract>

## Code Map

- `.github/workflows/ci.yml` -- the only file the story touches; jobs `orchestrator`, `secret-scan`, `vulnerability-scan`, aggregate `ci` (needs list plus the echo line naming the jobs).
- `.github/workflows/terraform.yml:17-37` -- the `TERRAFORM_VERSION`/`HASHICORP_GPG_FINGERPRINT` env and the fmt/validate loop to reuse; `.github/scripts/install-terraform.sh` installs a signature-checked Terraform (its URLs stay out of `ci.yml`).
- `backend/CLAUDE.md` -- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` (PostgreSQL 16, the shared server's version per ADR 0048, a user that may create databases).
- `mobile/CLAUDE.md` -- `flutter pub get`, `flutter analyze`, `flutter test`; Flutter 3.35.7 in `mobile/.fvmrc`.
- `mobile/packages/simian_api/tool/generate.sh` -- regenerates the client (needs java, curl, shasum, dart; checksum-verified jar). After it runs, `git status --porcelain .` must be empty.
- `docs/adr/0045-…source-register.md` -- `mobile/tool/gen_approvals.dart --check` fails when `approvals.g.dart` is stale; the tool does not exist yet (story 2-6).
- `orchestrator/tests/test_ci_story_1_9.py:137-186` -- read-only constraints on `ci.yml`; line 141 pins `needs` to exactly the three scan jobs, so it must become a subset check (protected path: owner proposal).

## Tasks & Acceptance

**Execution:**
- `.github/workflows/ci.yml` -- add the `backend` job (rustup installs the pinned channel; a `postgres:16` service (ADR 0048) with trust auth and a health check; fmt, clippy, then tests with `DATABASE_URL` and `SQLX_OFFLINE=true`) -- AC-1 Rust.
- `.github/workflows/ci.yml` -- add the `mobile` job (shallow clone of Flutter at the `.fvmrc` tag from github.com, analytics off, `pub get`, `analyze`, `test`, then the approvals staleness check, or a notice when the tool is absent) -- AC-1 Flutter and approvals.
- `.github/workflows/ci.yml` -- add the `api-client` job (Flutter as above, `generate.sh`, fail on a non-empty `git status --porcelain`, `dart test`) -- AC-1 client regeneration.
- `.github/workflows/ci.yml` -- add the `terraform` job (env and install script as in `terraform.yml`; `fmt -check`, then `init -backend=false -lockfile=readonly` and `validate` for every root) -- AC-1 terraform.
- `.github/workflows/ci.yml` -- add the four jobs to `ci.needs` and to the echo line -- AC-1 aggregate.
- `orchestrator/tests/test_ci_story_12_3.py` and `test_ci_story_1_9.py:141` (owner proposal) -- tests for 12-3 AC-1; relax the exact-`needs` assert to a subset check.

**Acceptance Criteria:**
- Given `ci.yml`, when it is parsed, then jobs `backend`, `mobile`, `api-client` and `terraform` exist, `ci.needs` lists every other job, and those jobs run the commands of 12-3 AC-1.
- Given a PR whose product check fails, when CI runs, then `ci` reports failure.
- Given the existing 1-9 constraints (read-only permissions, SHA pins, no secrets, github.com only), when the orchestrator tests run, then they still pass (after the line-141 proposal).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 28 findings — high 0, medium 2, low 14, false 7, maybe-false 5
- findings:
  - `[medium]` `[defer]` (blind) Protected orchestrator test edits are reverted on the branch, so the 1-9 line-141 assert turns the tests gate red. The fix is an owner merge of the proposal; deferred and raised as an open question.
  - `[false]` `[reject]` (blind) CI fetches from hosts not in the source register. Package registries and toolchain hosts are dependency sources, not product external systems (S-1); the existing `orchestrator` job already fetches PyPI through uv, and terraform.yml already fetches from HashiCorp.
  - `[medium]` `[defer]` (blind) Flutter is cloned by mutable tag with no SHA check. The tag's commit SHA cannot be obtained offline; deferred.
  - `[low]` `[reject]` (blind) The Terraform pin and loop are duplicated from terraform.yml. A sync test adds complexity, and drift fails loudly.
  - `[low]` `[reject]` (blind) The Flutter install step is duplicated. Extracting it needs a new script outside `touches`; the step is short.
  - `[maybe-false]` `[defer]` (blind) The runner JDK is unpinned. The first api-client run settles it.
  - `[false]` `[reject]` (blind) The rustup `sed` parse is fragile. `rust-toolchain.toml` uses exactly that form, and `test -n` fails loudly otherwise.
  - `[low]` `[patch]` (blind) The stale-client test lacks a new-file case. Added the `stale-new-file` parametrization.
  - `[low]` `[patch]` (blind) Weak negative checks: substring `" plan"` and no trust-auth assert. Now checks plan/apply by word and asserts trust auth with no POSTGRES_PASSWORD.
  - `[low]` `[reject]` (blind) The approvals-absent test is marked needs-git but uses only bash. Cosmetic.
  - `[maybe-false]` `[defer]` (blind) Uncached jobs may hit their timeouts. Settled by the first real run.
  - `[low]` `[defer]` (blind) AGENTS.md product bullets become stale. Agent-context file; Aglaia (Knowledge Keeper).
  - `[low]` `[patch]` (blind) The ci.yml header "Jobs:" omits the product jobs. Header updated.
  - `[low]` `[reject]` (blind) store/ unittest suites are not in CI. Not in 12-3 AC-1.
  - `[low]` `[reject]` (edge) A non-directory entry under terraform/envs breaks the loop. Unlikely; same loop as terraform.yml; fails loudly.
  - `[false]` `[reject]` (edge) The envs glob matches nothing. Four env roots exist; a literal path fails loudly.
  - `[low]` `[defer]` (edge) The approvals generator could land at another path. ADR 0045 fixes `mobile/tool/gen_approvals.dart`; story 2-6 should make absence fail.
  - `[maybe-false]` `[defer]` (edge) generate.sh's `dart pub get` may rewrite pubspec.lock under the CI SDK. Settled by the first api-client run.
  - `[low]` `[defer]` (edge) Keyserver or HashiCorp outage. Pre-existing in install-terraform.sh.
  - `[false]` `[reject]` (edge) The "github.com only" claim is broken. That claim and the 1-9 test cover literal URLs in ci.yml, which hold; dependency fetches are not product external systems (see blind row 2).
  - `[low]` `[reject]` (edge) The terraform AC test checks substrings only. The loop is identical to terraform.yml's and was run locally on all five roots.
  - `[low]` `[patch]` (verification-gap) Stale-client: untracked case missing. Same fix as blind row 8.
  - `[low]` `[defer]` (verification-gap) AGENTS.md stale. Same as blind row 12.
  - `[false]` `[reject]` (verification-gap) Duplicate of terraform.yml. Same as blind row 4; not a defect.
  - `[maybe-false]` `[defer]` (intent) Runtime green on GitHub Actions is not proven. Needs a real PR run.
  - `[false]` `[reject]` (intent) The approvals staleness item is not delivered. 2-6 is not a dependency; the hook enables itself when the tool lands (recorded assumption).
  - `[false]` `[reject]` (intent) AC-2 is untouched. AC-2 is an owner action by its own text.
  - `[maybe-false]` `[defer]` (intent) Touch scope extends to orchestrator/tests. Same root as blind row 1.

## Auto Run Result

- **Summary:** `.github/workflows/ci.yml` gains jobs `backend` (pinned Rust toolchain, `postgres:16` service with trust auth, fmt, clippy `-D warnings`, `cargo test --workspace --no-fail-fast` with `SQLX_OFFLINE=true`), `mobile` (Flutter at the `.fvmrc` tag, analytics off, pub get, analyze, test, approvals `--check` or a notice), `api-client` (`generate.sh`, then fails on any `git status --porcelain` change, then `dart test`) and `terraform` (pinned, signature-checked install; fmt -check; init -backend=false -lockfile=readonly and validate on every root). All four are in `ci.needs`.
- **Files:** `.github/workflows/ci.yml` (the jobs); `orchestrator/tests/test_ci_story_12_3.py` (AC-1 tests, owner proposal); `orchestrator/tests/test_ci_story_1_9.py:141` (exact needs check relaxed to a subset check, owner proposal).
- **Review:** 4 low patch rows (3 fixes) applied; 9 rows deferred as 7 frontmatter entries; 15 rejected with the reasons in the triage log. Follow-up review: false (no high or medium patched).
- **Verification:** `pytest tests/test_ci_story_1_9.py tests/test_ci_story_12_3.py`: 45 passed. Full `uv run pytest -q`: 463 passed, 1 skipped (before the review patches). `ruff check` clean. web unittests OK. Locally `terraform fmt -check` passed and `validate` succeeded on all five roots; `cargo fmt --all --check` OK. Flutter, clippy, cargo test and generate.sh were not run locally; they are left to the first CI run.
- **Round 2 (open_pr guard fix, AD-26):** round 1 committed the protected `orchestrator/tests` edits, so `open_pr` refused the branch. A new commit restores `orchestrator/` to `origin/main` on the branch; the two test edits are left uncommitted so the orchestrator captures them as an `owner-review` proposal. With the proposal applied, the 1-9 and 12-3 tests pass (45). On the branch alone, `test_ac_1_9_1_aggregate_ci_needs_every_other_job_and_runs_unless_cancelled` fails at line 141 until the owner merges the proposal.
- **Residual risks:** the tests gate is red on the branch until the owner merges the orchestrator test proposal; no GitHub Actions run yet; the Flutter tag is not SHA-checked.

## Design Notes

- No cache actions: no SHA-pinned cache action is vetted in this repo yet, and an unpinned one would break S-12. CI is slower but correct.
- Flutter is installed by cloning the version tag, so `ci.yml` names only `github.com`. The Flutter tool then fetches its Dart SDK and pub packages itself, the same way cargo fetches crates.
- PostgreSQL uses `POSTGRES_HOST_AUTH_METHOD=trust` on the throwaway service container, so no password literal is needed (S-10, gitleaks).

## Verification

**Commands:**
- `uv run --directory orchestrator pytest -q tests/test_ci_story_1_9.py tests/test_ci_story_12_3.py` -- expected: pass (with the proposed test changes).
- `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))"` -- expected: parses.

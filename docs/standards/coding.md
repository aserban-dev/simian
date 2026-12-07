# Coding standard

- **Followed by:** Marghioala (Developer)
- **Verified by:** Filofteia (Code Reviewer)
- **Status:** complete. Loredan (Architect) wrote the stage-4 rules (C-6, C-7, the C-9 allowlist and the per-stack C-B, C-M, C-T and C-A rules) from the architecture (issue #8, PR #5, PR #10). No rule is TBD.

## General

- **C-1** Implement only what the story's acceptance criteria ask for. Leave out extra features and unrelated refactoring.
- **C-2** Write tests first. Every acceptance criterion has at least one test that fails before the change and passes after it (see `testing.md`).
- **C-3** Any API is designed contract-first. Change the contract file (path set by the architecture, for example `api/openapi.yaml`) first, then regenerate server interfaces and clients. Never edit generated code by hand.
- **C-4** Never put secrets, keys or tokens in code, tests, fixtures or logs. Configuration comes from environment variables.
- **C-5** Code specific to one external system lives only in that system's adapter. Other code never hard-codes that system's name, URL or credentials. The list of external systems comes from configuration and `docs/source-register.md`.
- **C-6** Money is an integer of EUR minor units (`*_eur_minor`, `i64` / Dart `int`), never a float. Only `backend/crates/domain/src/currency` and `mobile/lib/core/currency` convert it, with the rule and shared vectors of ADR 0030. Tip prices are the store's strings and never pass through either module. Order stage and parcel position are derived from timestamps, never stored (ADR 0033).
- **C-7** A missing or unknown value is `null` in JSON, `Option` in Rust and nullable in Dart. It is never `0`, `""`, `-1` or a made-up default. The UI shows a missing value as explicit copy (for example "No ratings yet" when `rating_count = 0`). Invalid input is rejected with `validation_failed` (ADR 0037), never coerced.
- **C-8** Each call to an external system has its own timeout and its own error handling. When one dependency fails, the product degrades for that feature only and reports the failure clearly.
- **C-9** Logs never contain personal data, tokens or secrets. Only these fields may be logged: `ts`, `level`, `target`, `event`, `request_id`, `route`, `method`, `status`, `duration_ms`, `system`, `attempt`, `error_code`, `job_kind`, `job_id`, `reason_code`, `retry_at`. `route` is the route template (axum `MatchedPath`), never the raw path or query string. User ids, emails, push tokens, auth codes, URLs, headers and bodies are never logged; a token never goes in a URL path or query. (Architecture spine, ADR 0043.)
- **C-10** Keep diffs small and focused. Don't leave dead code, commented-out code or TODOs without a story reference.
- **C-11** Before editing a folder, read its `CLAUDE.md` if it has one.
- **C-12** Every outbound call to an external system goes through one shared client per protocol, which enforces the rules in `security-compliance.md`. Adapters never open their own connections.

## Stack-specific rules

Decided at stage 4 (ADRs 0027–0046, architecture spine `_bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/`).

### Backend (`backend/`, Rust) — `C-B*`

- **C-B1** Check command, from `backend/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, then `cargo test --workspace`. Tests that need a database use `sqlx::test` against the PostgreSQL in `DATABASE_URL`.
- **C-B2** Crates are `domain`, `store`, `integrations`, `api` and `seed`, with the dependency directions of ADR 0028. `domain` does no I/O. `api` never depends on `seed`. Each table has one owning `store` module.
- **C-B3** `backend/openapi/simian.yaml` is the contract (C-3). The `contract_routes` test and response-schema validation in integration tests must pass (ADR 0029).
- **C-B4** Every user-scoped query filters by the `user_id` from the `AuthUser` extractor. A resource the user does not own returns 404 (ADR 0031).
- **C-B5** SQL lives only in `store`, as checked `sqlx::query!` macros. Migrations are forward-only files in `backend/migrations/`.
- **C-B6** Outbound HTTP only through `integrations::http::OutboundClient` (C-12, ADR 0040). Errors are `thiserror` enums in libraries, mapped once to problem+json in `api` (ADR 0037). No `unwrap()` or `expect()` outside tests and startup.
- **C-B7** Every route is registered through the `ROUTES` table in `crates/api/src/lib.rs`. A contract operation the server does not serve yet carries `x-simian-pending: <story key>`, and the story that serves it removes the marker in the same PR. Never add a stub handler that fakes a response to satisfy `contract_routes` (C-B3, ADR 0029).

### Mobile (`mobile/`, Flutter) — `C-M*`

- **C-M1** Check command, from `mobile/`: `dart format --set-exit-if-changed .`, `flutter analyze` (with `flutter_lints` plus the repo `analysis_options.yaml`), then `flutter test`.
- **C-M2** Layout `lib/core/` and `lib/features/<feature>/{data,domain,ui}`. A feature never imports another feature's `data` or `ui`. Only repositories write the Drift database, and only `UserSession` signs in, signs out or clears user data (ADR 0036).
- **C-M3** The API client in `packages/simian_api/` is generated and never edited by hand. Regenerate it from the contract (ADR 0029).
- **C-M4** No user-facing string outside ARB files (NFR-L1). Every interactive widget and image has a semantic label (NFR-A3).
- **C-M5** Environment values come only from `--dart-define-from-file=config/<env>.json`. Debug providers and dev-only image sources are guarded so that they cannot compile into `prod` (FR-65.AC-2).

### Terraform (`terraform/`) — `C-T*`

- **C-T1** Check command, from `terraform/bootstrap/` and `terraform/envs/prod/`: `terraform fmt -check -recursive`, `terraform validate`, then `terraform plan` (I-2). `tflint` runs in CI.
- **C-T2** Reusable resources live in `terraform/modules/`. The roots are `terraform/bootstrap/` and `terraform/envs/prod/` (ADR 0048). Shared Creative Sounds resources are `data` sources only. Provider versions are pinned in `.terraform.lock.hcl`.

### Ansible (`ansible/`) — `C-A*`

- **C-A1** Check command, from `ansible/`: `ansible-lint` and `ansible-playbook --syntax-check` on every playbook (FR-67.AC-6).
- **C-A2** Playbooks run against `localhost` only and use Azure APIs and PostgreSQL connections, never SSH (FR-67.AC-7). Secrets come from Key Vault lookups at run time, with `no_log: true` on every task that handles one.

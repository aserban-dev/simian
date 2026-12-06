# Epic 12 Context: Infrastructure, delivery and operations

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Pacala (DevOps) defines Simian's Azure environment in Terraform (one prod root sharing Creative Sounds resources), checks every product change in CI, ships the API image from GitHub Actions, and gives the owner day-2 Ansible playbooks (backup/restore, DB roles, rotation, TLS/Key Vault). Only the owner runs `terraform apply` and real playbooks.

## Stories

- Story 12.1: Terraform for Simian on the shared Creative Sounds resources
- Story 12.2: Edge, CDN domain and web pages hosting
- Story 12.3: Product CI jobs
- Story 12.4: Build, image and deploy workflows
- Story 12.5: Alert rules
- Story 12.6: Backup and restore playbooks
- Story 12.7: Database roles and password rotation playbooks
- Story 12.8: TLS and Key Vault rotation playbooks

## Requirements & Constraints

- Every product change is checked in CI; the aggregate job `ci` is the single required check and must fail when any needed job fails, is cancelled or is skipped.
- Story 12.3 CI jobs: Rust fmt, clippy and tests (PostgreSQL service); Flutter analyze and tests; regenerated Dart client must match the committed one; `approvals.g.dart` must not be stale; `terraform validate`. All added to `needs` of `ci`.
- Adding product commands to the `sdlc-commands` block in AGENTS.md is an owner PR, not part of the agent's story.
- Terraform: `fmt -check`, `validate`, `plan` on every PR touching `terraform/`; never `apply` by agents (I-2). Deploys only from GitHub Actions after merge to `main` (I-7). Resources tagged `project=simian`, `env=prod` (I-8).
- No secret in repo, inventories or logs; playbooks never use SSH and never touch Creative Sounds' database `cs`.

## Technical Decisions

- Existing `.github/workflows/ci.yml` has jobs `orchestrator`, `secret-scan`, `vulnerability-scan` and aggregate `ci` (needs list and echo line enumerate jobs). Actions are pinned to commit SHAs with version comments; scanner binaries pinned by version plus SHA-256; no secrets used and no external system contacted in CI (S-10, S-12, T-3). Follow this pinning style for new jobs.
- Backend is a Rust workspace in `backend/` (toolchain in `backend/rust-toolchain.toml`, offline sqlx via `backend/.sqlx/`, tests need `DATABASE_URL` for PostgreSQL 17 and `SQLX_OFFLINE=true`). Mobile is Flutter pinned in `mobile/.fvmrc`; the Dart client in `mobile/packages/simian_api/` is generated from `backend/openapi/simian.yaml` by `tool/generate.sh` (needs java; pinned generator 7.17.0). Commands are in `backend/CLAUDE.md` and `mobile/CLAUDE.md`.
- Terraform (ADR 0048): roots are `terraform/bootstrap/` and `terraform/envs/prod/` only; Creative Sounds resources are `data` sources only; `enable_log_analytics` defaults false; state in `simian-tfstate` container of `creativesoundstfstate`. C-T1 check command runs from both roots, `tflint` in CI.
- Deploy (12.4): image `simian/api` in shared `creativesoundsacr`, tagged by git SHA, deployed by digest via GitHub OIDC (AD-17), prod behind manual environment approval; mobile `dev`/`prod` flavor builds as artifacts with no cross-environment values.
- Edge (12.2): Cloudflare rate limit 300 req/10 s per IP, `X-Origin-Auth` header from Key Vault, ingress limited to Cloudflare ranges, R2 via custom domain (never `r2.dev`).
- Alerts (12.5): one rule per `alerts` enum event (`external_system_blocked`, `external_system_throttled`, `firebase_deletion_overdue`, `job_stuck`), tied by a test to `backend/crates/domain/src/alerts.rs`.

## Cross-Story Dependencies

- 12.3 depends on stories 1-1 (backend scaffold), 1-2 (mobile scaffold), 1-3 (contract and catalogue).
- 12.1 depends on 1-1; 12.2, 12.4, 12.5, 12.6 depend on 12.1; 12.4 also on 12.3; 12.5 also on 2-4 and 9-1; 12.7 and 12.8 depend on 12.6.

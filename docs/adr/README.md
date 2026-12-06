# Architecture decision records

- **Written by:** Loredan (Architect) at stage 4, and by any agent whose story makes or changes an architecture decision
- **Index maintained by:** Aglaia (Knowledge Keeper) (`docs/standards/documentation.md` D-2)

## Rules

- One decision per file: `NNNN-<slug>.md`, numbered in order, starting from a copy of [`0000-template.md`](0000-template.md).
- Never delete an ADR or reuse a number. When a decision changes, write a new ADR and set the old one's Status to `Superseded by NNNN`.
- Add every new ADR to the index below in the same change.

## Index

ADRs 0001–0025 below were inherited from price-checker with the agent factory (`docs/agent-team-reuse.md`). They record how Zamolxe (Orchestrator), the gates and CI work, and keep their numbers because the code and prompts cite them. Numbers missing from the list were price-checker product decisions and were not copied. **simian's own ADRs start at 0027.**

| # | Title | Status | Date |
|---|---|---|---|
| [0001](0001-orchestrator-functional-core.md) | Build Zamolxe (Orchestrator) as a functional-core Python CLI that drives headless `claude -p` | Accepted | 2026-11-16 |
| [0002](0002-orchestrator-run-state-and-resume.md) | Keep run state in a single-writer `state.json`, and resume by resetting to the scope's last passed head | Accepted | 2026-11-16 |
| [0003](0003-orchestrator-git-integration.md) | Integrate only through merged PRs, and let the orchestrator own the shared bookkeeping files | Accepted | 2026-11-16 |
| [0004](0004-gate-commands-in-agents-md.md) | Declare gate commands in an `sdlc-commands` block in `AGENTS.md`, trusted only as it is on `origin/main` | Accepted | 2026-11-16 |
| [0005](0005-orchestrator-subscription-limits-and-budget.md) | Run on the subscription: pause on plan limits, wait on budget reservations, refuse per-token credentials | Accepted | 2026-11-17 |
| [0019](0019-orchestrator-usage-ledger-per-agent.md) | Measure every agent step's usage in a ledger derived from the run state, with optional OpenTelemetry export | Accepted | 2026-11-17 |
| [0021](0021-gate-commands-change-only-by-owner-pr.md) | Restore the gate-command block on every agent branch, so gate commands change only through an owner PR | Accepted | 2026-11-18 |
| [0022](0022-factory-changes-by-proposal-and-issue.md) | Agents propose factory changes and build them from owner issues; the owner only reviews and merges | Accepted | 2026-11-18 |
| [0023](0023-gate-block-compared-at-branch-point.md) | Compare the gate block with the story's branch point on main, not with today's main | Accepted | 2026-11-18 |
| [0024](0024-ci-secret-and-vulnerability-scanners.md) | Scan each event's commit range with gitleaks and runtime dependencies with Trivy, both pinned binaries with a canary | Proposed | 2026-11-18 |
| [0025](0025-model-and-effort-per-step.md) | Let a step set its own model, effort and max turns, so read-only reviewers can run cheaper than the developer | Proposed | 2026-11-18 |
| [0027](0027-stack-and-repository-layout.md) | Use Flutter, Rust (axum/sqlx), PostgreSQL, Terraform and Ansible in a four-folder monorepo | Accepted | 2026-12-05 |
| [0028](0028-backend-hexagonal-modular-monolith.md) | Build the backend as a hexagonal modular monolith of five crates | Accepted | 2026-12-05 |
| [0029](0029-openapi-contract-and-generated-dart-client.md) | Keep `backend/openapi/simian.yaml` as the contract, generate the Dart client, and verify the server against it | Accepted | 2026-12-05 |
| [0030](0030-money-minor-units-and-shared-currency-rule.md) | Store money as EUR minor units and convert with one integer rule, tested by shared vectors on both sides | Accepted | 2026-12-05 |
| [0031](0031-firebase-token-auth-and-account-deletion.md) | Verify Firebase ID tokens in one extractor that checks the deletion marker first, and delete accounts in one transaction plus a durable job | Accepted | 2026-12-05 |
| [0032](0032-in-process-job-runner-for-push-and-deletion.md) | Send delivery notifications and retry deletions from an in-process job runner over a PostgreSQL `jobs` table | Accepted | 2026-12-05 |
| [0033](0033-derived-order-stage-and-parcel-position.md) | Plan all stage timestamps at order creation and derive stage and parcel position on the device | Accepted | 2026-12-05 |
| [0034](0034-idempotent-server-priced-orders.md) | Make `POST /orders` idempotent by key and price it on the server, rejecting a total mismatch | Accepted | 2026-12-05 |
| [0035](0035-catalogue-translations-fts-keyset-pagination.md) | Store catalogue text per language with PostgreSQL full-text search and keyset pagination | Accepted | 2026-12-05 |
| [0036](0036-mobile-offline-first-architecture.md) | Build the app feature-first with Riverpod, go_router and one Drift database with catalogue and user scopes | Accepted | 2026-12-05 |
| [0037](0037-problem-json-error-codes.md) | Return RFC 9457 problem+json with a closed set of error codes, mapped to localised copy on the device | Accepted | 2026-12-05 |
| [0038](0038-app-integrity-via-firebase-app-check.md) | Use Firebase App Check (App Attest, Play Integrity) for app integrity on non-public endpoints only | Proposed | 2026-12-05 |
| [0039](0039-rate-limits-in-process-and-cloudflare-edge.md) | Rate-limit users in process and public traffic at a Cloudflare proxy in front of the API | Proposed | 2026-12-05 |
| [0040](0040-flags-table-kill-switches-and-shared-outbound-client.md) | Keep kill switches and limits in a `flags` table served by `GET /config`, and route every outbound call through one shared client | Accepted | 2026-12-05 |
| [0041](0041-azure-hosting-topology-and-operations.md) | Host each environment in its own Azure resource group: Container Apps, PostgreSQL Flexible Server, ACR, Key Vault and Log Analytics | Superseded by 0048 | 2026-12-05 |
| [0042](0042-reviews-ratings-and-device-token-ownership.md) | Give reviews one shape for seeded and user reviews, recompute ratings in one function, and make device tokens unique | Accepted | 2026-12-05 |
| [0043](0043-outbound-client-enforces-approval-backoff-and-block-stop.md) | Make the shared outbound client enforce register approval, host binding, timeouts, Retry-After, backoff and a stop-and-flag block state | Accepted | 2026-12-05 |
| [0044](0044-server-side-sign-in-with-apple-revocation.md) | Revoke Sign in with Apple tokens on the server, from a refresh token captured at sign-in, for iOS and Android | Superseded by 0046 | 2026-12-05 |
| [0045](0045-mobile-integrations-gated-by-the-source-register.md) | Gate every mobile provider SDK on an `Approved` register row, in code, before any switch or default | Accepted | 2026-12-05 |
| [0046](0046-sign-in-with-apple-ios-only-revoked-on-device.md) | Offer Sign in with Apple on iOS only, and revoke it on the device through Firebase | Accepted | 2026-12-05 |
| [0047](0047-infra-bootstrap-shared-registry-and-secrets-outside-state.md) | Put the shared ACR in its own root and keep every secret out of Terraform state | Proposed (ACR root superseded by 0048) | 2026-12-05 |
| [0048](0048-one-prod-environment-on-shared-creative-sounds-resources.md) | Run one `prod` environment on the shared Creative Sounds resources, with its own state container and log analytics deferred | Accepted | 2026-12-06 |

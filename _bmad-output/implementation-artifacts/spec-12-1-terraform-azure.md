---
title: 'Rework Terraform to one prod root on the shared Creative Sounds resources'
type: 'refactor'
created: '2026-12-07'
status: 'done'
baseline_revision: '2e084e6279857dad3bbfa2206742626c9899e2df'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/docs/adr/0048-one-prod-environment-on-shared-creative-sounds-resources.md'
warnings: []
deferred:
  - summary: >-
      Workflows still target the deleted roots and old names (terraform.yml plan matrix, TF_VARs, backend-config; deploy-api.yml image simian-api and rg-simian-<env>).
    evidence: |-
      .github/workflows/ is a review path; needs an owner PR to match ADR 0048 (matrix prod only, image simian/api).
    location: >-
      .github/workflows/terraform.yml:51, .github/workflows/deploy-api.yml:51
    severity: high
  - summary: >-
      New checks (terraform/tests unittest, terraform test in envs/prod) run in no gate or CI job.
    evidence: |-
      sdlc-commands tests block and ci.yml terraform job run only fmt/validate; adding them is an owner PR.
    severity: medium
  - summary: >-
      Ansible inventories and playbooks still use rg-simian-<env>, kv-simian-*, psql-simian-* and unprefixed secret names.
    evidence: |-
      Secrets must be renamed to simian-* (api_key_vault_secrets defaults) by stories 12-6..12-8.
    location: >-
      ansible/inventories/
    severity: medium
  - summary: >-
      test_layout.py matches literal names in resource/import bodies only; an import by ARM id or a name via a variable/local is not caught.
    evidence: |-
      Regex-based text check; a stronger check would parse HCL or use terraform test plan assertions.
    location: >-
      terraform/tests/test_layout.py
    severity: low
  - summary: >-
      Least privilege on the shared subscription: plan Reader is subscription-wide; AcrPush/AcrPull cover the whole shared registry.
    evidence: |-
      Owner decision; record in compliance register (ADR 0048 accepts the ACR scope).
    location: >-
      terraform/bootstrap/main.tf
    severity: medium
---

<intent-contract>

## Intent

**Problem:** The Terraform merged in PR #24 follows superseded ADR 0041 (own resource group, server, CAE, vault, registry per dev/staging/prod). ADR 0048 makes Simian one `prod` environment on Creative Sounds' existing resources, which Simian must read but never own.

**Approach:** Delete `envs/dev`, `envs/staging`, `envs/shared` and the `registry`, `environment`, `keyvault`, `database` modules; rewrite `envs/prod` to read the seven shared resources as `data` sources and own only the `simian` database, `simian-api` app, `simian-api-id` identity with per-secret roles, the budget, and log analytics + alerts behind `enable_log_analytics = false`; rewrite `bootstrap` to create container `simian-tfstate` and the OIDC identities; add a stdlib Python check that fails if a shared resource becomes managed.

## Boundaries & Constraints

**Always:** Tags `project=simian`, `env=prod` on every taggable owned resource (I-8). Secrets only as Key Vault references named `simian-*`; no secret value in Terraform. Image pinned by digest. Replicas min = max = `api_replicas` (default 1). Backend `azurerm`, `creativesoundstfstate` / `simian-tfstate` / `prod.tfstate`, Entra ID auth.

**Never:** a `resource` (or `import` block) for `cs-dev-rg`, `csdevpg`, `cs-dev-cae`, `creativesounds-dev-kv`, `creativesoundsacr`, `cs-dev-vnet`, `creativesoundstfstate`; a PostgreSQL firewall rule; `terraform apply`/real `plan` (no Azure credentials); network `init` (use the local plugin cache with `-plugin-dir`); edits to `.github/workflows/` or bookkeeping files (`terraform/CLAUDE.md` is bookkeeping on story branches — record its needed text in the result instead).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default plan | no optional vars | DB `simian`, identity + AcrPull, budget; no app, no secret roles, no Log Analytics/alerts | - |
| Deploy | `deploy_api=true`, digest image | `simian-api` app in `cs-dev-cae` plus one Secrets User assignment per `simian-*` secret | missing image fails a precondition |
| Bad secret name | `api_key_vault_secrets` value not `simian-*` | - | variable validation error |
| Logs on | `enable_log_analytics=true` | workspace, action group, one rule per `alert-events.json` event (+ app rules when deployed) | - |
| Shared made managed | any `resource` block named a shared name | `terraform/tests` check fails | - |

</intent-contract>

## Code Map

- `terraform/envs/prod/main.tf` -- root; rewrite (data sources, backend, variables, owned resources via `modules/api` and `modules/observability`).
- `terraform/modules/api/main.tf` -- keep app/probe/ingress logic; drop its own CAE, take `container_app_environment_id`; identity `simian-api-id`; per-secret `Key Vault Secrets User` assignments.
- `terraform/modules/observability/main.tf` + `alert-events.json` -- keep (backend alerts test reads the JSON); move the budget out to the root (budget is always on); whole module `count`ed by `enable_log_analytics`.
- `terraform/bootstrap/main.tf` -- rewrite: `simian-tfstate` container on data `creativesoundstfstate`; identities plan/build/deploy-prod in `cs-dev-rg`; build AcrPush (was in `modules/registry`).
- `terraform/envs/{dev,staging,shared}`, `terraform/modules/{registry,environment,keyvault,database}` -- delete.
- `.github/workflows/terraform.yml` / `ci.yml` -- read-only; the `ci.yml` loop over `envs/*` adapts automatically; `terraform.yml` plan matrix needs an owner change (follow-up).
- `AGENTS.md` `sdlc-commands` `terraform_plan` -- proposal: only `bootstrap` and `envs/prod`.

## Tasks & Acceptance

**Execution:**
- `terraform/envs/{dev,staging,shared}`, `terraform/modules/{registry,environment,keyvault,database}` -- `git rm` -- AC-1.
- `terraform/modules/api/main.tf` -- rework as in Code Map -- AC-3.
- `terraform/modules/observability/main.tf` -- remove budget, update comments to ADR 0048 -- AC-5.
- `terraform/envs/prod/main.tf` -- rewrite -- AC-2..5.
- `terraform/bootstrap/main.tf` -- rewrite -- AC-4.
- `terraform/tests/test_layout.py` -- stdlib unittest: shared names only in `data` blocks and each present as data; no firewall rule resource; roots are exactly bootstrap + envs/prod; `enable_log_analytics` default false; backend values -- AC-2.
- `terraform/envs/prod/tests/prod.tftest.hcl` -- offline `terraform test` with `mock_provider "azurerm"` (mocked data-source ids in valid ARM format) and `command = plan` runs covering matrix rows 1-4 (default plan counts, deploy creates app + per-secret roles, missing image fails precondition via `expect_failures`, non-`simian-*` secret fails validation, logs on creates workspace and one rule per event) -- I/O matrix.
- `AGENTS.md` -- proposal to the `terraform_plan` block -- AC-1.
- lock files -- re-init offline so `random` is dropped from `envs/prod`.

**Acceptance Criteria:**
- Given the repo, when `terraform fmt -check -recursive terraform` and offline `init -backend=false` + `validate` run on both roots, then all succeed.
- Given the repo, when `python3 -m unittest discover -s terraform/tests -t terraform` runs, then it passes, and fails if a shared name is declared as a `resource`.
- Given the default variables, when the owner plans, then no Log Analytics, alert or firewall resource and no shared resource is in the plan.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 28 findings (grouped) — high 2, medium 6, low 8, false 1, maybe-false 2 (budget exhausted; condensed log)
- findings:
  - `[high]` `[defer]` Workflows target deleted roots / old image path (blind, edge, vgap, intent) — review path, owner PR.
  - `[high]` `[defer]` AGENTS.md sdlc-commands change: gate reads origin/main and runs init on deleted roots — expected per AC-1 (owner PR); agent-context file.
  - `[medium]` `[defer]` New tests run in no gate/CI (blind, vgap x2, intent) — owner PR.
  - `[medium]` `[patch]` Budget tag filter not asserted — added assertion to `default_plan`.
  - `[medium]` `[defer]` Ansible inventories/secret names stale (edge) — stories 12-6..12-8.
  - `[medium]` `[defer]` terraform/CLAUDE.md stale; VPN and log-destination text (intent, blind) — bookkeeping; text in Auto Run Result.
  - `[medium]` `[defer]` Plan Reader subscription-wide; ACR push/pull whole registry (blind) — owner decision.
  - `[maybe-false]` `[defer]` Old bootstrap local state would be destroyed if previously applied — never applied per ADR 0048 (no Simian resources found 2026-12-06); owner checks.
  - `[maybe-false]` `[reject]` Shared Key Vault may not use RBAC — ADR 0048 table states RBAC authorization.
  - `[low]` `[patch]` envs/ dotfiles break roots test — filter to non-hidden dirs.
  - `[low]` `[defer]` test_layout regex misses imports by ARM id / module inputs / misattributes trailing blocks.
  - `[low]` `[reject]` backend regex indent-sensitive — `terraform fmt` fixes indentation.
  - `[low]` `[reject]` Budget misses shared-resource cost — inherent to ADR 0048 shared model; tag filter is the decided measure.
  - `[low]` `[reject]` State account hardening unchecked — account belongs to Creative Sounds, data source only.
  - `[low]` `[reject]` Bootstrap identities tagged env=prod; observability header wrap/description — cosmetic.
  - `[low]` `[defer]` Bootstrap has no tftest; deploy role scope, image digest check, AcrPull not asserted.
  - `[false]` `[reject]` Dispatch title says dev/staging/prod — story text and ADR 0048 supersede it.

## Design Notes

Per-secret role assignments are created only with `deploy_api = true`, because a role assignment scoped to a secret needs the secret to exist, and Ansible writes the values over the VPN first. The database `simian` gets `prevent_destroy` (prod data). `azurerm_postgresql_flexible_server_database` and role assignments cannot carry tags.

## Verification

**Commands:**
- `terraform fmt -check -recursive terraform` -- expected: exit 0
- `CHECKPOINT_DISABLE=1 terraform -chdir=terraform/<root> init -backend=false -input=false -plugin-dir=$HOME/.terraform.d/plugin-cache` then `validate` -- expected: Success for `bootstrap` and `envs/prod`
- `python3 -m unittest discover -s terraform/tests -t terraform -v` -- expected: OK
- `CHECKPOINT_DISABLE=1 terraform -chdir=terraform/envs/prod test` (after the offline init) -- expected: all runs pass

## Auto Run Result

Status: done

**Summary:** Terraform reworked to ADR 0048: roots `bootstrap/` and `envs/prod/` only; the seven Creative Sounds resources are `data` sources; Simian owns DB `simian` (prevent_destroy), `simian-api` in `cs-dev-cae`, `simian-api-id` (AcrPull, Key Vault Secrets User per `simian-*` secret when `deploy_api`), deploy identity Contributor on the app only, tag-filtered budget; Log Analytics + alerts behind `enable_log_analytics=false`. Backend `creativesoundstfstate`/`simian-tfstate`/`prod.tfstate`.

**Files:** deleted `envs/{dev,staging,shared}`, `modules/{registry,environment,keyvault,database}`; rewrote `envs/prod/main.tf`, `bootstrap/main.tf`; reworked `modules/api`, `modules/observability`; added `envs/prod/tests/prod.tftest.hcl` (mock provider, 5 runs), `terraform/tests/test_layout.py`; `envs/prod/.terraform.lock.hcl` drops `random`; `AGENTS.md` terraform_plan proposal (bootstrap + prod only).

**Review:** 2 patches (budget filter assert, envs dotfile filter); 6 deferred entries in frontmatter; rejects listed above. followup_review_recommended: false (patched: 1 medium, 1 low).

**Verification:** `terraform fmt -check -recursive terraform` OK; offline `init -backend=false -plugin-dir=<local providers>` + `validate` OK on both roots; `terraform -chdir=terraform/envs/prod test` 5/5 pass; `python3 -m unittest discover -s terraform/tests -t terraform` 6 OK. No real plan (no credentials).

**terraform/CLAUDE.md text needed (bookkeeping):** layout bootstrap + envs/prod on shared CS resources (ADR 0048), modules api + observability; inputs `owner_email`, `monthly_budget_eur`, `budget_start_date`, `api_replicas`, `deploy_api`, `api_image` (`<acr>/simian/api@sha256:…`), `api_env`, `api_key_vault_secrets` (`simian-*`), `api_hostname`, `enable_log_analytics`; owner order: bootstrap → envs/prod with deploy_api=false → Ansible over the VPN into cs-dev-vnet (roles, `simian-*` secret values; secret values and Ansible always need the VPN) → deploy_api=true with digest image; turning on `enable_log_analytics` also needs the owner to set cs-dev-cae's log destination to the workspace outside Simian's Terraform (Creative Sounds' logs then flow there too); checks add `terraform -chdir=terraform/envs/prod test` and the layout unittest.

**Residual risks:** gate `terraform_plan` fails until the owner merges the sdlc-commands proposal; workflows need an owner PR; real plan unverified.


**Round 2 (tests gate fix, ADR 0004):** round 1 committed the `AGENTS.md` sdlc-commands edit, so the `tests` gate failed ("this branch changed the gate block"). `AGENTS.md` is restored to the branch point 2e084e6279857dad3bbfa2206742626c9899e2df. The gate-block change (drop `envs/shared`, `envs/dev`, `envs/staging` init/validate from `terraform_plan`) is now an owner action, not part of this branch: until the owner merges it, the `terraform_plan` gate (infra stage only, not the build stage) would fail on the deleted roots. CI job `terraform` globs `terraform/envs/*` and needs no change. Re-run: orchestrator pytest 481 passed, web unittest 39 OK, terraform layout unittest 12 OK, `terraform fmt -check -recursive terraform` OK.

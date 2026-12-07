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
  - summary: >-
      Simian's own backup target (pg-backups account, 30-day policy) went with modules/database; db_backup.yml has no target on the shared resources.
    evidence: |-
      Only the shared server's PITR (owned by Creative Sounds) remains. ADR 0048 / stories 12-6..12-8 must choose where pg_dump backups go.
    location: >-
      ansible/playbooks/db_backup.yml
    severity: medium
  - summary: >-
      No root-level test asserts what envs/prod passes into module.api (CAE id, KV id, registry server, SIMIAN_DB_HOST/NAME), and api_env can override those env keys through merge().
    evidence: |-
      ac3_api_module_owned_resources runs the module with literal inputs; needs module outputs for the wired values, or a precondition that api_env does not set reserved keys.
    location: >-
      terraform/envs/prod/main.tf (module "api")
    severity: medium
  - summary: >-
      No run covers enable_log_analytics=true with deploy_api=false (event/app alert rules must be absent).
    evidence: |-
      ac5_logs_on always sets deploy_api=true.
    location: >-
      terraform/envs/prod/tests/prod.tftest.hcl
    severity: low
  - summary: >-
      Hosts login.microsoftonline.com and <account>.blob.core.windows.net (backend) have no source-register rows (SEC-1); plan identity can rewrite prod state from PR workflows (SEC-2).
    evidence: |-
      Veronel (Security & Compliance) drafts Proposed rows before a real CI plan or owner apply; SEC-2 accepted risk to record in ADR 0048.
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

### 2026-12-07 — Review pass (round 3, follow-up after CR-1 fix)
- verdicts: 36 findings — high 4, medium 13, low 12, false 2, maybe-false 5
- findings (blind hunter):
  - `[high]` `[defer]` sdlc-commands terraform_plan names deleted roots — carried: AGENTS.md is owner-only for this branch (round 2).
  - `[high]` `[defer]` terraform.yml plans deleted roots, old backend-config/TF_VARs — carried: review path, owner PR.
  - `[high]` `[defer]` deploy-api.yml emits simian-api@digest and rg-simian-<env> — carried: review path, owner PR.
  - `[medium]` `[defer]` pg-backups storage removed, db_backup.yml has no target — new deferred item.
  - `[medium]` `[patch]` data azurerm_container_registry lists admin credentials into state (same class as CR-1) — both roots now use `data "azurerm_resources" "acr"`; layout test bans the data source.
  - `[medium]` `[defer]` plan Reader subscription-wide — carried: owner decision.
  - `[medium]` `[patch]` bootstrap tftest skips role assignments and not-found path — added `ac4_role_assignments` and `ac4_state_account_missing` (postcondition on the lookup).
  - `[low]` `[defer]` test_layout regex easy to bypass (module/locals/ARM id) — carried.
  - `[false]` `[reject]` automation summary test count out of date — the bookkeeping summary is regenerated after merge; not code.
  - `[medium]` `[defer]` root wiring into module.api untested; api_env can override reserved keys — new deferred item.
  - `[low]` `[patch]` test_ac4_backend misses resource_group_name and use_oidc — both added.
  - `[medium]` `[defer]` terraform/CLAUDE.md stale — carried: bookkeeping, text below.
- findings (edge case hunter):
  - `[medium]` `[patch]` ACR data source listCredentials (dup of blind) — same fix.
  - `[medium]` `[defer]` Ansible secret names not simian-* — carried.
  - `[high]` `[defer]` image path vs deploy-api.yml (dup) — carried.
  - `[high]` `[defer]` deleted roots in terraform.yml / gate (dup) — carried.
  - `[low]` `[defer]` import by ARM id / module not scanned — carried.
  - `[low]` `[defer]` trailing module/locals block attributed to data block — carried (same root cause as the regex finding).
  - `[low]` `[patch]` federated-subject regex AttributeError — now asserts every credential matched first.
  - `[maybe-false]` `[reject]` old bootstrap local state destroys old account — carried: never applied per ADR 0048 (2026-12-06 inventory).
  - `[maybe-false]` `[defer]` AC-2 claim vs ARM-id imports — carried with the regex finding.
- findings (verification gap):
  - `[medium]` `[defer]` new tests run in no gate/CI — carried: owner PR.
  - `[medium]` `[patch]` deploy Contributor scope unasserted — `ac3_deploy` asserts role and scope == module.api.app_id (override_resource at plan).
  - `[medium]` `[defer]` root wiring asserted only with literal inputs (dup) — deferred item.
  - `[low]` `[patch]`/`[defer]` bootstrap roles patched; logs-on-without-app run deferred (low, test only).
  - `[high]` `[defer]` other: gate block (dup) — carried.
  - `[high]` `[defer]` other: terraform.yml (dup) — carried.
  - `[high]` `[defer]` other: deploy-api.yml (dup) — carried.
  - `[medium]` `[defer]` other: Ansible inventories (dup) — carried.
  - `[medium]` `[defer]` other: terraform/CLAUDE.md (dup) — carried.
- findings (intent alignment):
  - `[maybe-false]` `[defer]` guard not enforced (R2b) — carried with the gate/CI item.
  - `[medium]` `[patch]` I-5 fix covered one data source, not the class (R3b) — ACR fixed too; no other credential-listing data source remains (key vault, PG server, CAE, VNet, RG data sources return no secrets).
  - `[maybe-false]` `[defer]` gate fails on deleted roots (R5b) — carried.
  - `[low]` `[reject]` owned role assignments beyond the listed set (R1b) — consistent with R1a and ADR 0048 (AcrPush/AcrPull scope accepted there); no harm named.
  - `[low]` `[reject]` tests at mock-plan surface, not real plan — the intent rules out a real plan.
  - `[false]` `[reject]` provider download contradicts "no network init" — `init -backend=false` with the local plugin cache, as the intent's R4a reading.
- Also removed the deprecated `resource_group_name` argument from the three federated credentials (provider warning).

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

**Round 3 (CR-1, I-5):** no data source that lists credentials remains. `envs/prod` drops `data "azurerm_storage_account" "tfstate"` and the output `state_storage_account`; the backend block already names the account. Bootstrap and prod find `creativesoundstfstate` and `creativesoundsacr` through `data "azurerm_resources"`, which returns only the id and needs only Reader. A postcondition fails when the account or registry is missing, and the registry server is `<name>.azurecr.io`. `test_layout.py` now fails on any `data "azurerm_storage_account"` or `data "azurerm_container_registry"`. New tests: bootstrap `ac4_role_assignments` (plan_state on the container, AcrPush, Reader) and `ac4_state_account_missing`; prod `ac3_deploy` asserts the deploy Contributor scope; `test_ac4_backend` checks `resource_group_name` and `use_oidc`. Also removed the unused outputs `identity_id` and `workspace_id` and the stale observability comments (CL-4, CL-5), and the deprecated `resource_group_name` on the federated credentials. Verification: `terraform fmt -check -recursive terraform` OK; validate OK on both roots; `terraform test`: bootstrap 3/3, prod 7/7; layout unittest 13 OK; web unittest OK. Four new deferred items are in the frontmatter. followup_review_recommended: false (follow-up pass; patched: 0 high, 4 medium, 3 low).

**terraform/CLAUDE.md, round 3 addition:** outputs are `database_name`, `identity_principal_id`, `app_fqdn` and `private_network` (no `state_storage_account`). The plan identity needs only Reader; it never needs `listKeys`.

**Round 4 fix (2026-12-07):** the `tests_rebased` gate failed because the branch's `AGENTS.md` `sdlc-commands` block still listed `envs/shared`, `envs/dev` and `envs/staging` (commit 781603b restored it to an older branch point). `origin/main` b8bab39713ff2b81cdbeb3e4f7ac2e138b72f7ee already carries the bootstrap + prod block (proposal #113), so `AGENTS.md` now matches `origin/main` exactly (ADR 0004, T-8). No Terraform change. Re-verified: orchestrator pytest 481 passed, web unittests OK, layout unittest OK, `terraform fmt -check` OK.

# 0048. Run one `prod` environment on the shared Creative Sounds resources, with its own state container and log analytics deferred

- **Status:** Accepted
- **Date:** 2026-12-06
- **Deciders:** the owner, recorded by Claude Code
- **Stage / story:** owner change after stage 6 (spec v0.7 §2.3), before epic 12
- **Rules touched:** I-1, I-3, I-4, I-7, I-8, I-10, C-T1, C-T2, FR-65, FR-66, FR-67, NFR-S1, NFR-S2

## Context

ADR 0041 gave each of `dev`, `staging` and `prod` its own resource group, PostgreSQL server, Container Apps environment, Key Vault and Log Analytics workspace, plus a shared ACR (ADR 0047). The subscription `CREATIVE-SOUNDS` already runs the Creative Sounds app. On 2026-12-06 the owner decided that Simian has a single Azure environment, `prod`, and reuses the existing resources instead of creating its own (spec v0.7 §2.3).

Existing resources, found with read-only `az` queries on 2026-12-06:

| Resource | Name | Relevant settings |
|---|---|---|
| Resource group | `cs-dev-rg` | `westeurope` |
| PostgreSQL Flexible Server | `csdevpg` | Version 16, Burstable `Standard_B1ms`, 32 GB, 7-day backups, public access disabled, private endpoint `cs-dev-pg-pe` in `cs-dev-vnet`, password auth (Entra auth disabled). Databases: `cs` |
| Container Apps environment | `cs-dev-cae` | Consumption profile, VNet-integrated (subnet `cs-dev-aca-infra-snet`), external ingress, **no log destination** |
| Key Vault | `creativesounds-dev-kv` | RBAC authorization, public access disabled, default action Deny, private endpoint |
| Container registry | `creativesoundsacr` (`cs-acr-rg`) | Basic, admin user disabled |
| Terraform state | storage account `creativesoundstfstate` (`cs-tfstate-rg`) | Containers `tfstate` (Creative Sounds) and `medai-tfstate` |
| Log Analytics | none | |
| Network access | `cs-dev-vpn-vm` in `cs-dev-vnet` | The owner's VPN into the private network |

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Keep ADR 0041: own resources per environment | Full isolation from Creative Sounds | Three more PostgreSQL servers, environments and vaults to pay for and run; against the owner's decision |
| B. One `prod` environment on the shared resources; Simian adds only its own database, app, identity and secrets; separate state container | Cheapest; one place to operate; matches the owner's decision | Shared blast radius; private PostgreSQL and Key Vault need the VPN for data-plane work; ACR Basic cannot limit a push identity to Simian's repositories |
| C. Shared resources, managed by importing them into Simian's state | One Terraform view | Simian's `destroy` could delete Creative Sounds resources; two states would own the same resources |

## Decision

Option B.

1. **One environment.** Azure has only `prod`. Terraform has two roots: `terraform/bootstrap` (Simian's state container and GitHub OIDC identities) and `terraform/envs/prod`. The roots `envs/dev`, `envs/staging` and `envs/shared` and the `registry` module are removed. The mobile app keeps a `dev` configuration that points at a local backend and has no Azure resources.
2. **Shared resources are read, never owned.** `cs-dev-rg`, `csdevpg`, `cs-dev-cae`, `creativesounds-dev-kv`, `creativesoundsacr`, `cs-dev-vnet` and `creativesoundstfstate` appear only as `data` sources. Simian never creates, changes, imports or destroys them. A Simian `destroy` leaves Creative Sounds untouched.
3. **What Simian owns** (all in `cs-dev-rg`, tagged `project=simian`, `env=prod`):
   - the database `simian` on `csdevpg` (`azurerm_postgresql_flexible_server_database`); its roles are created by Ansible (FR-67)
   - the container app `simian-api` in `cs-dev-cae`, external ingress, `api_replicas` (default 1, min = max), probes `/healthz` and `/readyz`, ingress limited to Cloudflare ranges (ADR 0039)
   - its user-assigned identity `simian-api-id`, with `AcrPull` on `creativesoundsacr` and `Key Vault Secrets User` scoped to each `simian-*` secret, not the whole vault
   - the Key Vault secrets, all named `simian-*`. Their values are written by Ansible from inside `cs-dev-vnet` and never pass through Terraform state (ADR 0047, unchanged)
   - a cost budget filtered on `project=simian`
4. **State.** Simian's state lives in a new blob container `simian-tfstate` in `creativesoundstfstate`, key `prod.tfstate`, with blob lease locking (I-4). The owner creates the container once (the `bootstrap` root or the `az` CLI); it is the only step outside `envs/prod`.
5. **Network.** The app reaches PostgreSQL and Key Vault through the existing private endpoints, so no PostgreSQL firewall rule is needed. Everything that touches the database or secret values from outside the app (Ansible, restores, writing secret values) runs over the owner's VPN into `cs-dev-vnet`. Terraform's control-plane calls (database, app, role assignments) do not need the VPN.
6. **Images.** Images go to `creativesoundsacr` as `simian/api`, tagged with the git SHA and deployed by digest (I-6). ACR Basic has no repository-scoped permissions, so Simian's build identity can push to the whole registry. This is accepted and recorded in the compliance register.
7. **Deploys.** GitHub Actions deploys `prod` after a merge to `main`, behind a manual environment approval (I-7). The scheduled health check calls `/readyz` on `prod` only.
8. **Logs and alerts are deferred.** The Terraform contains a Log Analytics workspace (30-day retention) and every alert rule of ADR 0041 (5xx rate, restarts, readiness failures and one per `alerts` event) behind `enable_log_analytics`, which defaults to `false`. Nothing of it is deployed now. Turning it on also needs `cs-dev-cae` to send its logs to that workspace. That change is made by the owner outside Simian's Terraform, because the environment belongs to Creative Sounds, and Creative Sounds' logs will then flow there too. Until then, monitoring is the `/readyz` health-check workflow. The test that ties the alert rules to the backend `alerts` enum still runs.

## Consequences

- ADR 0041 is superseded by this ADR. ADR 0047 stays in force for keeping secrets out of state and for the OIDC identities in `bootstrap`; its shared-ACR root is superseded.
- PostgreSQL is version 16 (the existing server), not 17. The backend must not use features newer than PostgreSQL 16.
- Infrastructure rules I-3, I-8 and I-10 and coding rules C-T1 and C-T2 are rewritten from this ADR.
- Stories `12-1`, `12-4`, `12-5`, `12-6` and `12-7` are rescoped, keeping their keys. `12-1` reworks the Terraform merged in PR #24 (Pacala (DevOps)).
- The mobile `staging` configuration from story `1-2-mobile-scaffold` is no longer needed. Removing it is a follow-up owner issue.

## Compliance

S-2 / NFR-S2: secrets only in Key Vault, read through Simian's own identity, scoped per secret. NFR-S1: TLS at the ingress (`allowInsecure = false`), and PostgreSQL over the private endpoint with TLS. Only the owner runs `apply`, Ansible and the `cs-dev-cae` log change (I-2, FR-67.AC-7). User data stays in `westeurope`. The shared ACR push scope and the shared PostgreSQL server are recorded as accepted risks in `docs/compliance-register.md`.

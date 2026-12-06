# 0047. Put the shared ACR in its own root and keep every secret out of Terraform state

- **Status:** Proposed; the shared-ACR root is superseded by [0048](0048-one-prod-environment-on-shared-creative-sounds-resources.md), which keeps secrets out of state and the OIDC identities in `bootstrap`
- **Date:** 2026-12-05
- **Deciders:** Pacala (DevOps); Loredan (Architect) and the owner to accept
- **Stage / story:** stage infra, run 20261205-190841-full
- **Rules touched:** I-1, I-4, I-5, I-6, S-10, ADR 0041, ADR 0039

## Context

ADR 0041 puts the shared ACR in the `prod` resource group, and its secret values are created by someone it does not name. If the ACR lives in the prod root, the first prod apply needs an image in a registry that the same apply creates. The PostgreSQL admin password, the app's database credentials and the origin-auth header would all reach Terraform state if Terraform generated them.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. ACR in a `envs/shared` root and `rg-simian-shared`; Terraform creates no secret values (write-only ephemeral admin password; Ansible writes Key Vault) | Clean apply order; no secret in state; rotation and bootstrap are one playbook | One more root and resource group |
| B. As ADR 0041, with `-target` on the first prod apply; secrets via `azurerm_key_vault_secret` | Matches ADR 0041 literally | Manual `-target`; secrets in remote state; CI plan identity would need Key Vault read |

## Decision

Option A. The GitHub OIDC identities (plan: Reader plus the state lease; build: AcrPush; deploy-<env>: only its container app) live in `terraform/bootstrap`. The container app is created only when `deploy_api = true`, after Ansible has written its secrets. The Cloudflare edge module and the origin-auth header rule wait until the Cloudflare register row is `Approved`. The header rule will be owned by Ansible, not Terraform, so that its secret stays out of state.

## Consequences

- Bootstrap order in `terraform/CLAUDE.md`. The PostgreSQL firewall entry for the Container Apps outbound IP is an owner input after the first apply, because azurerm does not export that IP.
- The owner's Ansible run is mandatory before the first deploy.

## Compliance

S-10: no secret value in the repo, the image or Terraform state. I-5: OIDC only, with a separate identity per job type and environment.

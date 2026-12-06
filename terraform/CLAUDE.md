# terraform/

All Azure resources for simian (I-1, ADR 0041, draft ADR 0047). Agents run `fmt`, `validate` and `plan` only; **only the owner runs `apply`** (I-2).

## Layout

- `bootstrap/`: state storage account and the GitHub OIDC identities (plan, build, deploy-<env>). Local state, applied once by the owner.
- `envs/shared/`: the shared ACR in `rg-simian-shared`.
- `envs/{dev,staging,prod}/`: one root per environment. The three files differ only in `local.env` and the state key, so keep them in step.
- `modules/environment` composes `observability`, `keyvault`, `database` and `api` for one environment. `modules/registry` is used by `envs/shared`.
- `modules/observability/alert-events.json` is the closed list of alert events. The backend `alerts` enum test reads it.

## Checks

```
terraform fmt -check -recursive terraform
terraform -chdir=terraform/envs/<root> init -backend=false && terraform -chdir=terraform/envs/<root> validate
terraform -chdir=terraform/envs/<env> init -backend-config=storage_account_name=<state account>   # needs Azure login
terraform -chdir=terraform/envs/<env> plan
```

Commit `.terraform.lock.hcl`. Never commit state, plans or `.tfvars` (see `.gitignore`).

CI job `terraform` in `.github/workflows/ci.yml` (story 12-3) runs `fmt -check`, then `init -backend=false -input=false -lockfile=readonly` and `validate` on `bootstrap` and every `envs/*` root, with the version pinned as in `terraform.yml`. Pitfall: `-lockfile=readonly` fails when a provider change is not in the committed `.terraform.lock.hcl`, so run `init` locally and commit the lock file in the same PR. A new root under `envs/` is picked up automatically.

## Inputs (never secrets)

`TF_VAR_tenant_id`, `TF_VAR_owner_email`, `TF_VAR_owner_principal_id`, `TF_VAR_name_suffix` (a short unique suffix, the same in every root). Optional: `monthly_budget_eur`, `api_replicas`, `deploy_api`, `api_image` (digest-pinned), `api_env`, `database_allowed_ips`, `api_hostname`.

## Owner bootstrap order

1. `bootstrap`: apply locally. Then set the GitHub repo variables `AZURE_TENANT_ID`, `AZURE_PLAN_CLIENT_ID`, `AZURE_BUILD_CLIENT_ID`, `TF_STATE_ACCOUNT`, `TF_NAME_SUFFIX`, `ACR_NAME`, `OWNER_EMAIL`, `OWNER_PRINCIPAL_ID`. Also create the GitHub environments `dev`, `staging` and `prod` (approval required on `staging` and `prod`), each with the variable `AZURE_DEPLOY_CLIENT_ID`.
2. `envs/shared`: apply. CI can now push images.
3. Each environment, with `deploy_api = false`: apply. Then set `database_allowed_ips` to the Container Apps environment's outbound IP and apply again.
4. Ansible `db_rotate_passwords.yml`: it sets the admin password (Terraform's is random and never stored), creates the app roles and writes `db-admin-password`, `db-app-user` and `db-app-password` to Key Vault. Then put the other secrets listed in `api_key_vault_secrets` into Key Vault.
5. Merge to `main` so that `deploy-api` pushes an image. Then set `deploy_api = true` and `api_image = <acr>/simian-api@sha256:...` and apply. Later deploys come only from Actions.

## Not yet wired

`modules/edge` (Cloudflare DNS, proxy and rate-limit rule, ADR 0039) is not written, because the Cloudflare row in `docs/source-register.md` is not `Approved` (S-1). Until then `api_hostname` stays null and the ingress allowlist holds the Cloudflare ranges.

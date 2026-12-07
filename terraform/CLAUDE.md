# terraform/

Azure resources for simian (I-1, ADR 0048, which supersedes ADR 0041). Simian is one `prod` environment on Creative Sounds' shared resources. Agents run `fmt`, `validate` and offline `test` only; **only the owner runs `plan` against Azure and `apply`** (I-2).

## Layout

| Path | What it is |
|---|---|
| `bootstrap/` | Container `simian-tfstate` in Creative Sounds' account `creativesoundstfstate`, and the GitHub OIDC identities `plan` (PRs, Reader), `build` (images on `main`, AcrPush on `creativesoundsacr`) and `deploy-prod`. Local state, applied once by the owner. |
| `envs/prod/` | The only environment root. Backend `azurerm`: `creativesoundstfstate` / `simian-tfstate` / `prod.tfstate`, Entra ID auth, OIDC. |
| `modules/api/` | App `simian-api` in the shared `cs-dev-cae`, identity `simian-api-id` (AcrPull, and one `Key Vault Secrets User` per `simian-*` secret when `deploy_api`). Image pinned by digest; replicas min = max = `api_replicas`. |
| `modules/observability/` | Log Analytics, action group and alert rules. Counted by `enable_log_analytics` (default `false`). `alert-events.json` is the closed list of alert events; the backend `alerts` enum test reads it. |
| `tests/test_layout.py` | Stdlib check: the seven shared names appear only in `data` blocks, no firewall rule, roots are exactly `bootstrap` and `envs/prod`, backend values, `enable_log_analytics` default. |

Shared, read-only (`data` sources, never `resource` or `import`, ADR 0048, CR-0048-1): `cs-dev-rg`, `csdevpg`, `cs-dev-cae`, `creativesounds-dev-kv`, `creativesoundsacr`, `cs-dev-vnet`, `creativesoundstfstate`. Simian owns only database `simian` (`prevent_destroy`), the app, its identity and roles, the deploy identity's Contributor on the app, and the budget (tag filter `project=simian`). Tags `project=simian`, `env=prod` on every taggable owned resource (I-8).

Pitfall: never use `data "azurerm_storage_account"` or `data "azurerm_container_registry"`; they list keys or admin credentials into state (I-5). Find the account and registry through `data "azurerm_resources"`, which needs only Reader. The layout test fails on either.

## Checks

```
terraform fmt -check -recursive terraform
terraform -chdir=terraform/<bootstrap|envs/prod> init -backend=false -input=false
terraform -chdir=terraform/<bootstrap|envs/prod> validate
terraform -chdir=terraform/<bootstrap|envs/prod> test        # offline, mock_provider "azurerm"
python3 -m unittest discover -s terraform/tests -t terraform -v
```

Without network, add `-plugin-dir=<local provider cache>` to `init`. Commit `.terraform.lock.hcl`. Never commit state, plans or `.tfvars` (see `.gitignore`).

CI job `terraform` in `.github/workflows/ci.yml` (story 12-3) runs `fmt -check`, then `init -backend=false -input=false -lockfile=readonly` and `validate` on `bootstrap` and every `envs/*` root. Pitfall: `-lockfile=readonly` fails when a provider change is not in the committed `.terraform.lock.hcl`, so run `init` locally and commit the lock file in the same PR. Neither `terraform test` nor the layout unittest runs in CI or the `tests` gate yet; adding them is an owner PR.

Pitfall: `.github/workflows/terraform.yml` and `deploy-api.yml` still target the deleted roots and old names (`envs/dev|staging|shared`, `rg-simian-<env>`, image `simian-api`). They need an owner PR to match ADR 0048 (plan matrix `prod` only, image `simian/api`).

## Inputs (never secrets)

| Input | Default | Notes |
|---|---|---|
| `owner_email` | required | Budget warning and alerts. |
| `monthly_budget_eur` | 30 | `[ASSUMPTION]` until the owner states the ceiling. |
| `budget_start_date` | `2027-01-01T00:00:00Z` | First of a month; Azure rejects a past start on create. |
| `api_replicas` | 1 | |
| `deploy_api` | `false` | Needs `api_image`, and every secret in `api_key_vault_secrets` in Key Vault. |
| `api_image` | null | `<acr>/simian/api@sha256:…` |
| `api_env` | `{}` | Extra non-secret `SIMIAN_*` settings. |
| `api_key_vault_secrets` | seven `simian-*` names | Env var → Key Vault secret name; must match `^simian-[a-z0-9-]+$`. |
| `api_hostname` | null | Stays null until `modules/edge` exists. |
| `ingress_allowed_cidrs` | Cloudflare IPv4 ranges | The owner refreshes the list. |
| `enable_log_analytics` | `false` | See owner order, step 5. |

Outputs of `envs/prod`: `database_name`, `identity_principal_id`, `app_fqdn`, `private_network`. The plan identity needs only Reader; it never needs `listKeys`.

## Owner order

1. `bootstrap`: apply locally. Then set the GitHub variables and the `prod` environment's `AZURE_DEPLOY_CLIENT_ID` from its outputs.
2. `envs/prod` with `deploy_api = false`: apply. This creates database `simian`, the identity and the budget.
3. Ansible over the VPN into `cs-dev-vnet`: create the database roles and write the `simian-*` secret values to Key Vault. Secret values and Ansible always need the VPN. (Ansible inventories still use the old names until stories 12-6 to 12-8.)
4. Set `deploy_api = true` and `api_image = <acr>/simian/api@sha256:…` and apply.
5. Optional: `enable_log_analytics = true` also needs the owner to point `cs-dev-cae`'s log destination at the workspace outside Simian's Terraform; Creative Sounds' logs then flow there too (ADR 0048 decision 8).

## Not yet wired

- `modules/edge` (Cloudflare DNS, proxy and rate-limit rule, ADR 0039) is not written, because the Cloudflare row in `docs/source-register.md` is not `Approved` (S-1). Until then `api_hostname` stays null and the ingress allowlist holds the Cloudflare ranges.
- Simian's own `pg_dump` backup target went with the deleted `modules/database`; `ansible/playbooks/db_backup.yml` has no target. Stories 12-6 to 12-8 must choose one (ADR 0048).

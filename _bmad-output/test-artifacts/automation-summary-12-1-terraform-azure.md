# Automation summary: story 12-1-terraform-azure

Eufrosina (QA), run `20261205-190841-full`, step `qa`, round 1. Test names carry the criterion IDs (T-1).

## Commands

- `python3 -m unittest discover -s terraform/tests -t terraform -v` (12 tests, stdlib)
- `terraform -chdir=terraform/envs/prod test` (7 runs, mocked `azurerm`, `command = plan`)
- `terraform -chdir=terraform/bootstrap test` (1 run, mocked `azurerm`)

All of them pass offline, with no Azure credentials.

## Coverage by acceptance criterion

| AC | Tests |
|----|-------|
| AC-1 | `test_ac1_roots_are_bootstrap_and_prod`, `test_ac1_superseded_roots_and_modules_removed`. The `AGENTS.md` `terraform_plan` update is an owner PR, so no test covers it. |
| AC-2 | `test_ac2_shared_names_only_in_data_blocks`, `test_ac2_each_shared_resource_is_a_data_source`, `test_ac2_check_fails_when_shared_resource_is_managed` (the check catches a synthetic `resource` or `import` of each of the seven shared names) |
| AC-3 | `test_ac3_no_firewall_rule`, `test_ac3_taggable_owned_resources_carry_tags`, `test_ac3_root_tags_are_project_simian_env_prod`; tftest runs `ac3_ac5_default_plan` (DB `simian` on `csdevpg`, `api_replicas` = 1, tags), `ac3_deploy`, `ac3_missing_image`, `ac3_bad_secret_name`, `ac3_api_module_owned_resources` (`simian-api` in `cs-dev-cae`, min = max = 1, `/healthz` and `/readyz` probes, `simian-api-id`, AcrPull on the registry, one Secrets User per `simian-*` secret scoped to that secret, tags), `ac3_api_module_rejects_tag_image` |
| AC-4 | `test_ac4_backend`, `test_ac4_bootstrap_creates_state_container_and_oidc_identities`; tftest `ac4_bootstrap_state_container_and_oidc_identities` (container `simian-tfstate` on `creativesoundstfstate`, private; plan, build and deploy-prod identities; GitHub OIDC issuer and repository subjects). `fmt` and `validate` run in the `terraform_plan` gate and CI. A real `plan` needs the owner's credentials. |
| AC-5 | `test_ac5_log_analytics_off_by_default`, `test_ac5_alerts_only_behind_enable_log_analytics`; tftest `ac3_ac5_default_plan` (no observability module), `ac5_logs_on` (one rule per event in `alert-events.json`). The `terraform/CLAUDE.md` text is bookkeeping, written after the merge, so no test covers it. |

## Gaps

- No gate or CI job runs these tests yet. Adding them to the `sdlc-commands` `tests` block and to the CI `terraform` job is an owner PR.
- The AC-5 documentation (the `cs-dev-cae` log destination step and the VPN requirement) and the AC-1 `AGENTS.md` commands are owner and bookkeeping changes, so they are left untested.

## Round 3 (review r2 findings)

- CR-1 (I-5): the prod root no longer reads `azurerm_storage_account` (fixed in 5095fa3). `test_ac4_no_credential_listing_data_sources` fails on any `data "azurerm_storage_account"` or `data "azurerm_container_registry"` in `terraform/`, so the ListKeys read cannot come back.
- CR-3 (AC-2): `blocks()` now parses every top-level block and ends it at its own closing `}`. `test_ac2_check_fails_when_shared_resource_is_managed` also checks that a shared name in a `module` or `output` after a data block is flagged. The new `test_ac3_tags_check_fails_for_untagged_resource_before_tagged_block` checks that `tags =` in a later block does not count for an untagged resource. The `terraform` block is exempt because its backend must name `creativesoundstfstate` (AC-4).
- CR-7 (T-1): role scopes are now checked against literal ids: per-secret Secrets User, AcrPull, `plan_state` (the container's ARM id, as azurerm 4.x returns it with `storage_account_id`) and `build_acr_push`.
- Counts: unittest 14, prod tftest 7, bootstrap tftest 3. All pass offline.
- Not covered by tests: CR-2, CR-4, CR-5, CR-6, CR-8 and CR-9 are code, owner or bookkeeping items for Marghioala (Developer) and the owner.

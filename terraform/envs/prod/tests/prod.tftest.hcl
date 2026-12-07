# Offline plan tests for the prod root (ADR 0048). No Azure credentials: the provider is mocked.

mock_provider "azurerm" {
  mock_data "azurerm_resource_group" {
    defaults = {
      id       = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg"
      location = "westeurope"
    }
  }
  mock_data "azurerm_postgresql_flexible_server" {
    defaults = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.DBforPostgreSQL/flexibleServers/csdevpg"
    }
  }
  mock_data "azurerm_container_app_environment" {
    defaults = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.App/managedEnvironments/cs-dev-cae"
    }
  }
  mock_data "azurerm_key_vault" {
    defaults = {
      id        = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.KeyVault/vaults/creativesounds-dev-kv"
      vault_uri = "https://creativesounds-dev-kv.vault.azure.net/"
    }
  }
  mock_data "azurerm_resources" {
    defaults = {
      resources = [{
        id       = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
        name     = "creativesoundsacr"
        type     = "Microsoft.ContainerRegistry/registries"
        location = "westeurope"
        tags     = {}
      }]
    }
  }
  mock_data "azurerm_virtual_network" {
    defaults = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.Network/virtualNetworks/cs-dev-vnet"
    }
  }
}

variables {
  owner_email = "owner@example.com"
}

run "ac3_ac5_default_plan" {
  command = plan

  assert {
    condition     = azurerm_postgresql_flexible_server_database.simian.name == "simian"
    error_message = "database simian must be planned"
  }
  assert {
    condition     = azurerm_postgresql_flexible_server_database.simian.server_id == data.azurerm_postgresql_flexible_server.shared.id && endswith(azurerm_postgresql_flexible_server_database.simian.server_id, "/flexibleServers/csdevpg")
    error_message = "AC-3: database simian lives on csdevpg"
  }
  assert {
    condition     = var.api_replicas == 1
    error_message = "AC-3: api_replicas defaults to 1"
  }
  assert {
    condition     = local.tags.project == "simian" && local.tags.env == "prod" && length(local.tags) == 2
    error_message = "AC-3: owned resources are tagged project=simian, env=prod (I-8)"
  }
  assert {
    condition     = !module.api.app_created && length(module.api.secret_reader_secrets) == 0
    error_message = "no app and no secret roles by default"
  }
  assert {
    condition     = length(module.observability) == 0
    error_message = "no Log Analytics or alerts by default"
  }
  assert {
    condition     = azurerm_consumption_budget_resource_group.simian.name == "budget-simian-prod"
    error_message = "budget must be planned"
  }
  assert {
    condition     = anytrue([for t in azurerm_consumption_budget_resource_group.simian.filter[0].tag : t.name == "project" && contains(t.values, "simian")])
    error_message = "budget counts only project=simian costs"
  }
  assert {
    condition     = length(azurerm_role_assignment.deploy) == 0
    error_message = "no deploy role without the app"
  }
}

run "ac3_deploy" {
  command = plan

  override_resource {
    target          = module.api.azurerm_container_app.api
    override_during = plan
    values = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.App/containerApps/simian-api"
    }
  }

  variables {
    deploy_api = true
    api_image  = "creativesoundsacr.azurecr.io/simian/api@sha256:0000000000000000000000000000000000000000000000000000000000000000"
  }

  assert {
    condition     = module.api.app_created
    error_message = "app must be planned"
  }
  assert {
    condition     = length(module.api.secret_reader_secrets) == length(var.api_key_vault_secrets)
    error_message = "one Secrets User assignment per secret"
  }
  assert {
    condition     = length(azurerm_role_assignment.deploy) == 1
    error_message = "deploy identity gets Contributor on the app only when deployed"
  }
  assert {
    condition     = azurerm_role_assignment.deploy[0].role_definition_name == "Contributor" && azurerm_role_assignment.deploy[0].scope == module.api.app_id
    error_message = "I-5: deploy identity's Contributor is scoped to the simian-api app only"
  }
}

run "ac3_missing_image" {
  command = plan

  variables {
    deploy_api = true
  }

  expect_failures = [var.deploy_api]
}

run "ac3_bad_secret_name" {
  command = plan

  variables {
    api_key_vault_secrets = { SIMIAN_X = "other-secret" }
  }

  expect_failures = [var.api_key_vault_secrets]
}

run "ac5_logs_on" {
  command = plan

  variables {
    enable_log_analytics = true
    deploy_api           = true
    api_image            = "creativesoundsacr.azurecr.io/simian/api@sha256:0000000000000000000000000000000000000000000000000000000000000000"
  }

  assert {
    condition     = length(module.observability) == 1
    error_message = "observability module must be created"
  }
  assert {
    condition     = length(module.observability[0].event_rule_names) == length(jsondecode(file("../../modules/observability/alert-events.json")).events)
    error_message = "one rule per alert event"
  }
}

# AC-3: the app module as the root wires it (shared CAE, ACR and vault ids), asserted on its own resources.
run "ac3_api_module_owned_resources" {
  command = plan

  module {
    source = "../../modules/api"
  }

  variables {
    resource_group_name          = "cs-dev-rg"
    location                     = "westeurope"
    tags                         = { project = "simian", env = "prod" }
    container_app_environment_id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.App/managedEnvironments/cs-dev-cae"
    deploy_app                   = true
    image                        = "creativesoundsacr.azurecr.io/simian/api@sha256:0000000000000000000000000000000000000000000000000000000000000000"
    registry_server              = "creativesoundsacr.azurecr.io"
    registry_id                  = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
    key_vault_id                 = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.KeyVault/vaults/creativesounds-dev-kv"
    key_vault_uri                = "https://creativesounds-dev-kv.vault.azure.net/"
    key_vault_secrets            = { SIMIAN_MARKER_KEY = "simian-marker-key", SIMIAN_REVIEWER_KEY = "simian-reviewer-key" }
    ingress_allowed_cidrs        = ["173.245.48.0/20"]
  }

  assert {
    condition     = azurerm_container_app.api[0].name == "simian-api" && azurerm_container_app.api[0].container_app_environment_id == var.container_app_environment_id
    error_message = "AC-3: container app simian-api in cs-dev-cae"
  }
  assert {
    condition     = azurerm_container_app.api[0].template[0].min_replicas == 1 && azurerm_container_app.api[0].template[0].max_replicas == 1
    error_message = "AC-3: api_replicas default 1 sets min and max (FR-66.AC-2)"
  }
  assert {
    condition     = azurerm_container_app.api[0].template[0].container[0].liveness_probe[0].path == "/healthz" && azurerm_container_app.api[0].template[0].container[0].readiness_probe[0].path == "/readyz"
    error_message = "AC-3: probes /healthz and /readyz"
  }
  assert {
    condition     = azurerm_user_assigned_identity.api.name == "simian-api-id"
    error_message = "AC-3: identity simian-api-id"
  }
  assert {
    condition     = azurerm_role_assignment.acr_pull.role_definition_name == "AcrPull" && azurerm_role_assignment.acr_pull.scope == "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
    error_message = "AC-3: AcrPull on creativesoundsacr"
  }
  assert {
    condition = (
      length(azurerm_role_assignment.secret_reader) == 2 &&
      alltrue([for k, r in azurerm_role_assignment.secret_reader : r.role_definition_name == "Key Vault Secrets User" && startswith(k, "simian-")]) &&
      azurerm_role_assignment.secret_reader["simian-marker-key"].scope == "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.KeyVault/vaults/creativesounds-dev-kv/secrets/simian-marker-key" &&
      azurerm_role_assignment.secret_reader["simian-reviewer-key"].scope == "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.KeyVault/vaults/creativesounds-dev-kv/secrets/simian-reviewer-key"
    )
    error_message = "AC-3: Key Vault Secrets User per simian-* secret, scoped to the secret, never the vault"
  }
  assert {
    condition     = azurerm_container_app.api[0].tags["project"] == "simian" && azurerm_container_app.api[0].tags["env"] == "prod" && azurerm_user_assigned_identity.api.tags["project"] == "simian" && azurerm_user_assigned_identity.api.tags["env"] == "prod"
    error_message = "AC-3: owned resources tagged project=simian, env=prod (I-8)"
  }
}

run "ac3_api_module_rejects_tag_image" {
  command = plan

  module {
    source = "../../modules/api"
  }

  variables {
    resource_group_name          = "cs-dev-rg"
    location                     = "westeurope"
    tags                         = { project = "simian", env = "prod" }
    container_app_environment_id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.App/managedEnvironments/cs-dev-cae"
    deploy_app                   = true
    image                        = "creativesoundsacr.azurecr.io/simian/api:latest"
    registry_server              = "creativesoundsacr.azurecr.io"
    registry_id                  = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
    key_vault_id                 = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.KeyVault/vaults/creativesounds-dev-kv"
    key_vault_uri                = "https://creativesounds-dev-kv.vault.azure.net/"
    ingress_allowed_cidrs        = ["173.245.48.0/20"]
  }

  expect_failures = [var.image]
}

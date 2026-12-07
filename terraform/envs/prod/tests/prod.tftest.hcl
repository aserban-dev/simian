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
  mock_data "azurerm_container_registry" {
    defaults = {
      id           = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
      login_server = "creativesoundsacr.azurecr.io"
    }
  }
  mock_data "azurerm_virtual_network" {
    defaults = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg/providers/Microsoft.Network/virtualNetworks/cs-dev-vnet"
    }
  }
  mock_data "azurerm_storage_account" {
    defaults = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-tfstate-rg/providers/Microsoft.Storage/storageAccounts/creativesoundstfstate"
    }
  }
}

variables {
  owner_email = "owner@example.com"
}

run "default_plan" {
  command = plan

  assert {
    condition     = azurerm_postgresql_flexible_server_database.simian.name == "simian"
    error_message = "database simian must be planned"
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

run "deploy" {
  command = plan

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
}

run "missing_image" {
  command = plan

  variables {
    deploy_api = true
  }

  expect_failures = [var.deploy_api]
}

run "bad_secret_name" {
  command = plan

  variables {
    api_key_vault_secrets = { SIMIAN_X = "other-secret" }
  }

  expect_failures = [var.api_key_vault_secrets]
}

run "logs_on" {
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

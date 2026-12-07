# Offline plan tests for bootstrap (story 12-1 AC-4, ADR 0048). No Azure credentials: the provider is mocked.

mock_provider "azurerm" {
  mock_data "azurerm_resource_group" {
    defaults = {
      id       = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-dev-rg"
      location = "westeurope"
    }
  }
}

override_data {
  target = data.azurerm_resources.tfstate
  values = {
    resources = [{
      id       = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-tfstate-rg/providers/Microsoft.Storage/storageAccounts/creativesoundstfstate"
      name     = "creativesoundstfstate"
      type     = "Microsoft.Storage/storageAccounts"
      location = "westeurope"
      tags     = {}
    }]
  }
}

override_data {
  target = data.azurerm_resources.acr
  values = {
    resources = [{
      id       = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
      name     = "creativesoundsacr"
      type     = "Microsoft.ContainerRegistry/registries"
      location = "westeurope"
      tags     = {}
    }]
  }
}

run "ac4_bootstrap_state_container_and_oidc_identities" {
  command = plan

  assert {
    condition     = azurerm_storage_container.tfstate.name == "simian-tfstate" && endswith(azurerm_storage_container.tfstate.storage_account_id, "/resourceGroups/cs-tfstate-rg/providers/Microsoft.Storage/storageAccounts/creativesoundstfstate")
    error_message = "AC-4: container simian-tfstate in creativesoundstfstate"
  }
  assert {
    condition     = azurerm_storage_container.tfstate.container_access_type == "private"
    error_message = "AC-4: state container is private"
  }
  assert {
    condition = (
      azurerm_user_assigned_identity.plan.name == "id-simian-gha-plan" &&
      azurerm_user_assigned_identity.build.name == "id-simian-gha-build" &&
      azurerm_user_assigned_identity.deploy_prod.name == "id-simian-gha-deploy-prod"
    )
    error_message = "AC-4: OIDC identities plan, build and deploy-prod"
  }
  assert {
    condition = alltrue([for c in [
      azurerm_federated_identity_credential.plan_pr,
      azurerm_federated_identity_credential.build_main,
      azurerm_federated_identity_credential.deploy_prod,
    ] : c.issuer == "https://token.actions.githubusercontent.com" && startswith(c.subject, "repo:aserban-dev/simian:")])
    error_message = "AC-4: each identity trusts only GitHub Actions tokens for this repository"
  }
  assert {
    condition     = azurerm_federated_identity_credential.deploy_prod.subject == "repo:aserban-dev/simian:environment:prod"
    error_message = "AC-4: deploy-prod only from the approval-gated environment prod (I-7)"
  }
  assert {
    condition     = azurerm_user_assigned_identity.plan.tags["project"] == "simian" && azurerm_user_assigned_identity.plan.tags["env"] == "prod"
    error_message = "I-8: identities tagged project=simian, env=prod"
  }
}

run "ac4_role_assignments" {
  command = plan

  override_resource {
    target          = azurerm_storage_container.tfstate
    override_during = plan
    values = {
      id = "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-tfstate-rg/providers/Microsoft.Storage/storageAccounts/creativesoundstfstate/blobServices/default/containers/simian-tfstate"
    }
  }

  assert {
    condition     = azurerm_role_assignment.plan_state.role_definition_name == "Storage Blob Data Contributor" && azurerm_role_assignment.plan_state.scope == "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-tfstate-rg/providers/Microsoft.Storage/storageAccounts/creativesoundstfstate/blobServices/default/containers/simian-tfstate"
    error_message = "I-5: plan identity writes blobs only in the simian-tfstate container"
  }
  assert {
    condition     = azurerm_role_assignment.build_acr_push.role_definition_name == "AcrPush" && azurerm_role_assignment.build_acr_push.scope == "/subscriptions/00000000-0000-0000-0000-000000000000/resourceGroups/cs-acr-rg/providers/Microsoft.ContainerRegistry/registries/creativesoundsacr"
    error_message = "I-5: build identity gets AcrPush on the shared registry"
  }
  assert {
    condition     = azurerm_role_assignment.plan_reader.role_definition_name == "Reader"
    error_message = "I-5: plan identity is read-only on Azure resources"
  }
}

run "ac4_state_account_missing" {
  command = plan

  override_data {
    target = data.azurerm_resources.tfstate
    values = { resources = [] }
  }

  expect_failures = [data.azurerm_resources.tfstate]
}

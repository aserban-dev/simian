# Bootstrap, applied once by the owner with local state (I-4, ADR 0048). Creates:
# - the blob container `simian-tfstate` in Creative Sounds' state account (looked up by id, never owned);
# - the GitHub Actions OIDC identities (I-5): plan (PRs), build (push images on main), deploy-prod;
# - the build identity's AcrPush on the shared registry (ACR Basic cannot scope it to `simian/*`; accepted in ADR 0048).
# No secrets are created. After apply, the owner sets the GitHub variables listed in terraform/CLAUDE.md.

terraform {
  required_version = ">= 1.11.0"
  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 4.40"
    }
  }
}

provider "azurerm" {
  features {}
  subscription_id     = var.subscription_id
  storage_use_azuread = true
}

variable "subscription_id" {
  type    = string
  default = "70368780-188c-47cf-b9f8-5263c0cfa9dd" # CREATIVE-SOUNDS (spec §2.3)
}

variable "github_repository" {
  type    = string
  default = "aserban-dev/simian"
}

locals {
  tags     = { project = "simian", env = "prod" }
  issuer   = "https://token.actions.githubusercontent.com"
  audience = ["api://AzureADTokenExchange"]
}

# --- Shared Creative Sounds resources: read only ---

data "azurerm_resource_group" "shared" {
  name = "cs-dev-rg"
}

# Generic lookup, not `azurerm_storage_account`: that data source calls ListKeys and would write the
# account's access keys into this state (I-5). This one returns only the id, and Reader is enough.
data "azurerm_resources" "tfstate" {
  name                = "creativesoundstfstate"
  resource_group_name = "cs-tfstate-rg"
  type                = "Microsoft.Storage/storageAccounts"
}

data "azurerm_container_registry" "shared" {
  name                = "creativesoundsacr"
  resource_group_name = "cs-acr-rg"
}

# --- Simian's state container ---

resource "azurerm_storage_container" "tfstate" {
  name                  = "simian-tfstate"
  storage_account_id    = one(data.azurerm_resources.tfstate.resources).id
  container_access_type = "private"

  lifecycle {
    precondition {
      condition     = length(data.azurerm_resources.tfstate.resources) == 1
      error_message = "Storage account creativesoundstfstate not found in cs-tfstate-rg."
    }
  }
}

# --- GitHub Actions identities (OIDC, no stored credentials), in cs-dev-rg ---

resource "azurerm_user_assigned_identity" "plan" {
  name                = "id-simian-gha-plan"
  resource_group_name = data.azurerm_resource_group.shared.name
  location            = data.azurerm_resource_group.shared.location
  tags                = local.tags
}

resource "azurerm_federated_identity_credential" "plan_pr" {
  name                = "github-pull-request"
  resource_group_name = data.azurerm_resource_group.shared.name
  parent_id           = azurerm_user_assigned_identity.plan.id
  issuer              = local.issuer
  audience            = local.audience
  subject             = "repo:${var.github_repository}:pull_request"
}

# Plan reads everything and takes the state lease; it changes no resource.
resource "azurerm_role_assignment" "plan_reader" {
  scope                = "/subscriptions/${var.subscription_id}"
  role_definition_name = "Reader"
  principal_id         = azurerm_user_assigned_identity.plan.principal_id
  principal_type       = "ServicePrincipal"
}

resource "azurerm_role_assignment" "plan_state" {
  scope                = azurerm_storage_container.tfstate.id
  role_definition_name = "Storage Blob Data Contributor"
  principal_id         = azurerm_user_assigned_identity.plan.principal_id
  principal_type       = "ServicePrincipal"
}

resource "azurerm_user_assigned_identity" "build" {
  name                = "id-simian-gha-build"
  resource_group_name = data.azurerm_resource_group.shared.name
  location            = data.azurerm_resource_group.shared.location
  tags                = local.tags
}

resource "azurerm_federated_identity_credential" "build_main" {
  name                = "github-main"
  resource_group_name = data.azurerm_resource_group.shared.name
  parent_id           = azurerm_user_assigned_identity.build.id
  issuer              = local.issuer
  audience            = local.audience
  subject             = "repo:${var.github_repository}:ref:refs/heads/main"
}

resource "azurerm_role_assignment" "build_acr_push" {
  scope                = data.azurerm_container_registry.shared.id
  role_definition_name = "AcrPush"
  principal_id         = azurerm_user_assigned_identity.build.principal_id
  principal_type       = "ServicePrincipal"
}

resource "azurerm_user_assigned_identity" "deploy_prod" {
  name                = "id-simian-gha-deploy-prod"
  resource_group_name = data.azurerm_resource_group.shared.name
  location            = data.azurerm_resource_group.shared.location
  tags                = local.tags
}

# Only a job running in the approval-gated GitHub environment `prod` gets this token (I-7).
resource "azurerm_federated_identity_credential" "deploy_prod" {
  name                = "github-env-prod"
  resource_group_name = data.azurerm_resource_group.shared.name
  parent_id           = azurerm_user_assigned_identity.deploy_prod.id
  issuer              = local.issuer
  audience            = local.audience
  subject             = "repo:${var.github_repository}:environment:prod"
}

# The deploy identity gets Contributor on the `simian-api` app only, assigned in envs/prod once the app
# exists (register row azure_arm: "deploy-prod = its container app only"). It never runs Terraform.

output "state_container_name" {
  value = azurerm_storage_container.tfstate.name
}

output "plan_client_id" {
  value = azurerm_user_assigned_identity.plan.client_id
}

output "build_client_id" {
  value = azurerm_user_assigned_identity.build.client_id
}

output "deploy_prod_client_id" {
  value = azurerm_user_assigned_identity.deploy_prod.client_id
}

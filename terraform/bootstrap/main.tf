# Bootstrap, applied once by the owner with local state (I-4, ADR 0041). Creates:
# - the Terraform state storage account (blob lease locking, Entra ID only, versioning);
# - the GitHub Actions OIDC identities (I-5): plan (PRs), build (push images on main), deploy-<env>.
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

variable "location" {
  type    = string
  default = "westeurope"
}

variable "state_storage_account_name" {
  type        = string
  description = "Globally unique, 3-24 lowercase alphanumerics (for example stsimiantfstate<suffix>)."
}

variable "github_repository" {
  type    = string
  default = "aserban-dev/simian"
}

locals {
  tags         = { project = "simian", env = "shared" }
  environments = toset(["dev", "staging", "prod"])
  issuer       = "https://token.actions.githubusercontent.com"
  audience     = ["api://AzureADTokenExchange"]
}

resource "azurerm_resource_group" "tfstate" {
  name     = "rg-simian-tfstate"
  location = var.location
  tags     = local.tags
}

resource "azurerm_storage_account" "tfstate" {
  name                            = var.state_storage_account_name
  resource_group_name             = azurerm_resource_group.tfstate.name
  location                        = var.location
  account_tier                    = "Standard"
  account_replication_type        = "LRS"
  min_tls_version                 = "TLS1_2"
  https_traffic_only_enabled      = true
  allow_nested_items_to_be_public = false
  shared_access_key_enabled       = false
  tags                            = local.tags

  blob_properties {
    versioning_enabled = true
    delete_retention_policy {
      days = 30
    }
  }
}

resource "azurerm_storage_container" "tfstate" {
  name                  = "tfstate"
  storage_account_id    = azurerm_storage_account.tfstate.id
  container_access_type = "private"
}

# --- GitHub Actions identities (OIDC, no stored credentials) ---

resource "azurerm_user_assigned_identity" "plan" {
  name                = "id-simian-gha-plan"
  resource_group_name = azurerm_resource_group.tfstate.name
  location            = var.location
  tags                = local.tags
}

resource "azurerm_federated_identity_credential" "plan_pr" {
  name                = "github-pull-request"
  resource_group_name = azurerm_resource_group.tfstate.name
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
  resource_group_name = azurerm_resource_group.tfstate.name
  location            = var.location
  tags                = local.tags
}

resource "azurerm_federated_identity_credential" "build_main" {
  name                = "github-main"
  resource_group_name = azurerm_resource_group.tfstate.name
  parent_id           = azurerm_user_assigned_identity.build.id
  issuer              = local.issuer
  audience            = local.audience
  subject             = "repo:${var.github_repository}:ref:refs/heads/main"
}

resource "azurerm_user_assigned_identity" "deploy" {
  for_each            = local.environments
  name                = "id-simian-gha-deploy-${each.key}"
  resource_group_name = azurerm_resource_group.tfstate.name
  location            = var.location
  tags                = merge(local.tags, { env = each.key })
}

# Only a job running in the matching GitHub environment (approval-gated for staging and prod) gets this token.
resource "azurerm_federated_identity_credential" "deploy_env" {
  for_each            = local.environments
  name                = "github-env-${each.key}"
  resource_group_name = azurerm_resource_group.tfstate.name
  parent_id           = azurerm_user_assigned_identity.deploy[each.key].id
  issuer              = local.issuer
  audience            = local.audience
  subject             = "repo:${var.github_repository}:environment:${each.key}"
}

output "state_storage_account_name" {
  value = azurerm_storage_account.tfstate.name
}

output "plan_client_id" {
  value = azurerm_user_assigned_identity.plan.client_id
}

output "build_client_id" {
  value = azurerm_user_assigned_identity.build.client_id
}

output "deploy_client_ids" {
  value = { for k, v in azurerm_user_assigned_identity.deploy : k => v.client_id }
}

# Shared root: the one ACR used by every environment (draft ADR 0047: own resource group, applied
# before the environments, so the first image can be pushed before any container app exists).

terraform {
  required_version = ">= 1.11.0"

  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 4.40"
    }
  }

  backend "azurerm" {
    resource_group_name = "rg-simian-tfstate"
    container_name      = "tfstate"
    key                 = "shared.tfstate"
    use_azuread_auth    = true
    use_oidc            = true
  }
}

provider "azurerm" {
  features {}
  subscription_id     = var.subscription_id
  use_oidc            = true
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

variable "name_suffix" {
  type = string
}

locals {
  tags = { project = "simian", env = "shared" }
}

data "azurerm_user_assigned_identity" "build" {
  name                = "id-simian-gha-build"
  resource_group_name = "rg-simian-tfstate"
}

resource "azurerm_resource_group" "shared" {
  name     = "rg-simian-shared"
  location = var.location
  tags     = local.tags
}

module "registry" {
  source              = "../../modules/registry"
  name                = "acrsimian${var.name_suffix}"
  resource_group_name = azurerm_resource_group.shared.name
  location            = var.location
  tags                = local.tags
  push_principal_ids  = { github_build = data.azurerm_user_assigned_identity.build.principal_id }
}

output "registry_login_server" {
  value = module.registry.login_server
}

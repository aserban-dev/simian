# Root for the staging environment. dev/, staging/ and prod/ differ only in `local.env` and the state key;
# keep the three in step (terraform/CLAUDE.md). Non-secret inputs come from TF_VAR_* in GitHub
# (repository/environment variables) or the owner's shell; never from a committed .tfvars with secrets.

terraform {
  required_version = ">= 1.11.0"

  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 4.40"
    }
    random = {
      source  = "hashicorp/random"
      version = "~> 3.7"
    }
  }

  # State: owner-bootstrapped storage account, blob lease locking, Entra ID auth (I-4, ADR 0041).
  # storage_account_name is passed at init: -backend-config=storage_account_name=<bootstrap output>.
  backend "azurerm" {
    resource_group_name = "rg-simian-tfstate"
    container_name      = "tfstate"
    key                 = "staging.tfstate"
    use_azuread_auth    = true
    use_oidc            = true
  }
}

locals {
  env = "staging"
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

variable "tenant_id" {
  type = string
}

variable "owner_email" {
  type = string
}

variable "owner_principal_id" {
  type = string
}

variable "name_suffix" {
  type        = string
  description = "Short lowercase suffix for globally unique names; the same one used in envs/shared."
}

variable "monthly_budget_eur" {
  type    = number
  default = 30 # [ASSUMPTION] placeholder until the owner states the ceiling (I-8)
}

variable "api_replicas" {
  type    = number
  default = 1
}

variable "deploy_api" {
  type    = bool
  default = false
}

variable "api_image" {
  type    = string
  default = null
}

variable "api_env" {
  type        = map(string)
  description = "Extra non-secret SIMIAN_* settings (Firebase project id and number, App Check app ids, CDN base URL)."
  default     = {}
}

variable "api_key_vault_secrets" {
  type        = map(string)
  description = "Env var => Key Vault secret name; each secret must exist before deploy_api = true."
  default = {
    SIMIAN_DB_USER                = "db-app-user"
    "SIMIAN_DB_PASSWORD"          = "db-app-password"
    SIMIAN_ORIGIN_AUTH            = "origin-auth"
    SIMIAN_MARKER_KEY             = "marker-key"
    SIMIAN_REVIEWER_KEY           = "reviewer-key"
    SIMIAN_GOOGLE_SERVICE_ACCOUNT = "google-service-account"
    SIMIAN_GEOCODING_API_KEY      = "geocoding-api-key"
  }
}

variable "database_allowed_ips" {
  type        = map(string)
  description = "label => IPv4 of the Container Apps environment's outbound address (owner fills after the first apply)."
  default     = {}
}

variable "api_hostname" {
  type    = string
  default = null
}

variable "ingress_allowed_cidrs" {
  type        = list(string)
  description = "Cloudflare IPv4 ranges (https://www.cloudflare.com/ips-v4); the owner refreshes this list."
  default = [
    "173.245.48.0/20", "103.21.244.0/22", "103.22.200.0/22", "103.31.4.0/22", "141.101.64.0/18",
    "108.162.192.0/18", "190.93.240.0/20", "188.114.96.0/20", "197.234.240.0/22", "198.41.128.0/17",
    "162.158.0.0/15", "104.16.0.0/13", "104.24.0.0/14", "172.64.0.0/13", "131.0.72.0/22",
  ]
}

data "azurerm_user_assigned_identity" "deploy" {
  name                = "id-simian-gha-deploy-${local.env}"
  resource_group_name = "rg-simian-tfstate"
}

data "azurerm_container_registry" "shared" {
  name                = "acrsimian${var.name_suffix}"
  resource_group_name = "rg-simian-shared"
}

module "environment" {
  source                = "../../modules/environment"
  env                   = local.env
  tenant_id             = var.tenant_id
  owner_email           = var.owner_email
  owner_principal_id    = var.owner_principal_id
  deploy_principal_id   = data.azurerm_user_assigned_identity.deploy.principal_id
  registry_id           = data.azurerm_container_registry.shared.id
  registry_server       = data.azurerm_container_registry.shared.login_server
  name_suffix           = var.name_suffix
  monthly_budget_eur    = var.monthly_budget_eur
  api_replicas          = var.api_replicas
  deploy_api            = var.deploy_api
  api_image             = var.api_image
  api_env               = var.api_env
  api_key_vault_secrets = var.api_key_vault_secrets
  database_allowed_ips  = var.database_allowed_ips
  api_hostname          = var.api_hostname
  ingress_allowed_cidrs = var.ingress_allowed_cidrs
}

output "environment" {
  value = module.environment
}

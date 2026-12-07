# The one Simian environment, `prod`, on the shared Creative Sounds resources (ADR 0048, I-3).
# The seven shared resources are read as data sources and never owned: no `resource` or `import` for them
# (terraform/tests/test_layout.py enforces it). Simian owns the `simian` database, the `simian-api` app,
# the `simian-api-id` identity with its roles, the budget and, behind enable_log_analytics, Log Analytics and alerts.
# Non-secret inputs come from TF_VAR_* in GitHub (repository/environment variables) or the owner's shell;
# never from a committed .tfvars with secrets.

terraform {
  required_version = ">= 1.11.0"

  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 4.40"
    }
  }

  # State: container `simian-tfstate` (created by bootstrap) in Creative Sounds' account, blob lease locking,
  # Entra ID auth (I-4, ADR 0048).
  backend "azurerm" {
    resource_group_name  = "cs-tfstate-rg"
    storage_account_name = "creativesoundstfstate"
    container_name       = "simian-tfstate"
    key                  = "prod.tfstate"
    use_azuread_auth     = true
    use_oidc             = true
  }
}

locals {
  tags = { project = "simian", env = "prod" }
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

variable "owner_email" {
  type        = string
  description = "Where the budget warning and (when enabled) alerts go."
}

variable "monthly_budget_eur" {
  type    = number
  default = 30 # [ASSUMPTION] placeholder until the owner states the ceiling (I-8)
}

variable "budget_start_date" {
  type        = string
  description = "First day of a month, RFC 3339. Azure rejects a start in the past on create, so the owner sets it at first apply."
  default     = "2027-01-01T00:00:00Z"
}

variable "api_replicas" {
  type    = number
  default = 1
}

variable "deploy_api" {
  type        = bool
  description = "Create the app and its per-secret roles. Needs the secrets in Key Vault and an image in ACR."
  default     = false

  validation {
    condition     = !var.deploy_api || var.api_image != null
    error_message = "Set api_image (digest-pinned) before deploy_api = true."
  }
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
  description = "Env var => Key Vault secret name (simian-*); each secret must exist before deploy_api = true."
  default = {
    SIMIAN_DB_USER                = "simian-db-app-user"
    SIMIAN_DB_PASSWORD            = "simian-db-app-password"
    SIMIAN_ORIGIN_AUTH            = "simian-origin-auth"
    SIMIAN_MARKER_KEY             = "simian-marker-key"
    SIMIAN_REVIEWER_KEY           = "simian-reviewer-key"
    SIMIAN_GOOGLE_SERVICE_ACCOUNT = "simian-google-service-account"
    SIMIAN_GEOCODING_API_KEY      = "simian-geocoding-api-key"
  }

  validation {
    condition     = alltrue([for v in values(var.api_key_vault_secrets) : can(regex("^simian-[a-z0-9-]+$", v))])
    error_message = "Every Key Vault secret name must match simian-* (lowercase letters, digits, hyphens)."
  }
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

variable "enable_log_analytics" {
  type        = bool
  description = "Create Log Analytics and the alert rules. Off until the owner points cs-dev-cae's logs at the workspace (ADR 0048 decision 8)."
  default     = false
}

# --- Shared Creative Sounds resources: read only ---

data "azurerm_resource_group" "shared" {
  name = "cs-dev-rg"
}

data "azurerm_postgresql_flexible_server" "shared" {
  name                = "csdevpg"
  resource_group_name = data.azurerm_resource_group.shared.name
}

data "azurerm_container_app_environment" "shared" {
  name                = "cs-dev-cae"
  resource_group_name = data.azurerm_resource_group.shared.name
}

data "azurerm_key_vault" "shared" {
  name                = "creativesounds-dev-kv"
  resource_group_name = data.azurerm_resource_group.shared.name
}

# Generic lookup, not `azurerm_container_registry`: that data source calls listCredentials when the admin
# user is on and would write the registry's admin password into this state (I-5). Reader is enough here.
data "azurerm_resources" "acr" {
  name                = "creativesoundsacr"
  resource_group_name = "cs-acr-rg"
  type                = "Microsoft.ContainerRegistry/registries"

  lifecycle {
    postcondition {
      condition     = length(self.resources) == 1
      error_message = "Container registry creativesoundsacr not found in cs-acr-rg."
    }
  }
}

data "azurerm_virtual_network" "shared" {
  name                = "cs-dev-vnet"
  resource_group_name = data.azurerm_resource_group.shared.name
}

# --- Owned by Simian ---

# Roles in it are created by Ansible over the VPN (FR-67). No firewall rule: the server is reached through
# its private endpoint.
resource "azurerm_postgresql_flexible_server_database" "simian" {
  name      = "simian"
  server_id = data.azurerm_postgresql_flexible_server.shared.id
  charset   = "UTF8"
  collation = "en_US.utf8"

  lifecycle {
    prevent_destroy = true # prod data
  }
}

module "api" {
  source                       = "../../modules/api"
  resource_group_name          = data.azurerm_resource_group.shared.name
  location                     = data.azurerm_resource_group.shared.location
  tags                         = local.tags
  container_app_environment_id = data.azurerm_container_app_environment.shared.id
  deploy_app                   = var.deploy_api
  image                        = var.api_image
  registry_server              = "${one(data.azurerm_resources.acr.resources).name}.azurecr.io"
  registry_id                  = one(data.azurerm_resources.acr.resources).id
  key_vault_id                 = data.azurerm_key_vault.shared.id
  key_vault_uri                = data.azurerm_key_vault.shared.vault_uri
  api_replicas                 = var.api_replicas
  env = merge({
    SIMIAN_ENV           = "prod"
    SIMIAN_DB_HOST       = data.azurerm_postgresql_flexible_server.shared.fqdn # private endpoint DNS
    SIMIAN_DB_NAME       = azurerm_postgresql_flexible_server_database.simian.name
    SIMIAN_DB_SSLMODE    = "verify-full"
    SIMIAN_HTTP_PORT     = "8080"
    SIMIAN_KEY_VAULT_URI = data.azurerm_key_vault.shared.vault_uri
  }, var.api_env)
  key_vault_secrets     = var.api_key_vault_secrets
  ingress_allowed_cidrs = var.ingress_allowed_cidrs
  custom_hostname       = var.api_hostname
}

# Simian's GitHub deploy identity (created by bootstrap): it may only update this app (new revision with a new
# digest), never anything else in cs-dev-rg.
data "azurerm_user_assigned_identity" "deploy" {
  name                = "id-simian-gha-deploy-prod"
  resource_group_name = data.azurerm_resource_group.shared.name
}

resource "azurerm_role_assignment" "deploy" {
  count                = var.deploy_api ? 1 : 0
  scope                = module.api.app_id
  role_definition_name = "Contributor"
  principal_id         = data.azurerm_user_assigned_identity.deploy.principal_id
  principal_type       = "ServicePrincipal"
}

# Always on (I-8): only costs tagged project=simian count.
resource "azurerm_consumption_budget_resource_group" "simian" {
  name              = "budget-simian-prod"
  resource_group_id = data.azurerm_resource_group.shared.id
  amount            = var.monthly_budget_eur
  time_grain        = "Monthly"

  time_period {
    start_date = var.budget_start_date
  }

  filter {
    tag {
      name   = "project"
      values = ["simian"]
    }
  }

  notification {
    enabled        = true
    threshold      = 80
    operator       = "GreaterThanOrEqualTo"
    threshold_type = "Actual"
    contact_emails = [var.owner_email]
  }

  notification {
    enabled        = true
    threshold      = 100
    operator       = "GreaterThanOrEqualTo"
    threshold_type = "Forecasted"
    contact_emails = [var.owner_email]
  }

  lifecycle {
    ignore_changes = [time_period]
  }
}

module "observability" {
  count               = var.enable_log_analytics ? 1 : 0
  source              = "../../modules/observability"
  name_prefix         = "simian-prod"
  resource_group_name = data.azurerm_resource_group.shared.name
  location            = data.azurerm_resource_group.shared.location
  tags                = local.tags
  owner_email         = var.owner_email
  app_alerts_enabled  = var.deploy_api
  container_app_id    = module.api.app_id
}

output "database_name" {
  value = azurerm_postgresql_flexible_server_database.simian.name
}

output "identity_principal_id" {
  value = module.api.identity_principal_id
}

output "app_fqdn" {
  value = module.api.app_fqdn
}

output "private_network" {
  description = "The shared VNet the owner's VPN reaches (Ansible runs from inside it)."
  value       = data.azurerm_virtual_network.shared.name
}

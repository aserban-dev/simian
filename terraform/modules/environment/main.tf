# One environment = one resource group in var.location, tagged project=simian, env=<env> (ADR 0041, I-8).

variable "env" {
  type = string
  validation {
    condition     = contains(["dev", "staging", "prod"], var.env)
    error_message = "env must be dev, staging or prod."
  }
}

variable "location" {
  type    = string
  default = "westeurope" # [ASSUMPTION] ADR 0041: EU-first audience
}

variable "tenant_id" {
  type = string
}

variable "owner_email" {
  type = string
}

variable "owner_principal_id" {
  type        = string
  description = "Entra object id of the owner, who runs Ansible (Key Vault Administrator, backup blob writer)."
}

variable "deploy_principal_id" {
  type        = string
  description = "GitHub Actions deploy identity for this environment (from terraform/bootstrap)."
}

variable "registry_id" {
  type = string
}

variable "registry_server" {
  type = string
}

variable "monthly_budget_eur" {
  type = number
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
  type    = map(string)
  default = {}
}

variable "api_key_vault_secrets" {
  type = map(string)
}

variable "ingress_allowed_cidrs" {
  type = list(string)
}

variable "database_allowed_ips" {
  type    = map(string)
  default = {}
}

variable "api_hostname" {
  type    = string
  default = null
}

variable "name_suffix" {
  type        = string
  description = "Short suffix that makes the globally unique names (Key Vault, storage) unique."
}

locals {
  prefix = "simian-${var.env}"
  tags   = { project = "simian", env = var.env }
}

resource "azurerm_resource_group" "this" {
  name     = "rg-${local.prefix}"
  location = var.location
  tags     = local.tags
}

module "observability" {
  source              = "../observability"
  name_prefix         = local.prefix
  resource_group_name = azurerm_resource_group.this.name
  resource_group_id   = azurerm_resource_group.this.id
  location            = var.location
  tags                = local.tags
  owner_email         = var.owner_email
  monthly_budget_eur  = var.monthly_budget_eur
  container_app_id    = module.api.app_id
}

module "keyvault" {
  source                       = "../keyvault"
  name                         = "kv-simian-${var.env}-${var.name_suffix}"
  resource_group_name          = azurerm_resource_group.this.name
  location                     = var.location
  tenant_id                    = var.tenant_id
  tags                         = local.tags
  secret_reader_principal_ids  = { api = module.api.identity_principal_id }
  secret_officer_principal_ids = { owner = var.owner_principal_id }
  purge_protection_enabled     = var.env == "prod"
}

module "database" {
  source                      = "../database"
  name                        = "psql-${local.prefix}-${var.name_suffix}"
  resource_group_name         = azurerm_resource_group.this.name
  location                    = var.location
  tags                        = local.tags
  allowed_ips                 = var.database_allowed_ips
  backup_storage_account_name = "stsimian${var.env}bk${var.name_suffix}"
}

resource "azurerm_role_assignment" "owner_backups" {
  scope                = module.database.backup_storage_account_id
  role_definition_name = "Storage Blob Data Contributor"
  principal_id         = var.owner_principal_id
}

module "api" {
  source                     = "../api"
  name_prefix                = local.prefix
  resource_group_name        = azurerm_resource_group.this.name
  location                   = var.location
  tags                       = local.tags
  log_analytics_workspace_id = module.observability.workspace_id
  deploy_app                 = var.deploy_api
  image                      = var.api_image
  registry_server            = var.registry_server
  registry_id                = var.registry_id
  key_vault_id               = module.keyvault.id
  key_vault_uri              = module.keyvault.uri
  api_replicas               = var.api_replicas
  ingress_allowed_cidrs      = var.ingress_allowed_cidrs
  custom_hostname            = var.api_hostname
  key_vault_secrets          = var.api_key_vault_secrets
  env = merge({
    SIMIAN_ENV           = var.env
    SIMIAN_DB_HOST       = module.database.fqdn
    SIMIAN_DB_NAME       = module.database.database_name
    SIMIAN_DB_SSLMODE    = "verify-full"
    SIMIAN_HTTP_PORT     = "8080"
    SIMIAN_KEY_VAULT_URI = module.keyvault.uri
  }, var.api_env)
}

# The GitHub deploy identity may only update this app (new revision with a new digest).
resource "azurerm_role_assignment" "deploy" {
  count                = var.deploy_api ? 1 : 0
  scope                = module.api.app_id
  role_definition_name = "Contributor"
  principal_id         = var.deploy_principal_id
  principal_type       = "ServicePrincipal"
}

output "resource_group_name" {
  value = azurerm_resource_group.this.name
}

output "key_vault_name" {
  value = module.keyvault.name
}

output "database_server_name" {
  value = module.database.name
}

output "database_fqdn" {
  value = module.database.fqdn
}

output "backup_storage_account_name" {
  value = module.database.backup_storage_account_name
}

output "container_app_environment_static_ip" {
  value = module.api.environment_static_ip
}

output "api_fqdn" {
  value = module.api.app_fqdn
}

output "alert_events" {
  value = module.observability.alert_events
}

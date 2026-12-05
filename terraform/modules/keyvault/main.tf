# Key Vault in RBAC mode (ADR 0041, S-10). Terraform creates no secret values: Ansible writes them
# (db_rotate_passwords.yml, kv_rotate_secrets.yml), so no secret ever reaches Terraform state.

variable "name" {
  type = string
}

variable "resource_group_name" {
  type = string
}

variable "location" {
  type = string
}

variable "tenant_id" {
  type = string
}

variable "tags" {
  type = map(string)
}

variable "secret_reader_principal_ids" {
  type        = map(string)
  description = "Principals that read secrets (the API's user-assigned identity), keyed by a static label."
  default     = {}
}

variable "secret_officer_principal_ids" {
  type        = map(string)
  description = "Principals that write and rotate secrets (the owner running Ansible), keyed by a static label."
  default     = {}
}

variable "purge_protection_enabled" {
  type    = bool
  default = true
}

resource "azurerm_key_vault" "this" {
  name                          = var.name
  resource_group_name           = var.resource_group_name
  location                      = var.location
  tenant_id                     = var.tenant_id
  sku_name                      = "standard"
  rbac_authorization_enabled    = true
  purge_protection_enabled      = var.purge_protection_enabled
  soft_delete_retention_days    = 30
  public_network_access_enabled = true # Container Apps (no VNet) and the owner's Ansible reach it; RBAC guards it
  tags                          = var.tags
}

resource "azurerm_role_assignment" "secret_reader" {
  for_each             = var.secret_reader_principal_ids
  scope                = azurerm_key_vault.this.id
  role_definition_name = "Key Vault Secrets User"
  principal_id         = each.value
  principal_type       = "ServicePrincipal"
}

resource "azurerm_role_assignment" "secret_officer" {
  for_each             = var.secret_officer_principal_ids
  scope                = azurerm_key_vault.this.id
  role_definition_name = "Key Vault Administrator"
  principal_id         = each.value
}

output "id" {
  value = azurerm_key_vault.this.id
}

output "name" {
  value = azurerm_key_vault.this.name
}

output "uri" {
  value = azurerm_key_vault.this.vault_uri
}

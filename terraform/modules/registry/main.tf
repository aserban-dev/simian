# ACR Basic, shared by every environment (ADR 0041, draft ADR 0047).
# Admin user off: GitHub Actions pushes with OIDC (AcrPush), apps pull with a managed identity (AcrPull).

variable "name" {
  type        = string
  description = "Registry name (globally unique, alphanumeric)."
}

variable "resource_group_name" {
  type = string
}

variable "location" {
  type = string
}

variable "tags" {
  type = map(string)
}

variable "push_principal_ids" {
  type        = map(string)
  description = "Principals allowed to push images (the GitHub build identity), keyed by a static label."
  default     = {}
}

resource "azurerm_container_registry" "this" {
  name                          = var.name
  resource_group_name           = var.resource_group_name
  location                      = var.location
  sku                           = "Basic"
  admin_enabled                 = false
  public_network_access_enabled = true # Basic has no private endpoints; access is RBAC only
  tags                          = var.tags
}

resource "azurerm_role_assignment" "push" {
  for_each             = var.push_principal_ids
  scope                = azurerm_container_registry.this.id
  role_definition_name = "AcrPush"
  principal_id         = each.value
  principal_type       = "ServicePrincipal"
}

output "id" {
  value = azurerm_container_registry.this.id
}

output "login_server" {
  value = azurerm_container_registry.this.login_server
}

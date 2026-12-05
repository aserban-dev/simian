# PostgreSQL Flexible Server 17, Burstable B1ms, TLS required, 7-day PITR, public endpoint behind a
# firewall allowlist (ADR 0041 option A). Plus the storage for Ansible pg_dump backups (30-day retention).
#
# The admin password is a write-only value from an ephemeral random_password: it is never stored in
# state, plan or Key Vault by Terraform. The owner's first Ansible run (db_rotate_passwords.yml) resets it
# and stores it in Key Vault (S-10).

variable "name" {
  type = string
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

variable "database_name" {
  type    = string
  default = "simian"
}

variable "allowed_ips" {
  type        = map(string)
  description = "Firewall allowlist, label => IPv4 (the Container Apps environment's outbound IP). The owner's IP is added and removed by Ansible during a playbook run."
  default     = {}
}

variable "backup_storage_account_name" {
  type = string
}

variable "backup_retention_days" {
  type    = number
  default = 30
}

ephemeral "random_password" "admin" {
  length  = 40
  special = false
}

resource "azurerm_postgresql_flexible_server" "this" {
  name                              = var.name
  resource_group_name               = var.resource_group_name
  location                          = var.location
  version                           = "17"
  sku_name                          = "B_Standard_B1ms"
  storage_mb                        = 32768
  backup_retention_days             = 7
  geo_redundant_backup_enabled      = false
  public_network_access_enabled     = true
  administrator_login               = "simian_admin"
  administrator_password_wo         = ephemeral.random_password.admin.result
  administrator_password_wo_version = 1 # bump only to reset the admin password from Terraform
  tags                              = var.tags

  lifecycle {
    ignore_changes = [zone] # Azure picks the zone; moving it is not a Terraform change
  }
}

resource "azurerm_postgresql_flexible_server_configuration" "require_tls" {
  name      = "require_secure_transport"
  server_id = azurerm_postgresql_flexible_server.this.id
  value     = "on"
}

resource "azurerm_postgresql_flexible_server_configuration" "min_tls" {
  name      = "ssl_min_protocol_version"
  server_id = azurerm_postgresql_flexible_server.this.id
  value     = "TLSv1.2"
}

resource "azurerm_postgresql_flexible_server_database" "app" {
  name      = var.database_name
  server_id = azurerm_postgresql_flexible_server.this.id
  charset   = "UTF8"
  collation = "en_US.utf8"
}

resource "azurerm_postgresql_flexible_server_firewall_rule" "allowed" {
  for_each         = var.allowed_ips
  name             = each.key
  server_id        = azurerm_postgresql_flexible_server.this.id
  start_ip_address = each.value
  end_ip_address   = each.value
}

# Backups written by ansible/playbooks/db_backup.yml.
resource "azurerm_storage_account" "backups" {
  name                            = var.backup_storage_account_name
  resource_group_name             = var.resource_group_name
  location                        = var.location
  account_tier                    = "Standard"
  account_replication_type        = "LRS"
  min_tls_version                 = "TLS1_2"
  https_traffic_only_enabled      = true
  allow_nested_items_to_be_public = false
  shared_access_key_enabled       = false # Entra ID (RBAC) only
  tags                            = var.tags
}

resource "azurerm_storage_container" "backups" {
  name                  = "pg-backups"
  storage_account_id    = azurerm_storage_account.backups.id
  container_access_type = "private"
}

resource "azurerm_storage_management_policy" "backups" {
  storage_account_id = azurerm_storage_account.backups.id

  rule {
    name    = "expire-pg-backups"
    enabled = true
    filters {
      prefix_match = ["pg-backups/"]
      blob_types   = ["blockBlob"]
    }
    actions {
      base_blob {
        delete_after_days_since_creation_greater_than = var.backup_retention_days
      }
    }
  }
}

output "id" {
  value = azurerm_postgresql_flexible_server.this.id
}

output "name" {
  value = azurerm_postgresql_flexible_server.this.name
}

output "fqdn" {
  value = azurerm_postgresql_flexible_server.this.fqdn
}

output "database_name" {
  value = azurerm_postgresql_flexible_server_database.app.name
}

output "backup_storage_account_id" {
  value = azurerm_storage_account.backups.id
}

output "backup_storage_account_name" {
  value = azurerm_storage_account.backups.name
}

# Container Apps environment (consumption) and the `simian-api` app (ADR 0041, AD-17, I-3, I-6).
# - Replicas: min = max = var.api_replicas (FR-66.AC-2).
# - Image: always pinned by digest (never a tag, never `latest`). Deploys from GitHub Actions change the
#   image, so Terraform ignores it after creation.
# - Ingress: HTTPS only (allow_insecure_connections = false), port 8080, allowed only from Cloudflare ranges (ADR 0039).
# - Secrets: Key Vault references read by the app's user-assigned identity; no value passes through Terraform.

variable "name_prefix" {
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

variable "log_analytics_workspace_id" {
  type = string
}

variable "deploy_app" {
  type        = bool
  description = "Create the container app. False until Key Vault holds the app's secrets and an image is in ACR (see terraform/CLAUDE.md, bootstrap order)."
  default     = false
}

variable "image" {
  type        = string
  description = "Image reference pinned by digest: <registry>/simian-api@sha256:<64 hex>."
  default     = null

  validation {
    condition     = var.image == null || can(regex("^[a-z0-9.-]+/simian-api@sha256:[0-9a-f]{64}$", var.image))
    error_message = "image must be pinned by digest (<registry>/simian-api@sha256:<digest>), never by tag."
  }
}

variable "registry_server" {
  type = string
}

variable "registry_id" {
  type = string
}

variable "key_vault_id" {
  type = string
}

variable "key_vault_uri" {
  type = string
}

variable "api_replicas" {
  type    = number
  default = 1

  validation {
    condition     = var.api_replicas >= 1 && var.api_replicas <= 10
    error_message = "api_replicas must be between 1 and 10."
  }
}

variable "env" {
  type        = map(string)
  description = "Plain (non-secret) SIMIAN_* environment variables."
  default     = {}
}

variable "key_vault_secrets" {
  type        = map(string)
  description = "Environment variable => Key Vault secret name. Values are read by the managed identity at revision start."
  default     = {}
}

variable "ingress_allowed_cidrs" {
  type        = list(string)
  description = "Only these source ranges reach the ingress (Cloudflare's published IPv4 ranges, ADR 0039)."
}

variable "custom_hostname" {
  type        = string
  description = "API hostname (for example api.dev.example.com); null until the edge (Cloudflare) is approved and wired."
  default     = null
}

resource "azurerm_user_assigned_identity" "api" {
  name                = "id-${var.name_prefix}-api"
  resource_group_name = var.resource_group_name
  location            = var.location
  tags                = var.tags
}

resource "azurerm_role_assignment" "acr_pull" {
  scope                = var.registry_id
  role_definition_name = "AcrPull"
  principal_id         = azurerm_user_assigned_identity.api.principal_id
  principal_type       = "ServicePrincipal"
}

resource "azurerm_container_app_environment" "this" {
  name                       = "cae-${var.name_prefix}"
  resource_group_name        = var.resource_group_name
  location                   = var.location
  log_analytics_workspace_id = var.log_analytics_workspace_id
  tags                       = var.tags
}

resource "azurerm_container_app" "api" {
  count                        = var.deploy_app ? 1 : 0
  name                         = "simian-api"
  resource_group_name          = var.resource_group_name
  container_app_environment_id = azurerm_container_app_environment.this.id
  revision_mode                = "Single"
  tags                         = var.tags

  identity {
    type         = "UserAssigned"
    identity_ids = [azurerm_user_assigned_identity.api.id]
  }

  registry {
    server   = var.registry_server
    identity = azurerm_user_assigned_identity.api.id
  }

  dynamic "secret" {
    for_each = var.key_vault_secrets
    content {
      name                = replace(lower(secret.value), "_", "-")
      key_vault_secret_id = "${var.key_vault_uri}secrets/${secret.value}"
      identity            = azurerm_user_assigned_identity.api.id
    }
  }

  ingress {
    external_enabled           = true
    target_port                = 8080
    transport                  = "http"
    allow_insecure_connections = false

    traffic_weight {
      latest_revision = true
      percentage      = 100
    }

    dynamic "ip_security_restriction" {
      for_each = var.ingress_allowed_cidrs
      content {
        name             = "cloudflare-${ip_security_restriction.key}"
        action           = "Allow"
        ip_address_range = ip_security_restriction.value
      }
    }
  }

  template {
    min_replicas = var.api_replicas
    max_replicas = var.api_replicas

    container {
      name   = "simian-api"
      image  = var.image
      cpu    = 0.5
      memory = "1Gi"

      dynamic "env" {
        for_each = var.env
        content {
          name  = env.key
          value = env.value
        }
      }

      dynamic "env" {
        for_each = var.key_vault_secrets
        content {
          name        = env.key
          secret_name = replace(lower(env.value), "_", "-")
        }
      }

      liveness_probe {
        transport        = "HTTP"
        port             = 8080
        path             = "/healthz"
        interval_seconds = 10
      }

      readiness_probe {
        transport        = "HTTP"
        port             = 8080
        path             = "/readyz"
        interval_seconds = 10
      }

      startup_probe {
        transport               = "HTTP"
        port                    = 8080
        path                    = "/healthz"
        interval_seconds        = 5
        failure_count_threshold = 30 # migrations run at startup (spine, Migrations)
      }
    }
  }

  lifecycle {
    # GitHub Actions deploys new digests (I-7); Ansible creates new revisions on secret rotation.
    ignore_changes = [template[0].container[0].image, template[0].revision_suffix]

    precondition {
      condition     = var.image != null
      error_message = "Set api_image (digest-pinned) before deploy_api = true."
    }
  }

  depends_on = [azurerm_role_assignment.acr_pull]
}

resource "azurerm_container_app_custom_domain" "api" {
  count            = var.deploy_app && var.custom_hostname != null ? 1 : 0
  name             = var.custom_hostname
  container_app_id = azurerm_container_app.api[0].id

  lifecycle {
    # The certificate is uploaded and bound by ansible/playbooks/tls_rotate.yml (FR-67.AC-4).
    ignore_changes = [certificate_binding_type, container_app_environment_certificate_id]
  }
}

output "identity_principal_id" {
  value = azurerm_user_assigned_identity.api.principal_id
}

output "identity_id" {
  value = azurerm_user_assigned_identity.api.id
}

output "environment_id" {
  value = azurerm_container_app_environment.this.id
}

output "environment_static_ip" {
  value = azurerm_container_app_environment.this.static_ip_address
}

output "app_id" {
  value = var.deploy_app ? azurerm_container_app.api[0].id : null
}

output "app_fqdn" {
  value = var.deploy_app ? azurerm_container_app.api[0].ingress[0].fqdn : null
}

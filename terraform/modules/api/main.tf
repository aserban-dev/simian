# The `simian-api` app in the shared Container Apps environment `cs-dev-cae` (ADR 0048, AD-17, I-3, I-6).
# The environment, registry and Key Vault belong to Creative Sounds and are only passed in by id.
# - Replicas: min = max = var.api_replicas (FR-66.AC-2).
# - Image: always pinned by digest (never a tag, never `latest`). Deploys from GitHub Actions change the
#   image, so Terraform ignores it after creation.
# - Ingress: HTTPS only (allow_insecure_connections = false), port 8080, allowed only from Cloudflare ranges (ADR 0039).
# - Secrets: Key Vault references read by the app's user-assigned identity `simian-api-id`, which holds
#   `Key Vault Secrets User` on each `simian-*` secret only, never on the vault; no value passes through Terraform.

variable "resource_group_name" {
  type = string
}

variable "location" {
  type = string
}

variable "tags" {
  type = map(string)
}

variable "container_app_environment_id" {
  type        = string
  description = "The shared Container Apps environment (read as a data source by the root)."
}

variable "deploy_app" {
  type        = bool
  description = "Create the container app and the per-secret role assignments. False until Key Vault holds the app's secrets (written by Ansible) and an image is in ACR (see terraform/CLAUDE.md, bootstrap order)."
  default     = false
}

variable "image" {
  type        = string
  description = "Image reference pinned by digest: <registry>/simian/api@sha256:<64 hex>."
  default     = null

  validation {
    condition     = var.image == null || can(regex("^[a-z0-9.-]+/simian/api@sha256:[0-9a-f]{64}$", var.image))
    error_message = "image must be pinned by digest (<registry>/simian/api@sha256:<digest>), never by tag."
  }
}

variable "registry_server" {
  type = string
}

variable "registry_id" {
  type = string
}

variable "key_vault_id" {
  type        = string
  description = "Id of the shared vault; used only to build per-secret scopes."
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
  description = "Environment variable => Key Vault secret name (simian-*). Values are read by the managed identity at revision start."
  default     = {}

  validation {
    condition     = alltrue([for v in values(var.key_vault_secrets) : can(regex("^simian-[a-z0-9-]+$", v))])
    error_message = "Every Key Vault secret name must match simian-* (lowercase letters, digits, hyphens)."
  }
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
  name                = "simian-api-id"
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

# Scoped to each secret, not the vault (ADR 0048 decision 3). Created with the app because a secret-scoped
# assignment needs the secret to exist, and Ansible writes the values first.
resource "azurerm_role_assignment" "secret_reader" {
  for_each             = var.deploy_app ? toset(values(var.key_vault_secrets)) : toset([])
  scope                = "${var.key_vault_id}/secrets/${each.value}"
  role_definition_name = "Key Vault Secrets User"
  principal_id         = azurerm_user_assigned_identity.api.principal_id
  principal_type       = "ServicePrincipal"
}

resource "azurerm_container_app" "api" {
  count                        = var.deploy_app ? 1 : 0
  name                         = "simian-api"
  resource_group_name          = var.resource_group_name
  container_app_environment_id = var.container_app_environment_id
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

  depends_on = [azurerm_role_assignment.acr_pull, azurerm_role_assignment.secret_reader]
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

output "app_id" {
  value = var.deploy_app ? azurerm_container_app.api[0].id : null
}

output "app_fqdn" {
  value = var.deploy_app ? azurerm_container_app.api[0].ingress[0].fqdn : null
}

output "secret_reader_secrets" {
  description = "Secrets for which the identity holds Key Vault Secrets User."
  value       = sort(keys(azurerm_role_assignment.secret_reader))
}

output "app_created" {
  value = length(azurerm_container_app.api) == 1
}

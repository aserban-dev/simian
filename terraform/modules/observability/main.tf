# Log Analytics (30 days), owner mail action group and the closed list of alert rules (ADR 0048, I-10).
# The root creates this module only when enable_log_analytics = true (default false); the cost budget lives in the root. The alert events are listed in alert-events.json; the backend's `alerts` module
# test compares its event enum with that file, so the two cannot drift (ADR 0048, SEC-10).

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

variable "owner_email" {
  type        = string
  description = "Where alerts and the budget warning go."
}

variable "app_alerts_enabled" {
  type        = bool
  description = "True when the API container app is deployed; only then are the event and app alert rules created."
  default     = false
}

variable "container_app_id" {
  type        = string
  description = "The API container app id; read only when app_alerts_enabled."
  default     = null
}

variable "container_app_name" {
  type    = string
  default = "simian-api"
}

locals {
  # Closed list (ADR 0048), read from alert-events.json so Terraform and the backend test share one source.
  alert_events = toset(jsondecode(file("${path.module}/alert-events.json")).events)

  event_queries = {
    for e in local.alert_events : e => <<-KQL
      ContainerAppConsoleLogs_CL
      | where ContainerAppName_s == "${var.container_app_name}"
      | extend entry = parse_json(Log_s)
      | where tostring(entry.event) == "${e}"
    KQL
  }

  app_alerts = var.app_alerts_enabled ? { api = var.container_app_id } : {}
}

resource "azurerm_log_analytics_workspace" "this" {
  name                = "log-${var.name_prefix}"
  resource_group_name = var.resource_group_name
  location            = var.location
  sku                 = "PerGB2018"
  retention_in_days   = 30
  tags                = var.tags
}

resource "azurerm_monitor_action_group" "owner" {
  name                = "ag-${var.name_prefix}-owner"
  resource_group_name = var.resource_group_name
  short_name          = "simianowner"
  tags                = var.tags

  email_receiver {
    name                    = "owner"
    email_address           = var.owner_email
    use_common_alert_schema = true
  }
}

# One rule per alert event logged by the backend `alerts` module.
resource "azurerm_monitor_scheduled_query_rules_alert_v2" "event" {
  for_each             = var.app_alerts_enabled ? local.alert_events : toset([])
  name                 = "alert-${var.name_prefix}-${replace(each.key, "_", "-")}"
  resource_group_name  = var.resource_group_name
  location             = var.location
  scopes               = [azurerm_log_analytics_workspace.this.id]
  severity             = 1
  evaluation_frequency = "PT15M"
  window_duration      = "PT15M"
  description          = "simian-api logged ${each.key} (ADR 0048)."
  tags                 = var.tags

  criteria {
    query                   = local.event_queries[each.key]
    time_aggregation_method = "Count"
    operator                = "GreaterThan"
    threshold               = 0
    failing_periods {
      minimum_failing_periods_to_trigger_alert = 1
      number_of_evaluation_periods             = 1
    }
  }

  action {
    action_groups = [azurerm_monitor_action_group.owner.id]
  }
}

resource "azurerm_monitor_scheduled_query_rules_alert_v2" "readiness" {
  for_each             = local.app_alerts
  name                 = "alert-${var.name_prefix}-readiness-failures"
  resource_group_name  = var.resource_group_name
  location             = var.location
  scopes               = [azurerm_log_analytics_workspace.this.id]
  severity             = 2
  evaluation_frequency = "PT5M"
  window_duration      = "PT15M"
  description          = "Readiness probe (/readyz) failures on simian-api."
  tags                 = var.tags

  criteria {
    query                   = <<-KQL
      ContainerAppSystemLogs_CL
      | where ContainerAppName_s == "${var.container_app_name}"
      | where Log_s has "Readiness probe failed"
    KQL
    time_aggregation_method = "Count"
    operator                = "GreaterThan"
    threshold               = 2
    failing_periods {
      minimum_failing_periods_to_trigger_alert = 1
      number_of_evaluation_periods             = 1
    }
  }

  action {
    action_groups = [azurerm_monitor_action_group.owner.id]
  }
}

resource "azurerm_monitor_metric_alert" "http_5xx" {
  for_each            = local.app_alerts
  name                = "alert-${var.name_prefix}-5xx-rate"
  resource_group_name = var.resource_group_name
  scopes              = [each.value]
  severity            = 2
  frequency           = "PT5M"
  window_size         = "PT15M"
  description         = "More than 10 HTTP 5xx responses in 15 minutes."
  tags                = var.tags

  criteria {
    metric_namespace = "Microsoft.App/containerApps"
    metric_name      = "Requests"
    aggregation      = "Total"
    operator         = "GreaterThan"
    threshold        = 10
    dimension {
      name     = "statusCodeCategory"
      operator = "Include"
      values   = ["5xx"]
    }
  }

  action {
    action_group_id = azurerm_monitor_action_group.owner.id
  }
}

resource "azurerm_monitor_metric_alert" "restarts" {
  for_each            = local.app_alerts
  name                = "alert-${var.name_prefix}-restarts"
  resource_group_name = var.resource_group_name
  scopes              = [each.value]
  severity            = 2
  frequency           = "PT5M"
  window_size         = "PT15M"
  description         = "simian-api replica restarted."
  tags                = var.tags

  criteria {
    metric_namespace = "Microsoft.App/containerApps"
    metric_name      = "RestartCount"
    aggregation      = "Maximum"
    operator         = "GreaterThan"
    threshold        = 0
  }

  action {
    action_group_id = azurerm_monitor_action_group.owner.id
  }
}

output "workspace_id" {
  value = azurerm_log_analytics_workspace.this.id
}

output "alert_events" {
  value = sort(tolist(local.alert_events))
}

output "event_rule_names" {
  value = sort([for r in azurerm_monitor_scheduled_query_rules_alert_v2.event : r.name])
}

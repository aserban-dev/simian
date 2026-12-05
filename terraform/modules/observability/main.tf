# Log Analytics (30 days), owner mail action group, the closed list of alert rules and the cost budget
# (ADR 0041, I-8, I-10). The alert events are listed in alert-events.json; the backend's `alerts` module
# test compares its event enum with that file, so the two cannot drift (ADR 0041, SEC-10).

variable "name_prefix" {
  type = string
}

variable "resource_group_name" {
  type = string
}

variable "resource_group_id" {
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

variable "container_app_id" {
  type        = string
  description = "The API container app; null while the app is not deployed (no app alerts then)."
  default     = null
}

variable "container_app_name" {
  type    = string
  default = "simian-api"
}

variable "monthly_budget_eur" {
  type        = number
  description = "The owner's monthly cost ceiling for this environment (I-8)."
}

variable "budget_start_date" {
  type        = string
  description = "First day of a month, RFC 3339. Azure rejects a start in the past on create, so the owner sets it at first apply."
  default     = "2027-01-01T00:00:00Z"
}

locals {
  # Closed list (ADR 0041), read from alert-events.json so Terraform and the backend test share one source.
  alert_events = toset(jsondecode(file("${path.module}/alert-events.json")).events)

  event_queries = {
    for e in local.alert_events : e => <<-KQL
      ContainerAppConsoleLogs_CL
      | where ContainerAppName_s == "${var.container_app_name}"
      | extend entry = parse_json(Log_s)
      | where tostring(entry.event) == "${e}"
    KQL
  }

  app_alerts = var.container_app_id == null ? {} : { api = var.container_app_id }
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
  for_each             = var.container_app_id == null ? toset([]) : local.alert_events
  name                 = "alert-${var.name_prefix}-${replace(each.key, "_", "-")}"
  resource_group_name  = var.resource_group_name
  location             = var.location
  scopes               = [azurerm_log_analytics_workspace.this.id]
  severity             = 1
  evaluation_frequency = "PT15M"
  window_duration      = "PT15M"
  description          = "simian-api logged ${each.key} (ADR 0041)."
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

resource "azurerm_consumption_budget_resource_group" "this" {
  name              = "budget-${var.name_prefix}"
  resource_group_id = var.resource_group_id
  amount            = var.monthly_budget_eur
  time_grain        = "Monthly"

  time_period {
    start_date = var.budget_start_date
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

output "workspace_id" {
  value = azurerm_log_analytics_workspace.this.id
}

output "alert_events" {
  value = sort(tolist(local.alert_events))
}

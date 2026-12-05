#!/usr/bin/env bash
# Signs the Azure CLI in with the job's GitHub OIDC token (I-5); no stored credential.
# Needs `permissions: id-token: write`, CLIENT_ID, TENANT_ID and ARM_SUBSCRIPTION_ID.
set -euo pipefail
: "${CLIENT_ID:?}" "${TENANT_ID:?}" "${ARM_SUBSCRIPTION_ID:?}"
token=$(curl -fsSL -H "Authorization: bearer ${ACTIONS_ID_TOKEN_REQUEST_TOKEN}" \
  "${ACTIONS_ID_TOKEN_REQUEST_URL}&audience=api://AzureADTokenExchange" | jq -r .value)
echo "::add-mask::$token"
az login --service-principal -u "$CLIENT_ID" -t "$TENANT_ID" --federated-token "$token" --allow-no-subscriptions --output none
az account set --subscription "$ARM_SUBSCRIPTION_ID"

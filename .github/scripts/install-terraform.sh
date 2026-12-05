#!/usr/bin/env bash
# Installs Terraform $TERRAFORM_VERSION after checking SHA256SUMS against HashiCorp's signing key
# ($HASHICORP_GPG_FINGERPRINT) and the zip against SHA256SUMS. Used by the terraform workflow.
set -euo pipefail
: "${TERRAFORM_VERSION:?}" "${HASHICORP_GPG_FINGERPRINT:?}"
dir="${RUNNER_TEMP:-/tmp}/terraform"
mkdir -p "$dir"
cd "$dir"
base="https://releases.hashicorp.com/terraform/${TERRAFORM_VERSION}"
zip="terraform_${TERRAFORM_VERSION}_linux_amd64.zip"
for f in "$zip" "terraform_${TERRAFORM_VERSION}_SHA256SUMS" "terraform_${TERRAFORM_VERSION}_SHA256SUMS.sig"; do
  curl -fsSL --retry 3 -o "$f" "$base/$f"
done
export GNUPGHOME="$dir/gnupg"
mkdir -p -m 700 "$GNUPGHOME"
gpg --batch --keyserver hkps://keys.openpgp.org --recv-keys "$HASHICORP_GPG_FINGERPRINT"
gpg --batch --verify "terraform_${TERRAFORM_VERSION}_SHA256SUMS.sig" "terraform_${TERRAFORM_VERSION}_SHA256SUMS"
grep " ${zip}\$" "terraform_${TERRAFORM_VERSION}_SHA256SUMS" | sha256sum -c -
unzip -o -q "$zip" terraform
sudo install -m 0755 terraform /usr/local/bin/terraform
terraform version

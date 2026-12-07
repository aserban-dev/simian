"""Layout checks for terraform/ (ADR 0048): shared Creative Sounds resources are read, never owned.

Stdlib only. Run from the repo root:
    python3 -m unittest discover -s terraform/tests -t terraform -v
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Shared resource name -> data source type that reads it. The state account and the registry use the generic
# azurerm_resources lookup: their typed data sources list keys / admin credentials into state (I-5).
SHARED = {
    "cs-dev-rg": "azurerm_resource_group",
    "csdevpg": "azurerm_postgresql_flexible_server",
    "cs-dev-cae": "azurerm_container_app_environment",
    "creativesounds-dev-kv": "azurerm_key_vault",
    "creativesoundsacr": "azurerm_resources",
    "cs-dev-vnet": "azurerm_virtual_network",
    "creativesoundstfstate": "azurerm_resources",
}

# Every top-level block: a block ends at the first column-0 "}" after its header (CR-3), so a trailing
# module/variable/output/locals block is never folded into the block before it.
BLOCK = re.compile(r'^(resource|data|import|module|variable|output|locals|provider|terraform|moved|removed|check)\b'
                   r'\s*((?:"[^"]+"\s*)*)\{', re.M)
BLOCK_END = re.compile(r"^\}", re.M)


def tf_files():
    return sorted(p for p in ROOT.rglob("*.tf") if ".terraform" not in p.parts)


def blocks(text):
    """Yield (kind, header, body) for each top-level block; header is the quoted labels, or "{" if none."""
    for m in BLOCK.finditer(text):
        close = BLOCK_END.search(text, m.end())
        end = close.end() if close else len(text)
        yield m.group(1), (m.group(2).strip() or "{"), text[m.start():end]


def name_in(body, name):
    return re.search(r'"' + re.escape(name) + r'"', body) is not None


def shared_violations(text):
    """(kind, header, shared name) for each block that names a shared resource, other than a data source
    or the terraform block (whose backend must name the state account, AC-4)."""
    return [
        (kind, header, name)
        for kind, header, body in blocks(text)
        if kind not in ("data", "terraform")
        for name in SHARED
        if name_in(body, name)
    ]


def resource_types(text):
    return {h.split('"')[1] for k, h, _ in blocks(text) if k == "resource"}


TAGGABLE = {
    "azurerm_user_assigned_identity",
    "azurerm_container_app",
    "azurerm_log_analytics_workspace",
    "azurerm_monitor_action_group",
    "azurerm_monitor_scheduled_query_rules_alert_v2",
    "azurerm_monitor_metric_alert",
}
OBSERVABILITY_TYPES = {
    "azurerm_log_analytics_workspace",
    "azurerm_monitor_action_group",
    "azurerm_monitor_scheduled_query_rules_alert_v2",
    "azurerm_monitor_metric_alert",
}


class Layout(unittest.TestCase):
    def test_ac1_roots_are_bootstrap_and_prod(self):
        roots = {p.parent.relative_to(ROOT).as_posix() for p in ROOT.glob("*/main.tf")}
        roots |= {p.parent.relative_to(ROOT).as_posix() for p in ROOT.glob("envs/*/main.tf")}
        self.assertEqual(roots, {"bootstrap", "envs/prod"})
        self.assertEqual({p.name for p in (ROOT / "envs").iterdir() if p.is_dir() and not p.name.startswith(".")}, {"prod"})

    def test_ac1_superseded_roots_and_modules_removed(self):
        for gone in ("envs/dev", "envs/staging", "envs/shared", "modules/registry",
                     "modules/environment", "modules/keyvault", "modules/database"):
            self.assertFalse((ROOT / gone).exists(), gone)
        self.assertEqual(
            {p.name for p in (ROOT / "modules").iterdir() if p.is_dir() and not p.name.startswith(".")},
            {"api", "observability"},
        )

    def test_ac2_shared_names_only_in_data_blocks(self):
        for f in tf_files():
            self.assertEqual(shared_violations(f.read_text()), [], str(f.relative_to(ROOT)))

    def test_ac2_check_fails_when_shared_resource_is_managed(self):
        # The check itself must catch a managed shared resource and an import of one.
        for name, dtype in SHARED.items():
            managed = f'resource "{dtype}" "x" {{\n  name = "{name}"\n}}\n'
            self.assertEqual(len(shared_violations(managed)), 1, name)
            imported = f'import {{\n  to = {dtype}.x\n  id = "{name}"\n}}\n'
            self.assertEqual(len(shared_violations(imported)), 1, name)
            read = f'data "{dtype}" "x" {{\n  name = "{name}"\n}}\n'
            self.assertEqual(shared_violations(read), [], name)
            # CR-3: a module or output after a data block is its own block, not part of the data block.
            for tail in (f'module "m" {{\n  source = "./m"\n  name   = "{name}"\n}}\n',
                         f'output "o" {{\n  value = "{name}"\n}}\n'):
                self.assertEqual(len(shared_violations(read + tail)), 1, f"{name}: {tail.split()[0]}")

    def test_ac3_tags_check_fails_for_untagged_resource_before_tagged_block(self):
        # CR-3: tags in a following output/module must not satisfy an untagged resource.
        text = ('resource "azurerm_user_assigned_identity" "x" {\n  name = "x"\n}\n'
                'output "o" {\n  value = {\n    tags = 1\n  }\n}\n')
        body = next(b for k, h, b in blocks(text) if k == "resource")
        self.assertNotRegex(body, r"\n\s*tags\s*=")

    def test_ac2_each_shared_resource_is_a_data_source(self):
        found = set()
        for f in tf_files():
            for kind, header, body in blocks(f.read_text()):
                if kind != "data":
                    continue
                dtype = header.split('"')[1]
                for name, want in SHARED.items():
                    if dtype == want and name_in(body, name):
                        found.add(name)
        self.assertEqual(found, set(SHARED))

    def test_ac4_no_credential_listing_data_sources(self):
        # I-5: these data sources call ListKeys / listCredentials and store the shared secrets in state.
        for f in tf_files():
            self.assertNotRegex(f.read_text(), r'data\s+"azurerm_(storage_account|container_registry)"',
                                str(f.relative_to(ROOT)))

    def test_ac3_no_firewall_rule(self):
        for f in tf_files():
            self.assertNotIn("firewall_rule", f.read_text(), f.name)

    def test_ac3_taggable_owned_resources_carry_tags(self):
        for f in tf_files():
            for kind, header, body in blocks(f.read_text()):
                if kind == "resource" and header.split('"')[1] in TAGGABLE:
                    self.assertRegex(body, r"\n\s*tags\s*=", f"{f.relative_to(ROOT)}: {header}")

    def test_ac3_root_tags_are_project_simian_env_prod(self):
        for root in ("envs/prod", "bootstrap"):
            text = (ROOT / root / "main.tf").read_text()
            self.assertRegex(text, r'tags\s*=\s*\{\s*project\s*=\s*"simian",\s*env\s*=\s*"prod"\s*\}', root)

    def test_ac4_bootstrap_creates_state_container_and_oidc_identities(self):
        text = (ROOT / "bootstrap/main.tf").read_text()
        container = next(b for k, h, b in blocks(text) if h == '"azurerm_storage_container" "tfstate"')
        self.assertRegex(container, r'name\s*=\s*"simian-tfstate"')
        self.assertIn("one(data.azurerm_resources.tfstate.resources).id", container)
        creds = [b for k, h, b in blocks(text) if h.startswith('"azurerm_federated_identity_credential"')]
        found = [re.search(r':(pull_request|ref:refs/heads/main|environment:prod)"', b) for b in creds]
        self.assertTrue(all(found), "a federated credential has an unexpected subject")
        subjects = {m.group(1) for m in found}
        self.assertEqual(subjects, {"pull_request", "ref:refs/heads/main", "environment:prod"})
        self.assertRegex(text, r'issuer\s*=\s*"https://token\.actions\.githubusercontent\.com"')

    def test_ac5_log_analytics_off_by_default(self):
        text = (ROOT / "envs/prod/main.tf").read_text()
        m = re.search(r'variable "enable_log_analytics" \{.*?\n\}', text, re.S)
        self.assertIsNotNone(m)
        self.assertRegex(m.group(0), r"default\s*=\s*false")

    def test_ac5_alerts_only_behind_enable_log_analytics(self):
        for f in tf_files():
            if f.parent == ROOT / "modules/observability":
                continue
            self.assertEqual(resource_types(f.read_text()) & OBSERVABILITY_TYPES, set(), str(f.relative_to(ROOT)))
        text = (ROOT / "envs/prod/main.tf").read_text()
        m = re.search(r'module "observability" \{(.*?)\n\}', text, re.S)
        self.assertIsNotNone(m)
        self.assertRegex(m.group(1), r"count\s*=\s*var\.enable_log_analytics \? 1 : 0")
        self.assertEqual(len(re.findall(r'module "observability"', text)), 1)

    def test_ac4_backend(self):
        text = (ROOT / "envs/prod/main.tf").read_text()
        m = re.search(r'backend "azurerm" \{(.*?)\n  \}', text, re.S)
        self.assertIsNotNone(m)
        body = m.group(1)
        for key, val in (
            ("resource_group_name", '"cs-tfstate-rg"'),
            ("storage_account_name", '"creativesoundstfstate"'),
            ("container_name", '"simian-tfstate"'),
            ("key", '"prod.tfstate"'),
            ("use_azuread_auth", "true"),
            ("use_oidc", "true"),
        ):
            self.assertRegex(body, rf"{key}\s*=\s*{re.escape(val)}")


if __name__ == "__main__":
    unittest.main()

"""Layout checks for terraform/ (ADR 0048): shared Creative Sounds resources are read, never owned.

Stdlib only. Run from the repo root:
    python3 -m unittest discover -s terraform/tests -t terraform -v
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Shared resource name -> data source type that reads it.
SHARED = {
    "cs-dev-rg": "azurerm_resource_group",
    "csdevpg": "azurerm_postgresql_flexible_server",
    "cs-dev-cae": "azurerm_container_app_environment",
    "creativesounds-dev-kv": "azurerm_key_vault",
    "creativesoundsacr": "azurerm_container_registry",
    "cs-dev-vnet": "azurerm_virtual_network",
    "creativesoundstfstate": "azurerm_storage_account",
}

BLOCK = re.compile(r'^(resource|data|import)\s+("[^"]+"\s+"[^"]+"|\{)', re.M)


def tf_files():
    return sorted(p for p in ROOT.rglob("*.tf") if ".terraform" not in p.parts)


def blocks(text):
    """Yield (kind, header, body) for each top-level resource/data/import block."""
    matches = list(BLOCK.finditer(text))
    for i, m in enumerate(matches):
        end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
        yield m.group(1), m.group(2), text[m.start():end]


def name_in(body, name):
    return re.search(r'"' + re.escape(name) + r'"', body) is not None


class Layout(unittest.TestCase):
    def test_roots_are_bootstrap_and_prod(self):
        roots = {p.parent.relative_to(ROOT).as_posix() for p in ROOT.glob("*/main.tf")}
        roots |= {p.parent.relative_to(ROOT).as_posix() for p in ROOT.glob("envs/*/main.tf")}
        self.assertEqual(roots, {"bootstrap", "envs/prod"})
        self.assertEqual({p.name for p in (ROOT / "envs").iterdir() if p.is_dir() and not p.name.startswith(".")}, {"prod"})

    def test_shared_names_only_in_data_blocks(self):
        for f in tf_files():
            for kind, header, body in blocks(f.read_text()):
                if kind == "data":
                    continue
                for name in SHARED:
                    self.assertFalse(
                        name_in(body, name),
                        f"{f.relative_to(ROOT)}: {kind} {header} names shared resource {name}",
                    )

    def test_each_shared_resource_is_a_data_source(self):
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

    def test_no_firewall_rule(self):
        for f in tf_files():
            self.assertNotIn("firewall_rule", f.read_text(), f.name)

    def test_log_analytics_off_by_default(self):
        text = (ROOT / "envs/prod/main.tf").read_text()
        m = re.search(r'variable "enable_log_analytics" \{.*?\n\}', text, re.S)
        self.assertIsNotNone(m)
        self.assertRegex(m.group(0), r"default\s*=\s*false")

    def test_backend(self):
        text = (ROOT / "envs/prod/main.tf").read_text()
        m = re.search(r'backend "azurerm" \{(.*?)\n  \}', text, re.S)
        self.assertIsNotNone(m)
        body = m.group(1)
        for key, val in (
            ("storage_account_name", '"creativesoundstfstate"'),
            ("container_name", '"simian-tfstate"'),
            ("key", '"prod.tfstate"'),
            ("use_azuread_auth", "true"),
        ):
            self.assertRegex(body, rf"{key}\s*=\s*{re.escape(val)}")


if __name__ == "__main__":
    unittest.main()

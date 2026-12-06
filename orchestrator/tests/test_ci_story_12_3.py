"""Acceptance tests for story 12-3 (product CI jobs): AC-1 and AC-2.

These tests read `.github/workflows/ci.yml` as YAML and run selected `run:` steps with
bash against stub tools (`dart`, `rustup`, `cargo`) in a temporary directory, so they
are offline and deterministic (T-3, T-5). They prove the step logic (which pinned
version is installed, when the client or approvals check fails); the real toolchains
run on GitHub Actions. Test names carry the criterion IDs (T-1).

The owner moved them here from `.github/tests/` (where nothing ran them) so the
`orchestrator` CI job and the `tests` gate run them with the rest of the suite.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Any

try:
    import yaml
except ImportError:  # pragma: no cover - environment without PyYAML
    yaml = None

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "ci.yml"
AGENTS = ROOT / "AGENTS.md"
PRODUCT_JOBS = ("backend", "mobile", "api-client", "terraform")
SHA_PIN = re.compile(r"^[\w.-]+/[\w.-]+@[0-9a-f]{40}$")
BASH = shutil.which("bash")
GIT = shutil.which("git")


def _workflow() -> dict[str, Any]:
    data = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
    assert isinstance(data, dict)
    return data


def _jobs() -> dict[str, Any]:
    return _workflow()["jobs"]


def _step(job: str, name: str) -> dict[str, Any]:
    steps = [s for s in _jobs()[job]["steps"] if s.get("name") == name]
    assert len(steps) == 1, f"expected one step {name!r} in {job!r}, got {len(steps)}"
    return steps[0]


def _runs(job: str) -> str:
    return "\n".join(s["run"] for s in _jobs()[job]["steps"] if "run" in s)


def _clean_env(home: Path, path_prefix: Path | None = None) -> dict[str, str]:
    path = os.environ.get("PATH", "")
    if path_prefix is not None:
        path = f"{path_prefix}{os.pathsep}{path}"
    return {
        "PATH": path,
        "HOME": str(home),
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_CONFIG_NOSYSTEM": "1",
    }


def _bash(script: str, cwd: Path, path_prefix: Path | None = None) -> subprocess.CompletedProcess:
    """Runs a workflow `run:` script the way GitHub runs it (bash -eo pipefail)."""
    return subprocess.run(
        [str(BASH), "--noprofile", "--norc", "-eo", "pipefail", "-c", script],
        cwd=cwd,
        env=_clean_env(cwd, path_prefix),
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )


def _stub(bin_dir: Path, name: str, log: Path, rc: int = 0) -> None:
    """A stub executable that appends `<name> <args>` to `log` and exits with `rc`."""
    bin_dir.mkdir(exist_ok=True)
    stub = bin_dir / name
    stub.write_text(
        f'#!/bin/sh\nprintf "%s %s\\n" "{name}" "$*" >> "{log}"\nexit {rc}\n', encoding="utf-8"
    )
    stub.chmod(0o755)


@unittest.skipIf(yaml is None, "PyYAML not installed")
class Ac1WorkflowShape(unittest.TestCase):
    """AC-1: the jobs exist, run the right commands and all feed the `ci` aggregate."""

    def test_ac_12_3_1_product_jobs_exist_and_feed_ci_aggregate(self) -> None:
        jobs = _jobs()
        for job in PRODUCT_JOBS:
            self.assertIn(job, jobs)
        needs = set(jobs["ci"]["needs"])
        self.assertTrue(set(PRODUCT_JOBS) <= needs, needs)
        self.assertEqual(needs, set(jobs) - {"ci"}, "ci must aggregate every other job")
        self.assertEqual(jobs["ci"]["if"].replace(" ", ""), "${{!cancelled()}}")
        echo = _step("ci", "All jobs succeeded")["run"]
        for job in PRODUCT_JOBS:
            self.assertIn(job, echo.split("\n", 1)[0], "the result line names every job")

    def test_ac_12_3_1_backend_runs_fmt_clippy_and_tests_with_postgres(self) -> None:
        runs = _runs("backend")
        self.assertIn("cargo fmt --all --check", runs)
        self.assertIn("cargo clippy --workspace --all-targets -- -D warnings", runs)
        self.assertIn("cargo test --workspace --no-fail-fast", runs)
        job = _jobs()["backend"]
        for step in job["steps"]:
            if step.get("name") in ("Format", "Clippy", "Tests"):
                self.assertEqual(step["working-directory"], "backend")
        pg = job["services"]["postgres"]
        self.assertEqual(pg["image"], "postgres:16")
        self.assertIn("pg_isready", pg["options"])
        tests = _step("backend", "Tests")
        self.assertEqual(tests["env"]["SQLX_OFFLINE"], "true")
        self.assertTrue(tests["env"]["DATABASE_URL"].startswith("postgres://"))

    def test_ac_12_3_1_backend_postgres_has_no_password_s10(self) -> None:
        pg_env = _jobs()["backend"]["services"]["postgres"]["env"]
        self.assertEqual(pg_env["POSTGRES_HOST_AUTH_METHOD"], "trust")
        self.assertNotIn("POSTGRES_PASSWORD", pg_env)
        url = _step("backend", "Tests")["env"]["DATABASE_URL"]
        self.assertNotRegex(url, r"://[^/@]*:[^/@]*@", "DATABASE_URL carries no password")

    def test_ac_12_3_1_mobile_runs_pub_get_analyze_test_and_approvals_check(self) -> None:
        names = [s.get("name") for s in _jobs()["mobile"]["steps"]]
        order = ["Pub get", "Analyze", "Test", "Approvals are up to date"]
        self.assertEqual([n for n in names if n in order], order, "steps run in this order")
        self.assertEqual(_step("mobile", "Pub get")["run"].strip(), "flutter pub get")
        self.assertEqual(_step("mobile", "Analyze")["run"].strip(), "flutter analyze")
        self.assertEqual(_step("mobile", "Test")["run"].strip(), "flutter test")
        for name in order:
            self.assertEqual(_step("mobile", name)["working-directory"], "mobile")

    def test_ac_12_3_1_api_client_regenerates_then_diffs_then_tests(self) -> None:
        names = [s.get("name") for s in _jobs()["api-client"]["steps"]]
        order = ["Regenerate the client", "The committed client matches the YAML", "Client tests"]
        self.assertEqual([n for n in names if n in order], order)
        self.assertEqual(_step("api-client", order[0])["run"].strip(), "tool/generate.sh")
        self.assertIn("dart test", _step("api-client", order[2])["run"])

    def test_ac_12_3_1_terraform_fmt_and_validate_every_root_without_plan_or_apply(self) -> None:
        runs = _runs("terraform")
        self.assertIn("terraform fmt -check -recursive terraform", runs)
        self.assertIn("for root in terraform/bootstrap terraform/envs/*", runs)
        self.assertIn("init -backend=false -input=false -lockfile=readonly", runs)
        self.assertIn("validate", runs)
        words = set(runs.split())
        self.assertNotIn("plan", words)
        self.assertNotIn("apply", words)
        self.assertNotIn("destroy", words)
        roots = [ROOT / "terraform" / "bootstrap", *sorted((ROOT / "terraform" / "envs").glob("*"))]
        for root in roots:
            self.assertTrue(
                any(root.glob("*.tf")), f"{root} is a terraform root the loop validates"
            )

    def test_ac_12_3_1_terraform_version_matches_terraform_workflow(self) -> None:
        other = yaml.safe_load(
            (ROOT / ".github" / "workflows" / "terraform.yml").read_text(encoding="utf-8")
        )
        self.assertEqual(
            _jobs()["terraform"]["env"]["TERRAFORM_VERSION"], other["env"]["TERRAFORM_VERSION"]
        )
        self.assertEqual(
            _step("terraform", "Install Terraform (pinned, signature-checked)")["run"].strip(),
            ".github/scripts/install-terraform.sh",
        )

    def test_ac_12_3_1_product_jobs_are_read_only_sha_pinned_and_secret_free(self) -> None:
        wf = _workflow()
        self.assertEqual(wf["permissions"], {"contents": "read"})
        for name in PRODUCT_JOBS:
            job = wf["jobs"][name]
            self.assertNotIn("permissions", job, f"{name} widens permissions")
            self.assertIn("timeout-minutes", job)
            for step in job["steps"]:
                if "uses" in step:
                    self.assertRegex(step["uses"], SHA_PIN, f"{name}: S-12")
        text = WORKFLOW.read_text(encoding="utf-8")
        self.assertNotIn("secrets.", text, "S-10")
        hosts = set(re.findall(r"https?://([^/\s\"']+)", text))
        self.assertTrue(hosts <= {"github.com", "registry.npmjs.org"}, hosts)


@unittest.skipIf(yaml is None, "PyYAML not installed")
@unittest.skipIf(BASH is None or GIT is None, "bash or git not on PATH")
class Ac1StepBehaviour(unittest.TestCase):
    """AC-1: the shell steps install the pinned versions and fail on stale outputs."""

    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def test_ac_12_3_1_rust_install_uses_channel_from_rust_toolchain_toml(self) -> None:
        backend = self.tmp / "backend"
        backend.mkdir()
        shutil.copy(ROOT / "backend" / "rust-toolchain.toml", backend / "rust-toolchain.toml")
        log = self.tmp / "calls"
        for tool in ("rustup", "cargo"):
            _stub(self.tmp / "bin", tool, log)
        proc = _bash(
            _step("backend", "Install the pinned Rust toolchain")["run"], backend, self.tmp / "bin"
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        toml = (ROOT / "backend" / "rust-toolchain.toml").read_text(encoding="utf-8")
        channel = re.search(r'^channel = "(.*)"$', toml, re.M).group(1)
        self.assertIn(
            f"rustup toolchain install {channel} --profile minimal --component rustfmt,clippy",
            log.read_text(encoding="utf-8"),
        )

    def test_ac_12_3_1_rust_install_fails_when_channel_is_missing(self) -> None:
        backend = self.tmp / "backend"
        backend.mkdir()
        (backend / "rust-toolchain.toml").write_text("[toolchain]\n", encoding="utf-8")
        log = self.tmp / "calls"
        for tool in ("rustup", "cargo"):
            _stub(self.tmp / "bin", tool, log)
        proc = _bash(
            _step("backend", "Install the pinned Rust toolchain")["run"], backend, self.tmp / "bin"
        )
        self.assertNotEqual(proc.returncode, 0)
        self.assertFalse(log.exists(), "rustup must not run without a pinned channel")

    def test_ac_12_3_1_flutter_install_clones_the_fvmrc_tag_from_github(self) -> None:
        version = json.loads((ROOT / "mobile" / ".fvmrc").read_text(encoding="utf-8"))["flutter"]
        for job in ("mobile", "api-client"):
            script = _step(job, "Install Flutter (version from mobile/.fvmrc)")["run"]
            self.assertIn("mobile/.fvmrc", script)
            self.assertIn('--branch "$version" https://github.com/flutter/flutter.git', script)
            self.assertIn("flutter config --no-analytics", script)
            (self.tmp / "mobile").mkdir(exist_ok=True)
            shutil.copy(ROOT / "mobile" / ".fvmrc", self.tmp / "mobile" / ".fvmrc")
            log = self.tmp / f"{job}.calls"
            for tool in ("git", "flutter", "dart"):
                _stub(self.tmp / "bin", tool, log)
            env_file = self.tmp / "github_path"
            env_file.write_text("", encoding="utf-8")
            prefixed = f'export RUNNER_TEMP="{self.tmp}" GITHUB_PATH="{env_file}"\n{script}'
            proc = _bash(prefixed, self.tmp, self.tmp / "bin")
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            calls = log.read_text(encoding="utf-8")
            self.assertIn(f"git clone --depth 1 --branch {version} ", calls)
            self.assertIn(f"{self.tmp}/flutter/bin", env_file.read_text(encoding="utf-8"))

    def test_ac_12_3_1_approvals_check_notices_when_generator_is_absent(self) -> None:
        proc = _bash(_step("mobile", "Approvals are up to date")["run"], self.tmp)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertIn("::notice::", proc.stdout)

    def test_ac_12_3_1_approvals_check_runs_generator_and_fails_when_stale(self) -> None:
        (self.tmp / "tool").mkdir()
        (self.tmp / "tool" / "gen_approvals.dart").write_text("// stub\n", encoding="utf-8")
        for rc, expected in ((0, 0), (1, 1)):
            with self.subTest(generator_rc=rc):
                log = self.tmp / f"dart.{rc}"
                bin_dir = self.tmp / f"bin{rc}"
                _stub(bin_dir, "dart", log, rc)
                proc = _bash(_step("mobile", "Approvals are up to date")["run"], self.tmp, bin_dir)
                self.assertEqual(proc.returncode, expected, proc.stdout + proc.stderr)
                self.assertEqual(
                    log.read_text(encoding="utf-8").strip(),
                    "dart run tool/gen_approvals.dart --check",
                )

    def _client_repo(self) -> Path:
        pkg = self.tmp / "mobile" / "packages" / "simian_api" / "lib"
        pkg.mkdir(parents=True)
        (pkg / "api.dart").write_text("// v1\n", encoding="utf-8")
        (self.tmp / "README.md").write_text("x\n", encoding="utf-8")
        for args in (
            ["init", "-q"],
            ["add", "."],
            ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "c"],
        ):
            subprocess.run([str(GIT), *args], cwd=self.tmp, check=True, env=_clean_env(self.tmp))
        return pkg

    def test_ac_12_3_1_client_diff_passes_when_client_is_current(self) -> None:
        self._client_repo()
        # A change outside the client package does not fail the check.
        (self.tmp / "README.md").write_text("y\n", encoding="utf-8")
        proc = _bash(_step("api-client", "The committed client matches the YAML")["run"], self.tmp)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_ac_12_3_1_client_diff_fails_on_modified_file(self) -> None:
        pkg = self._client_repo()
        (pkg / "api.dart").write_text("// v2\n", encoding="utf-8")
        proc = _bash(_step("api-client", "The committed client matches the YAML")["run"], self.tmp)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("::error::", proc.stdout)
        self.assertIn("api.dart", proc.stdout)

    def test_ac_12_3_1_client_diff_fails_on_new_generated_file(self) -> None:
        pkg = self._client_repo()
        (pkg / "new_model.dart").write_text("// new\n", encoding="utf-8")
        proc = _bash(_step("api-client", "The committed client matches the YAML")["run"], self.tmp)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("lib/", proc.stdout)

    def test_ac_12_3_1_client_diff_fails_on_deleted_file(self) -> None:
        pkg = self._client_repo()
        (pkg / "api.dart").unlink()
        proc = _bash(_step("api-client", "The committed client matches the YAML")["run"], self.tmp)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)


class Ac2OwnerAddsProductCommands(unittest.TestCase):
    """AC-2: the product commands reach the `sdlc-commands` block only by an owner PR.

    The block is owner-only (ADR 0021), so a story cannot change it. Until the owner
    adds the product commands, AGENTS.md must keep the owner TODO that says so.
    """

    def test_ac_12_3_2_product_commands_added_or_owner_todo_recorded(self) -> None:
        agents = AGENTS.read_text(encoding="utf-8")
        block = agents.split("```yaml sdlc-commands", 1)[1].split("```", 1)[0]
        product = ("cargo test", "flutter test", "dart test")
        if any(cmd in block for cmd in product):
            return
        self.assertIn("Owner TODO before stories run", agents)
        self.assertRegex(agents, r"add the product's build, lint and test commands to `tests`")


if __name__ == "__main__":
    unittest.main()

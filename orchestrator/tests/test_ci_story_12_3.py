"""Acceptance tests for story 12-3 (AC-1): CI jobs for the backend, mobile, client and terraform."""

from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path
from typing import Any

import pytest
import yaml

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "ci.yml"
PRODUCT_JOBS = ("backend", "mobile", "api-client", "terraform")
BASH = shutil.which("bash")
GIT = shutil.which("git")
needs_bash_git = pytest.mark.skipif(BASH is None or GIT is None, reason="bash or git not on PATH")


def _step_run(job: str, name: str) -> str:
    steps = [s for s in _jobs()[job]["steps"] if s.get("name") == name]
    assert len(steps) == 1, f"expected one step {name!r} in {job!r}"
    return steps[0]["run"]


def _bash(
    script: str, cwd: Path, path_prefix: Path | None = None
) -> subprocess.CompletedProcess[str]:
    """Runs a workflow `run:` script the way GitHub runs it (bash -eo pipefail)."""
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": str(cwd),
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_CONFIG_NOSYSTEM": "1",
    }
    if path_prefix is not None:
        env["PATH"] = f"{path_prefix}{os.pathsep}{env['PATH']}"
    return subprocess.run(
        [str(BASH), "--noprofile", "--norc", "-eo", "pipefail", "-c", script],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )


def _stub_dart(tmp_path: Path, rc: int) -> tuple[Path, Path]:
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    log = tmp_path / "dart.args"
    stub = bin_dir / "dart"
    stub.write_text(f'#!/bin/sh\nprintf "%s\\n" "$*" >> "{log}"\nexit {rc}\n', encoding="utf-8")
    stub.chmod(0o755)
    return bin_dir, log


@needs_bash_git
def test_ac_12_3_1_approvals_check_notices_when_generator_is_absent(tmp_path: Path) -> None:
    proc = _bash(_step_run("mobile", "Approvals are up to date"), tmp_path)
    assert proc.returncode == 0, proc.stderr
    assert "::notice::" in proc.stdout


@needs_bash_git
@pytest.mark.parametrize(("rc", "expected"), [(0, 0), (1, 1)], ids=["current", "stale"])
def test_ac_12_3_1_approvals_check_runs_generator_and_fails_when_stale(
    tmp_path: Path, rc: int, expected: int
) -> None:
    (tmp_path / "tool").mkdir()
    (tmp_path / "tool" / "gen_approvals.dart").write_text("// stub\n", encoding="utf-8")
    bin_dir, log = _stub_dart(tmp_path, rc)
    proc = _bash(_step_run("mobile", "Approvals are up to date"), tmp_path, bin_dir)
    assert proc.returncode == expected, proc.stdout + proc.stderr
    assert log.read_text(encoding="utf-8").strip() == "run tool/gen_approvals.dart --check"


@needs_bash_git
@pytest.mark.parametrize(
    ("change", "expected"),
    [(None, 0), ("modified", 1), ("untracked", 1)],
    ids=["current", "stale-modified", "stale-new-file"],
)
def test_ac_12_3_1_client_diff_step_fails_on_a_stale_client(
    tmp_path: Path, change: str | None, expected: int
) -> None:
    pkg = tmp_path / "mobile" / "packages" / "simian_api" / "lib"
    pkg.mkdir(parents=True)
    (pkg / "api.dart").write_text("// v1\n", encoding="utf-8")
    for args in (
        ["init", "-q"],
        ["add", "."],
        ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "c"],
    ):
        subprocess.run(
            [str(GIT), *args],
            cwd=tmp_path,
            check=True,
            env={
                "GIT_CONFIG_GLOBAL": os.devnull,
                "GIT_CONFIG_NOSYSTEM": "1",
                "PATH": os.environ.get("PATH", ""),
            },
        )
    if change == "modified":
        (pkg / "api.dart").write_text("// v2\n", encoding="utf-8")
    elif change == "untracked":
        (pkg / "new_model.dart").write_text("// new\n", encoding="utf-8")
    proc = _bash(_step_run("api-client", "The committed client matches the YAML"), tmp_path)
    assert proc.returncode == expected, proc.stdout + proc.stderr
    if change == "modified":
        assert "api.dart" in proc.stdout
    elif change == "untracked":
        assert "lib/" in proc.stdout


def _jobs() -> dict[str, Any]:
    return yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))["jobs"]


def _runs(job: str) -> str:
    return "\n".join(s["run"] for s in _jobs()[job]["steps"] if "run" in s)


def test_ac_12_3_1_product_jobs_exist_and_ci_needs_them() -> None:
    jobs = _jobs()
    for job in PRODUCT_JOBS:
        assert job in jobs
    assert set(jobs["ci"]["needs"]) == set(jobs) - {"ci"}


def test_ac_12_3_1_backend_commands() -> None:
    runs = _runs("backend")
    assert "cargo fmt --all --check" in runs
    assert "cargo clippy --workspace --all-targets -- -D warnings" in runs
    assert "cargo test --workspace --no-fail-fast" in runs
    job = _jobs()["backend"]
    assert job["services"]["postgres"]["image"] == "postgres:17"
    # S-10: no password anywhere; the throwaway service uses trust auth.
    assert job["services"]["postgres"]["env"]["POSTGRES_HOST_AUTH_METHOD"] == "trust"
    assert "POSTGRES_PASSWORD" not in job["services"]["postgres"]["env"]
    test_step = next(s for s in job["steps"] if s.get("name") == "Tests")
    assert test_step["env"]["SQLX_OFFLINE"] == "true"
    assert test_step["env"]["DATABASE_URL"]


def test_ac_12_3_1_mobile_commands() -> None:
    runs = _runs("mobile")
    for cmd in ("flutter pub get", "flutter analyze", "flutter test", "gen_approvals.dart --check"):
        assert cmd in runs
    assert "::notice::" in runs


def test_ac_12_3_1_api_client_regenerates_and_checks_diff() -> None:
    runs = _runs("api-client")
    assert "tool/generate.sh" in runs
    assert "git status --porcelain" in runs
    assert "dart test" in runs


def test_ac_12_3_1_terraform_checks_every_root_without_plan() -> None:
    runs = _runs("terraform")
    assert "terraform fmt -check -recursive terraform" in runs
    assert "init -backend=false" in runs and "-lockfile=readonly" in runs
    assert "validate" in runs
    assert "terraform/bootstrap terraform/envs/*" in runs
    words = set(runs.split())
    assert "plan" not in words and "apply" not in words

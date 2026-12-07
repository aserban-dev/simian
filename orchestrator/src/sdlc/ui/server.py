"""The `sdlc ui` server (issue #115): stdlib `http.server` on 127.0.0.1, read-only.

It serves three packaged static files, `/api/run` and `/api/step/<seq>`, and nothing else. It
reads `state.json`, `steps/*.log` and the lock file, and never writes or `flock`s anything.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import threading
import time
from collections.abc import Callable
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from importlib import resources
from pathlib import Path
from typing import Any

from pydantic import ValidationError

from sdlc.adapters.clock import SystemClock
from sdlc.core.models import Pipeline, RunState
from sdlc.core.state import backfill_usage
from sdlc.store import PipelineFor, list_runs
from sdlc.ui.view import run_view, step_view, tail

STATIC = {
    "/": ("index.html", "text/html; charset=utf-8"),
    "/static/app.js": ("app.js", "text/javascript; charset=utf-8"),
    "/static/style.css": ("style.css", "text/css; charset=utf-8"),
}
_STEP = re.compile(r"/api/step/(\d{1,9})")
READ_TRIES = 10
READ_PAUSE_S = 0.05
_SLUG = re.compile(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+")


class NotFound(Exception):
    """A 404 with a JSON message."""


class NotReady(Exception):
    """No good read of `state.json` yet: a 503."""


def _alive(pid: Any) -> bool:
    if not isinstance(pid, int) or pid <= 0:
        return False
    try:
        os.kill(pid, 0)
    except (ProcessLookupError, OverflowError):
        return False
    except PermissionError:
        return True
    return True


def lock_run(lock_dir: Path) -> str | None:
    """The run id the lock file names, trusted only with a live pid. Read as JSON; never
    `flock`ed (that would take the lock)."""
    try:
        data = json.loads((lock_dir / "lock").read_text(encoding="utf-8") or "null")
    except (OSError, ValueError):
        return None
    if not isinstance(data, dict) or not _alive(data.get("pid")):
        return None
    run_id = data.get("run_id")
    return run_id if isinstance(run_id, str) and run_id else None


class RunSource:
    """Which run to show, and its state read with retries and a last-good cache."""

    def __init__(
        self,
        runs_dir: Path,
        run_id: str | None = None,
        pipeline_for: PipelineFor | None = None,
        lock_dirs: tuple[Path, ...] = (),
        pause: Callable[[float], None] = time.sleep,
    ) -> None:
        self.runs_dir = Path(runs_dir)
        self.run_id = run_id
        self.pipeline_for = pipeline_for
        self.lock_dirs = lock_dirs or (self.runs_dir.resolve().parent,)
        self.pause = pause  # injected so tests need no real wait (T-5)
        self._good: dict[str, RunState] = {}
        self._pipelines: dict[str, Pipeline | None] = {}
        self._mutex = threading.Lock()

    def select(self) -> str:
        """The explicit run id, else the lock's live run, else the newest run (re-resolved on
        every call). Raises NotFound."""
        runs = list_runs(self.runs_dir)
        if self.run_id is not None:
            if self.run_id not in runs:
                raise NotFound(f"no run {self.run_id}")
            return self.run_id
        for d in self.lock_dirs:
            locked = lock_run(d)
            if locked is not None and locked in runs:
                return locked
        if not runs:
            raise NotFound("no runs")
        return runs[-1]

    def run_dir(self, run_id: str) -> Path:
        return self.runs_dir / run_id

    def pipeline(self, run_id: str) -> Pipeline | None:
        with self._mutex:
            if self._pipelines.get(run_id) is None:  # a failed load (torn read) is retried
                path = self.run_dir(run_id) / "state.json"
                self._pipelines[run_id] = self.pipeline_for(path) if self.pipeline_for else None
            return self._pipelines[run_id]

    def read_state(self, run_id: str) -> tuple[RunState, bool]:
        """The state and whether it is stale. A torn `state.json` is retried 10 x 50 ms; then
        the last good view is returned as stale, or NotReady when there is none."""
        path = self.run_dir(run_id) / "state.json"
        for attempt in range(READ_TRIES):
            try:
                state = RunState.model_validate_json(path.read_bytes())
                break
            except (OSError, ValueError, ValidationError):
                if attempt + 1 < READ_TRIES:
                    self.pause(READ_PAUSE_S)
        else:
            with self._mutex:
                good = self._good.get(run_id)
            if good is None:
                raise NotReady("waiting for state.json")
            return good, True
        pipeline = self.pipeline(run_id)
        if pipeline is not None:
            state = backfill_usage(pipeline, state)
        with self._mutex:
            self._good[run_id] = state
        return state, False


def github_slug(repo: Path) -> str | None:
    """`owner/repo` of a github.com `origin`, else None."""
    try:
        out = subprocess.run(
            ["git", "-C", str(repo), "remote", "get-url", "origin"],
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return None
    m = re.fullmatch(
        r"(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)(.+?)(?:\.git)?/?", out
    )
    if m is None or not _SLUG.fullmatch(m.group(1)):
        return None
    return m.group(1)


def _static(name: str) -> bytes:
    return (resources.files("sdlc.ui") / "static" / name).read_bytes()


class Handler(BaseHTTPRequestHandler):
    server: UiServer
    server_version = "sdlc-ui"
    sys_version = ""

    def log_message(self, format: str, *args: Any) -> None:
        return  # quiet: the page polls every 5 s

    def _send(
        self, code: int, body: bytes, ctype: str, extra: dict[str, str] | None = None
    ) -> None:
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Cache-Control", "no-store")
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def _json(self, code: int, data: Any, extra: dict[str, str] | None = None) -> None:
        body = json.dumps(data).encode("utf-8")
        self._send(code, body, "application/json; charset=utf-8", extra)

    def _host_ok(self) -> bool:
        port = self.server.server_address[1]
        return self.headers.get("Host") in (f"127.0.0.1:{port}", f"localhost:{port}")

    def _not_allowed(self) -> None:
        if not self._host_ok():
            self._json(400, {"error": "bad host"})
            return
        self._json(405, {"error": "method not allowed"}, {"Allow": "GET, HEAD"})

    do_POST = do_PUT = do_DELETE = do_PATCH = do_OPTIONS = do_TRACE = do_CONNECT = _not_allowed

    def do_HEAD(self) -> None:
        self.do_GET()

    def do_GET(self) -> None:
        if not self._host_ok():
            self._json(400, {"error": "bad host"})
            return
        path = self.path.split("?", 1)[0].split("#", 1)[0]
        try:
            if path in STATIC:
                name, ctype = STATIC[path]
                self._send(200, _static(name), ctype)
            elif path == "/api/run":
                self._json(200, self._run())
            elif (m := _STEP.fullmatch(path)) is not None:
                self._json(200, self._step(int(m.group(1))))
            else:
                raise NotFound("not found")
        except NotFound as exc:
            self._json(404, {"error": str(exc)})
        except NotReady as exc:
            self._json(503, {"error": str(exc)})
        except Exception as exc:  # never drop the request; no detail (paths) in the body
            self._json(500, {"error": f"internal error ({type(exc).__name__})"})

    def _run(self) -> dict[str, Any]:
        src = self.server.source
        run_id = src.select()
        state, stale = src.read_state(run_id)
        view = run_view(state, src.pipeline(run_id), SystemClock().now(), self.server.github)
        return {**view, "stale": stale}

    def _step(self, seq: int) -> dict[str, Any]:
        src = self.server.source
        run_id = src.select()
        state, stale = src.read_state(run_id)
        record = next((r for r in state.steps if r.seq == seq), None)
        if record is None:
            raise NotFound(f"no step {seq}")
        steps = (src.run_dir(run_id) / "steps").resolve()
        log = (steps / f"{record.seq}-{record.scope}-{record.step}.log").resolve()
        if not log.is_relative_to(steps) or log.parent != steps:
            raise NotFound(f"no step {seq}")
        view = step_view(record, tail(log), src.pipeline(run_id), state.stories)
        return {**view, "run_id": run_id, "stale": stale}


class UiServer(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, source: RunSource, port: int, github: str | None) -> None:
        self.source = source
        self.github = github
        super().__init__(("127.0.0.1", port), Handler)


def make_server(source: RunSource, port: int = 0, github: str | None = None) -> UiServer:
    """A server bound to 127.0.0.1 only; port 0 picks a free one."""
    return UiServer(source, port, github)


__all__ = ["RunSource", "UiServer", "github_slug", "lock_run", "make_server"]

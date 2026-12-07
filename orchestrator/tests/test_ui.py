"""Issue #115: `sdlc ui`, a read-only local page to follow a run (AC-1..AC-10)."""

from __future__ import annotations

import asyncio
import dataclasses
import http.client
import json
import os
import re
import shutil
import threading
from pathlib import Path

import pytest
from conftest import REPO, make_dry_run, run_dry

from sdlc import cli
from sdlc.app.loop import format_status
from sdlc.core.models import RunState
from sdlc.core.pipeline import load_pipeline
from sdlc.core.usage import aggregate, state_records
from sdlc.ui import server as ui_server
from sdlc.ui.server import RunSource, make_server
from sdlc.ui.view import TAIL_BYTES, TAIL_LINES, epic_of, run_view, tail

STATIC = Path(ui_server.__file__).parent / "static"
OLD = "00000000-000000-old"  # sorts before every real run id


@pytest.fixture(scope="module")
def template(tmp_path_factory: pytest.TempPathFactory) -> Path:
    """A runs dir holding one finished dry-run run."""
    tmp = tmp_path_factory.mktemp("ui")
    dr = make_dry_run(tmp)
    assert asyncio.run(run_dry(dr)) == 0
    return dr.runs_dir


@pytest.fixture
def runs(template: Path, tmp_path: Path) -> Path:
    """A copy of the template runs dir, plus an older run `OLD`."""
    runs = tmp_path / "runs"
    shutil.copytree(template, runs)
    newest = _ids(runs)[-1]
    shutil.copytree(runs / newest, runs / OLD)
    _edit(runs / OLD, lambda d: d.update(run_id=OLD))
    return runs


def _ids(runs: Path) -> list[str]:
    return sorted(p.name for p in runs.iterdir() if (p / "state.json").is_file())


def _edit(run_dir: Path, change) -> None:
    path = run_dir / "state.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    change(data)
    path.write_text(json.dumps(data), encoding="utf-8")


class Served:
    def __init__(self, source: RunSource, github: str | None = "owner/repo") -> None:
        self.server = make_server(source, 0, github)
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, args=(0.05,), daemon=True)
        self.thread.start()

    def request(self, method: str, path: str, host: str | None = None):
        conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=10)
        conn.putrequest(method, path, skip_host=True, skip_accept_encoding=True)
        conn.putheader("Host", host or f"127.0.0.1:{self.port}")
        conn.endheaders()
        r = conn.getresponse()
        body = r.read()
        conn.close()
        return r, body

    def get_json(self, path: str):
        r, body = self.request("GET", path)
        return r.status, json.loads(body) if body else None

    def close(self) -> None:
        self.server.shutdown()
        self.server.server_close()


@pytest.fixture
def serve():
    started: list[Served] = []

    def start(source: RunSource, github: str | None = "owner/repo") -> Served:
        s = Served(source, github)
        started.append(s)
        return s

    yield start
    for s in started:
        s.close()


def _pipeline():
    return load_pipeline((REPO / "sdlc" / "pipeline.yaml").read_text(encoding="utf-8"))


def _source(
    runs: Path, run_id: str | None = None, lock_dir: Path | None = None, pause=None
) -> RunSource:
    """A source whose retry pause never waits (T-5); `pause` replaces it."""
    lock_dirs = (lock_dir or runs.parent,)
    return RunSource(runs, run_id, lambda _p: _pipeline(), lock_dirs, pause or (lambda _s: None))


class CliUi:
    """One `sdlc ui` run by `cli.main` in a thread. `start` returns once the command reached
    `serve_forever`, that is after it printed its URL: an event, not a sleep (T-5)."""

    def __init__(self, monkeypatch: pytest.MonkeyPatch) -> None:
        self.ports: list[int] = []
        self.codes: list[int] = []
        self.servers: list[ui_server.UiServer] = []
        self._ready = threading.Event()
        real_make, real_serve = ui_server.make_server, ui_server.UiServer.serve_forever

        def make(source, port, github):
            self.ports.append(port)
            return real_make(source, 0, github)  # a free port; the asked one is recorded

        def serve(srv, poll_interval=0.5):
            self.servers.append(srv)
            self._ready.set()
            real_serve(srv, 0.05)

        monkeypatch.setattr(ui_server, "make_server", make)
        monkeypatch.setattr(ui_server.UiServer, "serve_forever", serve)

    def start(self, argv: list[str]) -> ui_server.UiServer:
        self._ready.clear()
        self.thread = threading.Thread(target=lambda: self.codes.append(cli.main(argv)))
        self.thread.daemon = True
        self.thread.start()
        assert self._ready.wait(30), "sdlc ui never reached serve_forever"
        return self.servers[-1]

    def stop(self) -> None:
        self.servers[-1].shutdown()
        self.thread.join(30)
        assert not self.thread.is_alive()


@pytest.fixture
def cli_ui(monkeypatch):
    return CliUi(monkeypatch)


# --------------------------------------------------------------------------- cli, selection


def test_ac1_cli_binds_localhost_prints_url_and_post_is_405(runs, cli_ui, capsys):
    srv = cli_ui.start(["--runs-dir", str(runs), "ui"])
    host, port = srv.server_address
    assert host == "127.0.0.1"
    assert f"at http://127.0.0.1:{port}/" in capsys.readouterr().out
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    for method in ("POST", "PUT", "DELETE", "PATCH"):
        conn.request(method, "/api/run")
        r = conn.getresponse()
        r.read()
        assert r.status == 405
        assert r.getheader("Allow") == "GET, HEAD"
    conn.close()
    cli_ui.stop()
    assert cli_ui.codes == [0]
    assert cli_ui.ports == [8765]  # the default port
    # `--runs-dir` on `ui` itself (the issue's synopsis); the lock beside it picks the run
    (runs.parent / "lock").write_text(json.dumps({"pid": os.getpid(), "run_id": OLD}))
    srv = cli_ui.start(["ui", "--runs-dir", str(runs), "--port", "9123"])
    conn = http.client.HTTPConnection("127.0.0.1", srv.server_address[1], timeout=10)
    conn.request("GET", "/api/run")
    r = conn.getresponse()
    assert r.status == 200 and json.loads(r.read())["header"]["run_id"] == OLD
    conn.close()
    cli_ui.stop()
    assert cli_ui.ports == [8765, 9123] and cli_ui.codes == [0, 0]


def test_ac1_run_choice(runs, serve):
    newest = _ids(runs)[-1]
    s = serve(_source(runs))
    assert s.get_json("/api/run")[1]["header"]["run_id"] == newest
    lock = runs.parent / "lock"
    lock.write_text(json.dumps({"pid": os.getpid(), "run_id": OLD}), encoding="utf-8")
    assert s.get_json("/api/run")[1]["header"]["run_id"] == OLD  # re-resolved per request
    lock.write_text(json.dumps({"pid": 2**30, "run_id": OLD}), encoding="utf-8")  # dead pid
    assert s.get_json("/api/run")[1]["header"]["run_id"] == newest
    lock.write_text(json.dumps({"pid": os.getpid(), "run_id": OLD}), encoding="utf-8")
    pinned = serve(_source(runs, newest))  # an explicit id wins over the lock
    assert pinned.get_json("/api/run")[1]["header"]["run_id"] == newest
    unknown = serve(_source(runs, "nope"))
    status, body = unknown.get_json("/api/run")
    assert status == 404 and "nope" in body["error"]
    tmp = runs.parent / "empty"
    tmp.mkdir()
    status, body = serve(_source(tmp)).get_json("/api/run")
    assert (status, body) == (404, {"error": "no runs"})


# --------------------------------------------------------------------------- run view


def test_ac2_ac6_run_view_mirrors_status_and_usage(runs, serve):
    newest = _ids(runs)[-1]
    state = RunState.model_validate_json((runs / newest / "state.json").read_text())
    from sdlc.core.state import backfill_usage

    state = backfill_usage(_pipeline(), state)
    status, v = serve(_source(runs)).get_json("/api/run")
    assert status == 200 and v["stale"] is False
    text = format_status(state, v["header"]["now"]).splitlines()
    h, b = v["header"], v["budget"]
    assert text[0].startswith(f"run {h['run_id']}  kind={h['kind']}  status={h['status']}")
    assert text[1] == (
        f"budget: spent ${b['spent']:.2f} reserved ${b['reserved']:.2f} of ${b['limit']:.2f}"
        f"{'  (exhausted)' if b['exhausted'] else ''}"
    )
    assert b["share"] == pytest.approx(b["spent"] / b["limit"])
    assert text[2] == h["usage_line"]
    for u in v["board"]:
        line = f"{u['scope']:<28} {u['stage']:<14} {u['status']:<10} {u['round']:>5}  "
        assert f"{line}{u['reason'] or ''}".rstrip() in text
    assert len(v["board"]) == len(state.units)
    rows = [
        {**dataclasses.asdict(r), "tokens": r.tokens}
        for r in aggregate(state_records(state), "agent")
    ]
    assert v["costs"]["by_agent"] == rows
    assert sum(r["cost_usd"] for r in v["costs"]["by_scope"]) == pytest.approx(
        v["costs"]["total"]["cost_usd"]
    )
    assert v["now"]["running"] == []
    assert all(s["epic"] is not None for s in v["board"] if s["scope"].startswith("story:"))
    assert v["epics"] == sorted(set(v["epics"]))


def test_ac3_ac4_links_epics_and_running_step(runs):
    newest = _ids(runs)[-1]
    state = RunState.model_validate_json((runs / newest / "state.json").read_text())
    scope = next(u.scope for u in state.units if u.scope.startswith("story:"))
    d = state.model_dump(mode="json")
    for sc in d["scopes"]:
        if sc["id"] == scope:
            sc["pr"] = 42
    d["escalations"] = [{"scope": scope, "reason": "stuck", "issue": 7}]
    last = dict(d["steps"][-1], seq=d["next_seq"], status="running", finished_at=None)
    last["usage"] = None
    d["steps"].append(last)
    state = RunState.model_validate(d)
    v = run_view(state, _pipeline(), "2099-01-01T00:00:00Z", "owner/repo")
    unit = next(u for u in v["board"] if u["scope"] == scope)
    assert unit["pr"] == 42
    assert unit["pr_url"] == "https://github.com/owner/repo/pull/42"
    assert unit["issue_url"] == "https://github.com/owner/repo/issues/7"
    assert [r["seq"] for r in v["now"]["running"]] == [last["seq"]]
    assert v["now"]["running"][0]["elapsed_s"] > 0
    assert run_view(state, None, None, None)["board"][0].get("pr_url") is None


def test_epic_of():
    assert epic_of("learn:epic-3", ()) == 3
    assert epic_of("story:12-1-terraform", ()) == 12
    assert epic_of("run", ()) is None
    assert epic_of("story:abc", ()) is None


# --------------------------------------------------------------------------- steps


def test_ac5_step_log_tail_outcome_and_questions(runs, serve):
    newest = _ids(runs)[-1]
    run_dir = runs / newest
    state = RunState.model_validate_json((run_dir / "state.json").read_text())
    rec = next(r for r in state.steps if r.outcome is not None and r.agent_role)
    log = run_dir / "steps" / f"{rec.seq}-{rec.scope}-{rec.step}.log"
    filler = "".join(f"line {i} " + "x" * 400 + "\n" for i in range(1000))
    result = json.dumps({"status": "done", "open_questions": ["which port?"]})
    log.write_text(f"$ claude -p\n\nprompt\n\n---\n{filler}{result}\n", encoding="utf-8")
    s = serve(_source(runs))
    status, v = s.get_json(f"/api/step/{rec.seq}")
    assert status == 200
    assert len(v["log"].splitlines()) <= TAIL_LINES
    assert len(v["log"].encode("utf-8")) <= TAIL_BYTES
    assert v["outcome"] == rec.outcome.value and v["cost"] == rec.cost
    assert v["open_questions"] == ["which port?"]
    assert v["log_missing"] is False
    fenced = f"{filler}Done.\n```json\n{result}\n```\n"  # prose ending in a fenced block
    log.write_text(f"$ claude -p\n\nprompt\n\n---\n{fenced}", encoding="utf-8")
    assert s.get_json(f"/api/step/{rec.seq}")[1]["open_questions"] == ["which port?"]

    def add_running(d):
        step = dict(d["steps"][-1], seq=d["next_seq"], status="running", finished_at=None)
        step["usage"] = None
        d["steps"].append(step)

    _edit(run_dir, add_running)
    seq = state.next_seq
    status, v = s.get_json(f"/api/step/{seq}")
    assert status == 200 and v["log"] == "" and v["log_missing"] is True
    assert v["status"] == "running"


def test_tail_limits(tmp_path):
    p = tmp_path / "x.log"
    p.write_text("".join(f"{i}\n" for i in range(500)), encoding="utf-8")
    out = tail(p)
    assert out is not None and out.splitlines()[0] == "300" and len(out.splitlines()) == 200
    assert tail(tmp_path / "missing.log") is None


# --------------------------------------------------------------------------- static files


def test_ac8_static_files_load_nothing_external():
    url = re.compile(r"""(?:https?:)?//[A-Za-z0-9]""")
    for name in ("index.html", "app.js", "style.css"):
        text = (STATIC / name).read_text(encoding="utf-8")
        assert "http://" not in text and "https://" not in text, name
        for ref in re.findall(r"""(?:src|href)\s*=\s*["']([^"']*)["']""", text):
            assert not url.match(ref), (name, ref)
        for ref in re.findall(r"""url\(\s*["']?([^"')]*)""", text):
            assert not url.match(ref), (name, ref)
        assert "innerHTML" not in text and "outerHTML" not in text
        assert "insertAdjacentHTML" not in text and "document.write" not in text
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    refs = re.findall(r"""(?:src|href)\s*=\s*["']([^"']*)["']""", html)
    assert refs and all(r.startswith("/static/") for r in refs)
    assert "<script>" not in html and "style=" not in html  # CSP: nothing inline


# --------------------------------------------------------------------------- torn state


def test_ac10_torn_state_never_errors_after_a_good_read(runs, serve):
    """The writer is mid-write (a third of the file) at every read: each request is retried
    READ_TRIES times, then answered with the last good view, never an error."""
    newest = _ids(runs)[-1]
    path = runs / newest / "state.json"
    good = path.read_bytes()
    pauses: list[float] = []
    s = serve(_source(runs, newest, pause=pauses.append))
    assert s.get_json("/api/run")[0] == 200 and pauses == []
    path.write_bytes(good[: len(good) // 3])  # non-atomic write, truncated mid-way
    for _ in range(3):
        status, body = s.get_json("/api/run")
        assert status == 200 and body["stale"] is True, body
    assert pauses == [ui_server.READ_PAUSE_S] * (3 * (ui_server.READ_TRIES - 1))


def test_ac10_no_good_read_is_503(runs, serve):
    newest = _ids(runs)[-1]
    (runs / newest / "state.json").write_text("{ torn", encoding="utf-8")
    status, body = serve(_source(runs, newest)).get_json("/api/run")
    assert status == 503 and body == {"error": "waiting for state.json"}


# --------------------------------------------------------------------------- AC-6..AC-10


@pytest.mark.parametrize(
    "path",
    [
        "/../x",
        "/static/../cli.py",
        "//etc/passwd",
        "/static/%2e%2e/cli.py",
        "/%2e%2e/%2e%2e/etc/passwd",
        "/api/step/abc",
        "/api/step/999999",
        "/api/step/-1",
        "/static/view.py",
        "/static/",
        "/state.json",
    ],
)
def test_ac9_bad_paths_are_404(runs, serve, path):
    r, _ = serve(_source(runs)).request("GET", path)
    assert r.status == 404


def test_ac9_step_log_path_stays_in_steps_dir(runs, serve):
    newest = _ids(runs)[-1]

    def evil(d):
        d["steps"][0]["scope"] = "../../../x"

    _edit(runs / newest, evil)
    seq = RunState.model_validate_json((runs / newest / "state.json").read_text()).steps[0].seq
    r, _ = serve(_source(runs)).request("GET", f"/api/step/{seq}")
    assert r.status == 404


def test_ac1_dns_rebinding_host_is_400(runs, serve):
    s = serve(_source(runs))
    for host in (f"evil.example:{s.port}", "127.0.0.1", "localhost:1"):
        r, _ = s.request("GET", "/api/run", host=host)
        assert r.status == 400
    r, _ = s.request("GET", "/api/run", host=f"localhost:{s.port}")
    assert r.status == 200


def test_ac8_headers_static_files_and_head(runs, serve):
    s = serve(_source(runs))
    for path, ctype in (
        ("/", "text/html"),
        ("/static/app.js", "text/javascript"),
        ("/static/style.css", "text/css"),
        ("/api/run", "application/json"),
    ):
        r, body = s.request("GET", path)
        assert r.status == 200 and body
        assert r.getheader("Content-Type").startswith(ctype)
        assert (
            r.getheader("Content-Security-Policy") == "default-src 'self'; frame-ancestors 'none'"
        )
        assert r.getheader("X-Content-Type-Options") == "nosniff"
        r, body = s.request("HEAD", path)
        assert r.status == 200 and body == b""


def test_ac9_server_never_writes_the_runs_dir(runs, serve):
    lock = runs.parent / "lock"
    lock.write_text(json.dumps({"pid": os.getpid(), "run_id": OLD}), encoding="utf-8")

    def snapshot():
        return {
            p: (p.stat().st_mtime_ns, p.stat().st_size)
            for p in runs.parent.rglob("*")
            if p.is_file()
        }

    before = snapshot()
    s = serve(_source(runs))
    s.get_json("/api/run")
    s.get_json("/api/step/1")
    assert snapshot() == before


def test_github_slug(monkeypatch, tmp_path):
    class R:
        def __init__(self, out):
            self.stdout = out

    for out, want in (
        ("https://github.com/o/r.git\n", "o/r"),
        ("git@github.com:o/r.git", "o/r"),
        ("https://gitlab.com/o/r.git", None),
        ("https://github.com/o/r/../../x", None),
    ):
        monkeypatch.setattr(ui_server.subprocess, "run", lambda *a, _o=out, **k: R(_o))
        assert ui_server.github_slug(tmp_path) == want


# --------------------------------------------------------------------------- AC-7: polling


def test_ac7_polls_at_most_every_5s_and_keeps_selection_in_the_hash():
    js = (STATIC / "app.js").read_text(encoding="utf-8")
    poll = int(re.search(r"POLL_MS\s*=\s*(\d+)", js).group(1))
    assert poll >= 5000
    assert "setInterval(tick, POLL_MS)" in js
    assert "location.reload" not in js  # no full reload
    assert "location.hash" in js and "history.replaceState" in js  # step and filters survive


def test_ac10_torn_after_a_good_read_serves_the_last_good_view_as_stale(runs, serve):
    newest = _ids(runs)[-1]
    s = serve(_source(runs, newest))
    assert s.get_json("/api/run")[1]["stale"] is False
    (runs / newest / "state.json").write_text('{"run_id": "torn', encoding="utf-8")
    status, v = s.get_json("/api/run")
    assert status == 200 and v["stale"] is True and v["header"]["run_id"] == newest


@pytest.mark.parametrize("case", ["limit", "exceeded", "paused", "pausing"])
def test_ac2_limit_and_pause_lines_match_format_status(runs, case):
    newest = _ids(runs)[-1]
    d = json.loads((runs / newest / "state.json").read_text())
    now = "2026-12-07T10:00:00Z"
    if case == "limit":
        d.update(resume_at="2026-12-07T11:00:00Z", limit_episode_start="2026-12-07T09:00:00Z")
    elif case == "exceeded":
        d.update(limit_exceeded=True)
    elif case == "paused":
        d.update(status="paused", paused_at="2026-12-07T09:30:00Z", pause_kind="stop")
    else:
        d.update(status="running", pause_requested_at="2026-12-07T09:59:00Z")
        d["steps"][-1] = dict(d["steps"][-1], status="running", finished_at=None, usage=None)
    state = RunState.model_validate(d)
    h = run_view(state, _pipeline(), now, None)["header"]
    text = format_status(state, now).splitlines()
    line = h["limit_line"] if case in ("limit", "exceeded") else h["pause_line"]
    assert line is not None and line in text


# --------------------------------------------------------------------------- QA round 1 (T-1)


def _add_running(run_dir: Path, pick=lambda s: s.get("agent_role")) -> dict:
    """Append a running copy of the last agent step to the run's state; return it."""
    out: dict = {}

    def change(d):
        base = next(s for s in reversed(d["steps"]) if pick(s))
        step = dict(base, seq=d["next_seq"], status="running", finished_at=None, outcome=None)
        step["usage"] = None
        step["started_at"] = "2026-12-07T09:00:00Z"
        d["steps"].append(step)
        d["next_seq"] += 1
        out.update(step)

    _edit(run_dir, change)
    return out


@pytest.mark.parametrize("method", ["OPTIONS", "TRACE", "PUT", "DELETE"])
def test_ac1_other_methods_are_405_on_every_path(runs, serve, method):
    s = serve(_source(runs))
    for path in ("/", "/api/run", "/api/step/1", "/static/app.js", "/nope"):
        r, _ = s.request(method, path)
        assert r.status == 405, (method, path)
        assert r.getheader("Allow") == "GET, HEAD"


def test_ac1_make_server_binds_127_0_0_1_only(runs):
    srv = make_server(_source(runs), 0, None)
    try:
        assert srv.server_address[0] == "127.0.0.1"
    finally:
        srv.server_close()


def test_ac1_cli_positional_run_id_is_served(runs, cli_ui, capsys):
    port = cli_ui.start(["ui", OLD, "--runs-dir", str(runs)]).server_address[1]
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    conn.request("GET", "/api/run")
    r = conn.getresponse()
    assert r.status == 200 and json.loads(r.read())["header"]["run_id"] == OLD
    conn.close()
    cli_ui.stop()
    assert cli_ui.codes == [0]
    assert f"serving run {OLD} at http://127.0.0.1:{port}/" in capsys.readouterr().out


def test_ac2_header_carries_exit_code_and_pause_fields(runs, serve):
    newest = _ids(runs)[-1]
    _edit(
        runs / newest,
        lambda d: d.update(
            status="paused", exit_code=0, paused_at="2026-12-07T09:30:00Z", pause_kind="pause"
        ),
    )
    h = serve(_source(runs)).get_json("/api/run")[1]["header"]
    assert h["exit_code"] == 0 and h["status"] == "paused"
    assert h["pause_line"] == "paused at 2026-12-07T09:30:00Z (pause)"


def test_ac3_board_groups_by_status_and_filters_by_epic_and_status():
    js = (STATIC / "app.js").read_text(encoding="utf-8")
    order = re.search(r"const ORDER = \[([^\]]*)\]", js).group(1)
    assert [s.strip(' "') for s in order.split(",")] == [
        "running",
        "pending",
        "blocked",
        "escalated",
        "passed",
    ]
    assert "one group per status" in js
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert 'id="filter-epic"' in html and 'id="filter-status"' in html
    for col in ("Epic", "Round", "PR", "Issue", "Reason"):
        assert f"<th>{col}</th>" in html
    # filters apply to the board and the step list; links only to github.com over https
    assert "v.board.filter(matches)" in js and "v.steps.filter(matches)" in js
    assert 'u.hostname !== "github.com"' in js and 'u.protocol !== "https:"' in js


def test_ac3_board_lists_every_unit_with_its_status_epic_and_reason(runs):
    newest = _ids(runs)[-1]
    d = json.loads((runs / newest / "state.json").read_text())
    statuses = ["running", "pending", "blocked", "escalated", "passed"]
    stories = [u for u in d["units"] if u["scope"].startswith("story:")]
    for u, st in zip(stories, statuses, strict=False):
        u["status"], u["reason"] = st, f"why {st}"
    state = RunState.model_validate(d)
    v = run_view(state, _pipeline(), None, "owner/repo")
    assert [(u["scope"], u["stage"]) for u in v["board"]] == [
        (u.scope, u.stage) for u in state.units
    ]
    got = {u["status"] for u in v["board"]}
    assert set(statuses[: len(stories)]) <= got
    for u in v["board"]:
        if u["scope"].startswith("story:"):
            assert isinstance(u["epic"], int)
        assert "round" in u and "reason" in u
    waiting = {(w["scope"], w["status"]) for w in v["now"]["waiting"]}
    assert all(w[1] in ("pending", "blocked", "escalated") for w in waiting)


def test_ac4_now_panel_running_step_fields(runs, serve):
    newest = _ids(runs)[-1]
    step = _add_running(runs / newest)
    v = serve(_source(runs)).get_json("/api/run")[1]
    (r,) = v["now"]["running"]
    assert r["seq"] == step["seq"] and r["scope"] == step["scope"] and r["step"] == step["step"]
    assert re.fullmatch(r"[A-Z][a-z]+ \([A-Za-z &]+\)", r["agent_role"])  # Name (Position)
    pipe = _pipeline()
    stage = pipe.stage(step["stage"])
    want_model = stage.limits_for(stage.step(step["step"]), pipe.settings).model
    assert r["model"] == want_model  # no usage yet: the pipeline's model
    assert r["started_at"] == "2026-12-07T09:00:00Z"
    assert isinstance(r["elapsed_s"], int) and r["elapsed_s"] > 0
    assert r["cap"] == step["cap"] and isinstance(r["cap"], float | int)
    js = (STATIC / "app.js").read_text(encoding="utf-8")
    assert '", cap " + money(r.cap)' in js and "r.agent_role" in js and "r.elapsed_s" in js


def test_ac5_running_step_log_is_reread_on_every_poll(runs, serve):
    newest = _ids(runs)[-1]
    run_dir = runs / newest
    step = _add_running(run_dir)
    log = run_dir / "steps" / f"{step['seq']}-{step['scope']}-{step['step']}.log"
    log.write_text("first line\n", encoding="utf-8")
    s = serve(_source(runs))
    v = s.get_json(f"/api/step/{step['seq']}")[1]
    assert v["status"] == "running" and v["log"] == "first line\n"
    with log.open("a", encoding="utf-8") as f:
        f.write("second line\n")
    v = s.get_json(f"/api/step/{step['seq']}")[1]
    assert v["log"].endswith("second line\n") and v["log_missing"] is False
    js = (STATIC / "app.js").read_text(encoding="utf-8")
    assert "function tick() { refreshRun(); refreshStep(); }" in js


def test_ac5_tail_cuts_to_64kb_when_lines_are_long(tmp_path):
    p = tmp_path / "long.log"
    p.write_text("".join("y" * 1000 + "\n" for _ in range(150)), encoding="utf-8")
    out = tail(p)
    assert out is not None
    assert len(out.encode("utf-8")) <= TAIL_BYTES and len(out.splitlines()) <= TAIL_LINES
    assert all(line == "y" * 1000 for line in out.splitlines())  # no half line at the top


def test_ac6_costs_match_sdlc_usage_by_agent_cli(runs, serve, capsys):
    newest = _ids(runs)[-1]
    v = serve(_source(runs, newest)).get_json("/api/run")[1]
    capsys.readouterr()
    assert cli.main(["--runs-dir", str(runs), "usage", newest, "--by", "agent"]) == 0
    out = capsys.readouterr().out
    t = v["costs"]["total"]
    assert f"total: {t['attempts']} attempts, {t['tokens']} tokens, ${t['cost_usd']:.2f}" in out
    for row in v["costs"]["by_agent"]:
        assert row["key"] in out
    assert sum(r["attempts"] for r in v["costs"]["by_agent"]) == t["attempts"]
    scopes = {r["key"] for r in v["costs"]["by_scope"]}
    assert any(sc.startswith("story:") for sc in scopes)  # by story
    assert sum(r["attempts"] for r in v["costs"]["by_scope"]) == t["attempts"]


def test_ac8_ui_imports_only_stdlib_and_existing_dependencies():
    import ast
    import sys

    allowed = set(sys.stdlib_module_names) | {"__future__", "sdlc", "pydantic", "yaml"}
    for py in (STATIC.parent).glob("*.py"):
        tree = ast.parse(py.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                names = [a.name for a in node.names]
            elif isinstance(node, ast.ImportFrom) and node.level == 0:
                names = [node.module or ""]
            else:
                continue
            for n in names:
                assert n.split(".")[0] in allowed, (py.name, n)


def test_ac8_static_files_are_served_from_the_package(runs, serve):
    s = serve(_source(runs))
    for path, name in (
        ("/", "index.html"),
        ("/static/app.js", "app.js"),
        ("/static/style.css", "style.css"),
    ):
        r, body = s.request("GET", path)
        assert r.status == 200 and body == (STATIC / name).read_bytes()


@pytest.mark.parametrize(
    "path",
    [
        "/etc/passwd",
        "/static//etc/passwd",
        "/static/../../pyproject.toml",
        "/api/../state.json",
        "/api/run/../../x",
        "/steps/1-x.log",
        "/usage.jsonl",
        "/lock",
    ],
)
def test_ac9_absolute_and_run_dir_file_paths_are_404(runs, serve, path):
    r, body = serve(_source(runs)).request("GET", path)
    assert r.status == 404 and b"root:" not in body


def test_ac9_symlinked_step_log_outside_run_dir_is_404(runs, serve, tmp_path):
    newest = _ids(runs)[-1]
    run_dir = runs / newest
    rec = RunState.model_validate_json((run_dir / "state.json").read_text()).steps[0]
    secret = tmp_path / "outside.txt"
    secret.write_text("TOP-SECRET-OUTSIDE\n", encoding="utf-8")
    log = run_dir / "steps" / f"{rec.seq}-{rec.scope}-{rec.step}.log"
    log.unlink(missing_ok=True)
    log.symlink_to(secret)
    r, body = serve(_source(runs)).request("GET", f"/api/step/{rec.seq}")
    assert r.status == 404 and b"TOP-SECRET-OUTSIDE" not in body


def test_ac9_run_id_outside_runs_dir_is_404(runs, serve):
    for run_id in ("..", "../runs", "/etc", f"{_ids(runs)[-1]}/.."):
        status, _ = serve(_source(runs, run_id)).get_json("/api/run")
        assert status == 404, run_id


def test_ac9_no_environment_or_settings_in_any_response(runs, serve, monkeypatch):
    canary = "UI-CANARY-" + "7f3a"
    monkeypatch.setenv("SDLC_UI_TEST_CANARY", canary)
    newest = _ids(runs)[-1]
    rec = RunState.model_validate_json((runs / newest / "state.json").read_text()).steps[-1]
    (runs / newest / "settings.json").write_text(json.dumps({"k": canary}), encoding="utf-8")
    s = serve(_source(runs))
    for path in (
        "/",
        "/static/app.js",
        "/api/run",
        f"/api/step/{rec.seq}",
        "/settings.json",
        f"/{newest}/settings.json",
    ):
        _, body = s.request("GET", path)
        assert canary.encode() not in body, path
    _, body = s.request("GET", "/api/run")
    assert str(REPO).encode() not in body  # no worktree or repo paths leak


def test_ac9_step_json_has_only_record_fields_and_log(runs, serve):
    newest = _ids(runs)[-1]
    rec = RunState.model_validate_json((runs / newest / "state.json").read_text()).steps[-1]
    v = serve(_source(runs)).get_json(f"/api/step/{rec.seq}")[1]
    assert set(v) == {
        "seq",
        "scope",
        "stage",
        "step",
        "round",
        "status",
        "outcome",
        "cost",
        "cap",
        "agent_role",
        "started_at",
        "finished_at",
        "reason",
        "epic",
        "status_value",
        "interrupted",
        "model",
        "log",
        "log_missing",
        "open_questions",
        "run_id",
        "stale",
    }


def test_ac10_partly_written_state_then_completed_is_served_fresh(runs, serve):
    """A first-ever read that meets a torn state.json retries until the writer finishes: the
    writer completes the file during the second pause (injected, so no real wait, T-5)."""
    newest = _ids(runs)[-1]
    path = runs / newest / "state.json"
    good = path.read_bytes()
    path.write_bytes(good[: len(good) // 2])
    pauses: list[float] = []

    def pause(seconds: float) -> None:
        pauses.append(seconds)
        if len(pauses) == 2:
            path.write_bytes(good)

    status, v = serve(_source(runs, newest, pause=pause)).get_json("/api/run")
    assert status == 200 and v["stale"] is False and v["header"]["run_id"] == newest
    assert pauses == [ui_server.READ_PAUSE_S] * 2


def test_ac11_dry_run_still_exits_0(template):
    assert _ids(template)  # the module fixture ran `sdlc run --dry-run` to exit 0


def test_ac9_internal_error_body_names_no_path(runs, serve, monkeypatch):
    """An unexpected error answers 500 with the error class only, never its message (an
    OSError message carries absolute paths outside the run dir)."""

    def boom(*_a, **_k):
        raise OSError(2, "No such file", "/Users/someone/.secret/outside")

    monkeypatch.setattr(ui_server, "run_view", boom)
    status, body = serve(_source(runs)).get_json("/api/run")
    assert status == 500 and body == {"error": "internal error (FileNotFoundError)"}

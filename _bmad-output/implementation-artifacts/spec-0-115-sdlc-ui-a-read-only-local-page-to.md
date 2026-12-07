---
title: 'sdlc ui: a read-only local page to follow a run (issue #115)'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '58bf45d7c25c9a97e70dc8dea86f8b9964082ac5'
review_loop_iteration: 0
followup_review_recommended: true
context: []
warnings: ['oversized']
deferred:
  - summary: >-
      A running step shows no log: the orchestrator writes steps/<seq>-<scope>-<step>.log only when the step ends.
    evidence: |-
      app/loop.py writes the .log after `claude.run` returns (around L1054). The page polls the log every 5 s and shows it as soon as it exists; live output needs the loop to stream a log while the step runs, a change to app/loop.py and the claude adapter outside this story's page.
    location: >-
      orchestrator/src/sdlc/app/loop.py:1054
    severity: medium
  - summary: >-
      app.js behaviour (filters, grouping, hash, safeLink) is tested only by text checks; the orchestrator has no JS test harness.
    evidence: |-
      tests/test_ui.py checks app.js text (poll interval, hash, no innerHTML); node --check passes. A JS runtime in CI would be a new tool.
    location: >-
      orchestrator/src/sdlc/ui/static/app.js
    severity: low
  - summary: >-
      A stale lock file whose pid the OS reused makes the page show that lock's run instead of the newest.
    evidence: |-
      The UI must not flock (it would take the lock), so a live pid is the only check. Settled by cross-checking that the run's status is running.
    location: >-
      orchestrator/src/sdlc/ui/server.py:lock_run
    severity: low (unverified)
  - summary: >-
      /api/run returns every step on every poll; very long runs grow the payload without a cap.
    evidence: |-
      run_view lists all state.steps; harmless at today's run sizes (hundreds of steps).
    location: >-
      orchestrator/src/sdlc/ui/view.py:run_view
    severity: low
---

<intent-contract>

## Intent

**Problem:** Following a run takes `sdlc status`, step log files, the `nohup` log, GitHub and `sdlc usage` side by side; there is no single view of which stories are where, what agent runs now, why something waits and what it costs.

**Approach:** Add `sdlc ui [<run-id>] [--port N]` (global `--runs-dir` applies): a stdlib `http.server` bound to 127.0.0.1 that serves one packaged HTML/CSS/JS page and two read-only JSON endpoints built from `state.json`, `steps/*.log` and the lock file. The page polls every 5 s and keeps its selection and filters.

## Boundaries & Constraints

**Always:** bind 127.0.0.1 only; GET and HEAD only (others 405); read files, never write or `flock` anything; serve only the three packaged static files, `/api/run` and `/api/step/<seq>`; the step log path comes from the matching `StepRecord` (`steps/{seq}-{scope}-{step}.log`) and is checked to resolve inside `<run>/steps/`; untrusted text reaches the DOM only through `textContent`; responses carry a CSP `default-src 'self'` and `X-Content-Type-Options: nosniff`; a request whose `Host` is not `127.0.0.1:<port>` or `localhost:<port>` gets 400 (DNS rebinding).

**Never:** start/pause/resume/stop a run; authentication; remote access; any dependency beyond the stdlib, pydantic and pyyaml; any external URL loaded by the page (links to github.com are plain anchors, not loaded resources); serving worktree files, the environment, settings or the pipeline file.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Run choice | run id given | that run | unknown id: `/api/run` 404 JSON |
| Run choice | no id, lock file names a live pid's run | the lock's run (re-resolved each request) | — |
| Run choice | no id, no live lock | newest run in runs dir | no runs: 404 JSON `no runs` |
| Torn state | `state.json` partly written | retry up to 10 × 50 ms; then last good view with `stale: true` | no good view yet: 503 JSON, page keeps polling, shows "waiting for state.json" |
| Bad path | `/../x`, `/static/../cli.py`, `//etc/passwd`, `%2e%2e`, `/api/step/abc`, unknown seq | 404 | — |
| Method | POST/PUT/DELETE/PATCH | 405 with `Allow: GET, HEAD` | — |
| Running step | log not written yet | `log: ""`, `log_missing: true` | — |

</intent-contract>

## Code Map

- `orchestrator/src/sdlc/cli.py` -- `_parser()` add `ui` subcommand; `_dispatch` route; `_pipeline_for` (L743) passed into the server as the backfill pipeline (same as `sdlc usage`); `RepoLock._info` reads lock JSON; `_alive(pid)` (L505); `_running` uses `_try_flock` -- must NOT be used (it takes the lock).
- `orchestrator/src/sdlc/app/loop.py` -- `format_status` (L1645): header fields/semantics to mirror; `PAUSE_FILE`, `read_pause_request`; step log/json written at end of step (L1040-1056), so a running step has no log yet.
- `orchestrator/src/sdlc/store.py` -- `list_runs` (sorted run ids, newest last); `RunStore.load` not used (no retry); read `state.json` directly and `RunState.model_validate_json` + `backfill_usage`.
- `orchestrator/src/sdlc/core/models.py` -- `RunState`, `Unit`, `Scope.pr`, `Escalation.issue`, `StepRecord` (seq, scope, stage, step, status, cap, started_at, finished_at, outcome, cost, reason, agent_role, usage.model), `Story.epic`, `Stage.limits_for` for a running step's model.
- `orchestrator/src/sdlc/core/usage.py` -- `state_records`, `aggregate(records, "agent")`, `totals(records, key)`: reuse so totals match `sdlc usage --by agent`.
- `orchestrator/src/sdlc/core/text.py` -- `result_json` to pull `open_questions` from the log tail.
- `orchestrator/pyproject.toml` -- uv_build packages every file under `src/sdlc/`, so static files ship without changes.

## Tasks & Acceptance

**Execution:**
- `orchestrator/src/sdlc/ui/view.py` -- pure functions: `run_view(state, pipeline, now, github)` -> dict (header, budget with share, board units with epic/pr/issue, now panel, steps list, costs by agent and by story scope, epics list); `step_view(record, log_tail)`; `tail(path)` (last 64 KB, last 200 lines); `epic_of(scope, stories)`.
- `orchestrator/src/sdlc/ui/server.py` -- `RunSource` (runs dir, pinned run id, pipeline_for; `select()`, `read_state()` with retry and last-good cache), `make_server(source, port, github)` -> `ThreadingHTTPServer`, handler with routing, 404/405/400, headers; `github_slug(repo)` from `git remote get-url origin`.
- `orchestrator/src/sdlc/ui/static/index.html`, `app.js`, `style.css` -- page; poll `/api/run` every 5 s and the selected step; state in `location.hash` (`step`, `epic`, `status`).
- `orchestrator/src/sdlc/cli.py` -- `ui` subcommand, print `sdlc ui: serving run … at http://127.0.0.1:<port>/`, serve until Ctrl-C (exit 0).
- `orchestrator/tests/test_ui.py` -- AC-1..AC-10 against a fixture run dir and a server on port 0 in a thread.

**Acceptance Criteria:**
- Given a fixture runs dir, when `sdlc ui` starts, then it binds 127.0.0.1, prints its URL, serves the lock's live run else the newest (an explicit run id wins), and POST gets 405.
- Given a run, when `/api/run` is read, then header, budget, board, Now panel and cost totals equal what `format_status` and `aggregate(...,"agent")` give.
- Given a running and a finished step, when `/api/step/<seq>` is read, then the log tail is ≤200 lines and ≤64 KB, and the finished one carries outcome, cost and open questions.
- Given the static files, when scanned, then they reference no `http(s)://` or `//` resource URL and the HTML loads only `/static/*`.
- Given a writer thread rewriting `state.json` non-atomically, when the server is polled, then no response is an error once one good read happened.
- `sdlc run --dry-run` exits 0 and the whole suite passes.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 34 findings — high 0, medium 9, low 13, false 8, maybe-false 4
- findings:
  - `[medium]` `[patch]` blind: a None pipeline (torn read in `_pipeline_for`) was cached for the server's life — `RunSource.pipeline` now retries while the cached value is None.
  - `[low]` `[patch]` blind: limit/pause lines copy `format_status` with no tie — new parametrized test compares them with `format_status` for limit, exceeded, paused and pausing.
  - `[medium]` `[patch]` blind: AC-2 test skipped limit/pause lines — same new test.
  - `[false]` `[reject]` blind: read open questions from steps/*.json — the step .json excludes `result` (loop.py L1043, claude.py drops it from `raw`), so the log is the only source.
  - `[low]` `[patch]` blind: step panel had no model/epic for running steps — `step_view` takes the pipeline and stories and reuses `_model`/`epic_of`.
  - `[medium]` `[patch]` blind: step panel could show a step of another run — `/api/step` returns `run_id`; app.js clears the selection when the run changes and ignores a mismatched response.
  - `[false]` `[reject]` blind: port in use gives a traceback — `_dispatch` catches `OSError` and prints `sdlc: error: ...`.
  - `[medium]` `[patch]` blind: unexpected errors dropped the request — catch-all 500 JSON in `do_GET`.
  - `[low]` `[patch]` blind: log redraw every poll lost scroll/selection — the log text is only replaced when it changed.
  - `[low]` `[defer]` blind: steps list unbounded — deferred.
  - `[low]` `[patch]` blind: page could be framed — CSP adds `frame-ancestors 'none'`.
  - `[low]` `[reject]` blind: CLI test timing — 2 s wait for a local bind is ample; adding events adds complexity for a rare flake.
  - `[false]` `[reject]` blind: budget share ignores reserved — AC-2 asks for share of the limit as `sdlc status` prints (spent of limit); reserved is shown beside it.
  - `[medium]` `[patch]` edge: catch-all 500 (same as above).
  - `[low]` `[patch]` edge: `tail` raised on PermissionError — catches `OSError`.
  - `[low]` `[patch]` edge: one long last line tailed to empty — drops the cut first line only when more than one line remains.
  - `[low]` `[patch]` edge: pid beyond C int raised OverflowError — caught in `_alive`.
  - `[maybe-false]` `[defer]` edge: pid reuse of a stale lock — deferred (low, unverified).
  - `[medium]` `[patch]` edge: None pipeline cached (same as above).
  - `[medium]` `[patch]` edge: step from a different run (same as above).
  - `[low]` `[reject]` edge: hash filter value not in options — `syncOptions` already shows "all" and the next user change rewrites the hash; rare and cosmetic.
  - `[maybe-false]` `[reject]` edge: refreshStep race overwriting a newer selection — now guarded: a response is rendered only when its seq equals the current selection.
  - `[low]` `[patch]` edge: escalation without issue hid an earlier issue — `issues` skips None.
  - `[low]` `[reject]` edge: unknown methods (PROPFIND) get the stdlib 501 without headers — every standard non-GET/HEAD method gets 405; exotic verbs are not a page surface.
  - `[medium]` `[patch]` gap: limit/pause lines untested (same new test).
  - `[medium]` `[patch]` gap: stale fallback untested — `test_ac10_torn_after_a_good_read_serves_the_last_good_view_as_stale`.
  - `[medium]` `[patch]` gap: CLI lock-dir choice untested — the CLI test now writes a lock and checks `/api/run` serves it, via `ui --runs-dir`.
  - `[low]` `[defer]` gap: app.js only text-tested — deferred (no JS harness).
  - `[maybe-false]` `[false]` gap other: `_model` only catches KeyError — `Pipeline.stage`/`Stage.step` raise KeyError (models.py L159); `limits_for` does not raise; and the new 500 catch-all covers the rest.
  - `[low]` `[patch]` gap other: one issue per scope on the board (same as escalation fix; the Now panel lists every escalation).
  - `[false]` `[reject]` intent R1: run order — explicit id wins, documented assumption (literal order never reaches the given id).
  - `[medium]` `[patch]` intent R2: `--runs-dir` only global — added on `ui` with `argparse.SUPPRESS` so the global one still works.
  - `[medium]` `[patch]` intent R4/R5: board not grouped by status, Now panel lacked start time and cap — app.js sorts the board in running, pending, blocked, escalated, passed order with a heading row per status, and the Now line shows start time and cap.
  - `[maybe-false]` `[defer]` intent R6: running steps show no log — deferred (the loop writes the log at step end).

## Design Notes

AC-1's run order ("the lock, else the newest, else the run id given") would never reach the given id; the explicit id wins, else the lock's live run, else the newest (assumption). Without an id the run is re-resolved per request so a new run appears. The lock record is read as JSON and trusted only with a live pid; no `flock` (that would take the lock). "By story" groups records by scope (`story:<key>`, `learn:<key>`, …) with `totals`. Epic = `Story.epic` for a known key, else the leading integer of the key (`learn:epic-3` -> 3), else none.

## Verification

**Commands:**
- `cd orchestrator && uv run pytest -q` -- all pass
- `cd orchestrator && uv run ruff check && uv run ruff format --check` -- clean
- `cd orchestrator && uv run sdlc run --dry-run` -- exit 0

## Auto Run Result

Status: done

**Summary:** `sdlc ui [<run-id>] [--port N] [--runs-dir DIR]` serves a read-only page on 127.0.0.1 (default 8765) built from `state.json`, `steps/*.log` and the lock file: run header and budget as `sdlc status` prints them, a story board grouped by status with epic and status filters and GitHub PR/issue links, a Now panel, step log tails with outcome, cost and open questions, and cost tables by agent (same aggregator as `sdlc usage --by agent`) and by scope. It never writes or locks anything.

**Files:**
- `orchestrator/src/sdlc/cli.py` -- `ui` subcommand (`UI_PORT = 8765`, `--port`, `--runs-dir`), `_ui` serving until Ctrl-C.
- `orchestrator/src/sdlc/ui/server.py` -- `RunSource` (run choice, torn-read retry, last-good cache), `Handler` (GET/HEAD only, Host check, CSP, 404/405/500/503), `github_slug`.
- `orchestrator/src/sdlc/ui/view.py` -- pure JSON views: `run_view`, `step_view`, `tail`, `epic_of`.
- `orchestrator/src/sdlc/ui/static/{index.html,app.js,style.css}` -- the page; polls every 5 s; selection and filters in the URL hash.
- `orchestrator/tests/test_ui.py` -- 32 tests over a real dry-run run dir.

**Review:** 34 findings: 22 patched (all listed in the triage log), 4 deferred (live log of running steps, JS harness, pid reuse, unbounded steps list), 8 rejected with reasons in the triage log. Patched by verdict: medium 9 entries (7 distinct), low 9.

**Follow-up review:** recommended — more than one medium was patched, and the patched app.js rendering (grouped board, run-change reset) was checked only by `node --check` and text tests, never in a browser.

**Verification:** `uv run pytest -q` 513 passed, 1 skipped; `ruff check` and `ruff format --check` clean; `uv run sdlc run --dry-run` exit 0; manual curl against a dry-run: `/` 200, `/api/run` JSON, POST 405, `/static/../cli.py` 404.

**Residual risks:** a running step has no log until it ends (the loop writes it then); the page itself is not browser-tested.

### Round 2 (review feedback)

- CR-1 (T-5): the UI tests no longer sleep or wait on the clock. `RunSource` takes an injected `pause` (default `time.sleep`) for its state.json retries; tests pass a recorder that never waits, and the torn-write tests complete or keep the file torn inside that pause. The `sdlc ui` CLI tests wait on an event set when the command reaches `serve_forever`, which runs after the URL is printed.
- CL-1 / SEC-1 (S-11): a 500 answers `internal error (<ExceptionClass>)` only, never the message (paths); test `test_ac9_internal_error_body_names_no_path`.
- CL-3 (C-10): `PipelineFor` is imported from `sdlc.store`.
- CL-4: the second cost table is titled "Costs by story and scope".
- CL-2 not changed: `pipeline_for` returns None both for a torn read and for a run with no loadable pipeline, so it cannot tell them apart; re-trying a None costs one small YAML parse per 5 s poll.
- Verified: `uv run pytest -q` 543 passed, 1 skipped; ruff check and format clean; `sdlc run --dry-run` exit 0.

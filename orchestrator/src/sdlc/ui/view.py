"""The JSON views of `sdlc ui` (issue #115): pure functions over a run state and a log tail.

The header, budget, board and Now panel mirror `format_status`; the cost totals come from the
one usage aggregator (`core/usage.py`), so they equal `sdlc usage --by agent`.
"""

from __future__ import annotations

import dataclasses
import re
from collections.abc import Iterable, Sequence
from datetime import datetime
from pathlib import Path
from typing import Any

from sdlc.core.models import Pipeline, RunState, StepRecord, Story, UsageRecord
from sdlc.core.proposals import owner_review_lines
from sdlc.core.text import result_json
from sdlc.core.usage import UsageRow, aggregate, state_records, status_line, totals

TAIL_BYTES = 64 * 1024
TAIL_LINES = 200
_EPIC = re.compile(r"(?:epic-)?(\d+)")


def epic_of(scope: str, stories: Sequence[Story]) -> int | None:
    """`Story.epic` for a known story key, else the key's leading integer (`learn:epic-3` -> 3),
    else None (`run`)."""
    key = scope.split(":", 1)[1] if ":" in scope else ""
    if not key:
        return None
    for s in stories:
        if s.key == key:
            return s.epic
    m = _EPIC.match(key)
    return int(m.group(1)) if m else None


def tail(path: Path) -> str | None:
    """The last 200 lines of the file, at most 64 KB of it; None when it does not exist."""
    try:
        with path.open("rb") as f:
            size = f.seek(0, 2)
            start = max(0, size - TAIL_BYTES)
            f.seek(start)
            data = f.read(TAIL_BYTES)
    except OSError:
        return None
    text = data.decode("utf-8", errors="replace")
    lines = text.splitlines(keepends=True)
    if start > 0 and len(lines) > 1:
        lines = lines[1:]  # the first line was cut by the seek
    lines = lines[-TAIL_LINES:]
    while lines and len("".join(lines).encode("utf-8")) > TAIL_BYTES:
        lines = lines[1:]
    return "".join(lines)


def _row(row: UsageRow) -> dict[str, Any]:
    return {**dataclasses.asdict(row), "tokens": row.tokens}


def _by_scope(records: Iterable[UsageRecord]) -> list[dict[str, Any]]:
    groups: dict[str, list[UsageRecord]] = {}
    for r in records:
        groups.setdefault(r.scope, []).append(r)
    return [_row(totals(recs, scope)) for scope, recs in groups.items()]


def _elapsed(start: str | None, end: str | None) -> int | None:
    if not start or not end:
        return None
    try:
        a = datetime.fromisoformat(start.replace("Z", "+00:00"))
        b = datetime.fromisoformat(end.replace("Z", "+00:00"))
    except ValueError:
        return None
    return max(0, int((b - a).total_seconds()))


def _model(record: StepRecord, pipeline: Pipeline | None) -> str | None:
    if record.usage is not None and record.usage.model:
        return record.usage.model
    if pipeline is None:
        return None
    try:
        stage = pipeline.stage(record.stage)
        return stage.limits_for(stage.step(record.step), pipeline.settings).model
    except KeyError:
        return None


def _step_row(r: StepRecord, epic: int | None) -> dict[str, Any]:
    return {
        "seq": r.seq,
        "scope": r.scope,
        "stage": r.stage,
        "step": r.step,
        "round": r.round,
        "status": r.status.value,
        "outcome": r.outcome.value if r.outcome else None,
        "cost": r.cost,
        "cap": r.cap,
        "agent_role": r.agent_role,
        "started_at": r.started_at,
        "finished_at": r.finished_at,
        "reason": r.reason,
        "epic": epic,
    }


def _link(github: str | None, kind: str, number: int | None) -> str | None:
    if github is None or number is None:
        return None
    return f"https://github.com/{github}/{kind}/{number}"


def run_view(
    state: RunState, pipeline: Pipeline | None, now: str | None, github: str | None
) -> dict[str, Any]:
    """Everything `/api/run` shows. `github` is the `owner/repo` slug PR and issue links use."""
    b = state.budget
    paused_limit = state.resume_at is not None and now is not None and now < state.resume_at
    limit_line = (
        f"plan usage limit: resume_at {state.resume_at or '-'}  "
        f"episode since {state.limit_episode_start or '-'}"
        f"{'  (exceeded usage_limit_max_wait_h)' if state.limit_exceeded else ''}"
        if paused_limit or state.limit_exceeded
        else None
    )
    finishing = sum(1 for r in state.steps if r.status.value == "running")
    if state.status.value == "paused":
        pause_line: str | None = (
            f"paused at {state.paused_at or '-'} ({state.pause_kind or 'pause'})"
        )
    elif state.pause_requested_at is not None and state.status.value == "running":
        pause_line = f"pausing ({finishing} steps finishing) since {state.pause_requested_at}"
    else:
        pause_line = None
    stories = state.stories
    prs = {s.id: s.pr for s in state.scopes}
    issues = {e.scope: e.issue for e in state.escalations if e.issue is not None}
    units = [
        {
            "scope": u.scope,
            "stage": u.stage,
            "status": u.status.value,
            "round": u.round,
            "reason": u.reason,
            "epic": epic_of(u.scope, stories),
            "pr": prs.get(u.scope),
            "pr_url": _link(github, "pull", prs.get(u.scope)),
            "issue": issues.get(u.scope),
            "issue_url": _link(github, "issues", issues.get(u.scope)),
        }
        for u in state.units
    ]
    running = [
        {
            **_step_row(r, epic_of(r.scope, stories)),
            "model": _model(r, pipeline),
            "elapsed_s": _elapsed(r.started_at, now),
        }
        for r in state.steps
        if r.status.value == "running"
    ]
    records = state_records(state)
    total = totals(records)
    epics = sorted({e for e in (epic_of(u.scope, stories) for u in state.units) if e is not None})
    return {
        "header": {
            "run_id": state.run_id,
            "kind": state.kind.value,
            "status": state.status.value,
            "exit_code": state.exit_code,
            "dry_run": state.dry_run,
            "created_at": state.created_at,
            "usage_line": status_line(state),
            "limit_line": limit_line,
            "pause_line": pause_line,
            "now": now,
        },
        "budget": {
            "spent": b.spent,
            "reserved": b.reserved,
            "limit": b.limit,
            "exhausted": b.exhausted,
            "share": (b.spent / b.limit) if b.limit else 0.0,
        },
        "board": units,
        "now": {
            "running": running,
            "waiting": [
                {
                    "scope": u["scope"],
                    "stage": u["stage"],
                    "status": u["status"],
                    "reason": u["reason"],
                }
                for u in units
                if u["status"] in ("blocked", "escalated", "pending") and u["reason"]
            ],
            "escalations": [
                {
                    "scope": e.scope,
                    "issue": e.issue,
                    "issue_url": _link(github, "issues", e.issue),
                    "reason": e.reason,
                }
                for e in state.escalations
            ],
            "awaiting": [
                {
                    "scope": a.scope,
                    "stage": a.stage,
                    "pr": a.pr,
                    "pr_url": _link(github, "pull", a.pr),
                    "since": a.since,
                }
                for a in state.awaiting
            ],
            "owner_review": owner_review_lines(state),
        },
        "steps": [_step_row(r, epic_of(r.scope, stories)) for r in state.steps],
        "costs": {
            "by_agent": [_row(r) for r in aggregate(records, "agent")],
            "by_scope": _by_scope(records),
            "total": _row(total),
        },
        "epics": epics,
    }


def _open_questions(log: str) -> Any | None:
    """The `open_questions` of the step's result: the log's last `---` section that parses."""
    for part in reversed(log.split("\n---\n")):
        lines = part.strip().splitlines()
        for text in (part.strip(), lines[-1] if lines else ""):  # the whole, or a JSON last line
            data = result_json(text)
            if isinstance(data, dict) and "open_questions" in data:
                return data["open_questions"]
    return None


def step_view(
    record: StepRecord,
    log_tail: str | None,
    pipeline: Pipeline | None = None,
    stories: Sequence[Story] = (),
) -> dict[str, Any]:
    """What `/api/step/<seq>` shows: the record, its outcome and cost, and the log tail."""
    log = log_tail or ""
    return {
        **_step_row(record, epic_of(record.scope, stories)),
        "status_value": record.status_value,
        "interrupted": record.interrupted,
        "model": _model(record, pipeline),
        "log": log,
        "log_missing": log_tail is None,
        "open_questions": _open_questions(log) if log else None,
    }

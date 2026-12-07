"""Issue #116: a blocked unit's stored reason follows the reason the scheduler gives now (T-1).

Complements the reblock tests in `test_scheduler.py` and `test_app_matrix.py` with the edges
they leave open: several units in one tick, exactly one tick, the reducer touching only the
reason, event (de)serialisation, and a reblocked unit that later unblocks.
"""

from __future__ import annotations

import json

from pydantic import TypeAdapter
from test_scheduler import (
    DEPENDS_B,
    NONE,
    SOURCES_A,
    SOURCES_B,
    T,
    at_stories,
    blocked_pair,
    settle,
)

from sdlc.core.models import (
    BlockUnit,
    Event,
    Finish,
    ReblockUnit,
    StartUnit,
    Story,
    TickInputs,
    UnblockUnit,
    UnitBlocked,
    UnitReblocked,
    UnitUnblocked,
)
from sdlc.core.scheduler import decide
from sdlc.core.state import apply

SOURCES_C = "sources not Approved in the register: z.example"
EVENTS = TypeAdapter(Event)


def blocked_fan(pipeline):
    """A blocked on x; B and C both depend on A and are blocked on their own sources y and z."""
    stories = (
        Story(key="1-1-a", title="A", sources=("x.example",)),
        Story(key="1-2-b", title="B", depends_on=("1-1-a",), sources=("y.example",)),
        Story(key="1-3-c", title="C", depends_on=("1-1-a",), sources=("z.example",)),
    )
    s = at_stories(pipeline, stories)
    for scope, reason in (
        ("story:1-1-a", SOURCES_A),
        ("story:1-2-b", SOURCES_B),
        ("story:1-3-c", SOURCES_C),
    ):
        s = apply(pipeline, s, UnitBlocked(at=T, scope=scope, stage="build", reason=reason))
    while blocks := [a for a in decide(pipeline, s, NONE) if isinstance(a, BlockUnit)]:
        for a in blocks:
            s = apply(pipeline, s, UnitBlocked(at=T, scope=a.scope, stage=a.stage, reason=a.reason))
    return s


def apply_reblocks(pipeline, s, actions):
    for a in actions:
        if isinstance(a, ReblockUnit):
            s = apply(
                pipeline, s, UnitReblocked(at=T, scope=a.scope, stage=a.stage, reason=a.reason)
            )
    return s


def test_ac1_one_reblock_per_changed_unit_in_the_same_tick(pipeline):
    """AC-1: two units whose reasons changed in one tick get one ReblockUnit each, the unit whose
    reason did not change gets none, and none of them is started."""
    s = blocked_fan(pipeline)
    approved = TickInputs(approved_domains=frozenset({"y.example", "z.example"}))
    actions = decide(pipeline, s, approved)
    reblocks = sorted(
        ((a.scope, a.stage, a.reason) for a in actions if isinstance(a, ReblockUnit)),
    )
    assert reblocks == [
        ("story:1-2-b", "build", DEPENDS_B),
        ("story:1-3-c", "build", DEPENDS_B),
    ]
    assert not any(isinstance(a, StartUnit | UnblockUnit) for a in actions)


def test_ac1_reblocked_event_changes_only_the_reason(pipeline):
    """AC-1: the unit stays blocked, its round is kept and nothing else in the state moves."""
    s = blocked_pair(pipeline)
    before = s.model_dump(mode="json")
    after = apply(
        pipeline, s, UnitReblocked(at=T, scope="story:1-2-b", stage="build", reason=DEPENDS_B)
    )
    dumped = after.model_dump(mode="json")
    for u in before["units"]:
        if (u["scope"], u["stage"]) == ("story:1-2-b", "build"):
            u["reason"] = DEPENDS_B
    assert dumped == before
    b = after.unit("story:1-2-b", "build")
    assert (b.status, b.round) == ("blocked", s.unit("story:1-2-b", "build").round)


def test_ac5_dependency_reason_shows_after_exactly_one_tick(pipeline):
    """AC-5: B was blocked on an unapproved source; the source is approved while A is still
    blocked, and after one tick (one decide, its events applied) B shows the dependency."""
    s = blocked_pair(pipeline)
    assert s.unit("story:1-2-b", "build").reason == SOURCES_B
    approved = TickInputs(approved_domains=frozenset({"y.example"}))
    s = apply_reblocks(pipeline, s, decide(pipeline, s, approved))
    b = s.unit("story:1-2-b", "build")
    assert (b.status, b.reason) == ("blocked", DEPENDS_B)
    assert s.unit("story:1-1-a", "build").reason == SOURCES_A


def test_ac2_idle_blocked_run_is_stable_over_many_ticks(pipeline):
    """AC-2: once reasons are current, repeated ticks emit no ReblockUnit and the same actions."""
    approved = TickInputs(approved_domains=frozenset({"y.example"}))
    s, _ = settle(pipeline, blocked_pair(pipeline), approved)
    ticks = [decide(pipeline, s, approved) for _ in range(3)]
    assert ticks == [(Finish(exit_code=2),)] * 3


def test_ac4_reblocked_unit_still_unblocks_as_before(pipeline):
    """AC-4: after a reblock, approving A's source unblocks A, then B, as it did before #116."""
    approved = TickInputs(approved_domains=frozenset({"y.example"}))
    s, _ = settle(pipeline, blocked_pair(pipeline), approved)
    assert s.unit("story:1-2-b", "build").reason == DEPENDS_B
    both = TickInputs(approved_domains=frozenset({"x.example", "y.example"}))
    actions = decide(pipeline, s, both)
    assert UnblockUnit(scope="story:1-1-a", stage="build") in actions
    assert not any(isinstance(a, ReblockUnit) for a in actions)
    s, actions = settle(pipeline, s, both)
    for scope in ("story:1-1-a", "story:1-2-b"):
        u = s.unit(scope, "build")
        assert u.status != "blocked" and u.reason is None
    assert any(isinstance(a, StartUnit) for a in actions)


def test_ac4_events_log_with_and_without_reblocks_parses():
    """AC-4: an older events.jsonl line still parses, and the new event round-trips by its
    `unit_reblocked` tag."""
    old = UnitUnblocked(at=T, scope="story:1-2-b", stage="build").model_dump_json()
    assert isinstance(EVENTS.validate_json(old), UnitUnblocked)
    new = UnitReblocked(at=T, scope="story:1-2-b", stage="build", reason=DEPENDS_B)
    line = new.model_dump_json()
    assert json.loads(line)["type"] == "unit_reblocked"
    assert EVENTS.validate_json(line) == new

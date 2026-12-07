---
title: 'sdlc: refresh a blocked unit''s reason when it changes (issue #116)'
type: 'bugfix'
created: '2026-12-07'
status: 'done'
baseline_revision: 'b8bab39713ff2b81cdbeb3e4f7ac2e138b72f7ee'
review_loop_iteration: 0
followup_review_recommended: false
context: []
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** A blocked unit keeps the reason recorded when it was first blocked. The scheduler only unblocks when `block_reason(...)` is `None`, so a unit that is still blocked for a different reason (sources now Approved, but a dependency is blocked) shows a stale reason in `sdlc status` and the run state.

**Approach:** Add a `ReblockUnit` action and a `UnitReblocked` event. On every tick, for a blocked unit whose current `block_reason` is not `None` and differs from its stored `reason`, the scheduler emits `ReblockUnit`; the app echoes `   reblocked <scope>/<stage>: <reason>` and applies `UnitReblocked`, whose reducer only replaces `reason` (status stays `blocked`, round unchanged).

## Boundaries & Constraints

**Always:** The unit stays `blocked` and consumes no round. No action and no event when the reason is unchanged. The core stays pure (AD-1). Older `state.json` files without the new event load and resume as before.

**Never:** Change what `block_reason` returns or the order of its checks. Reblock a unit that is not blocked.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Reason changed | unit blocked "sources not Approved…", sources now approved, dependency blocked | one `ReblockUnit` with "depends on story …, which is blocked"; after applying, unit blocked with new reason, round 0 | No error expected |
| Reason unchanged | unit blocked, `block_reason` returns the stored text | no `ReblockUnit`; idle run ticks to `Finish(2)` | No error expected |
| Reason gone | `block_reason` is `None` | `UnblockUnit` as before | No error expected |
| Reducer misuse | `UnitReblocked` on a non-blocked unit | rejected | `CoreError` |
| Old state | state.json without `unit_reblocked` | loads; resume unchanged | No error expected |

</intent-contract>

## Code Map

- `orchestrator/src/sdlc/core/scheduler.py:146` -- BLOCKED branch of `decide`; only checks `is None` today.
- `orchestrator/src/sdlc/core/models.py:687` -- `UnitBlocked`/`UnitUnblocked` events; `Event` union ~l.896; `BlockUnit` action l.962; `Action` union l.1012.
- `orchestrator/src/sdlc/core/state.py:303` -- `_unit_blocked`/`_unit_unblocked` reducers; `_HANDLERS` ~l.820.
- `orchestrator/src/sdlc/app/loop.py:747` -- carries out `BlockUnit`/`UnblockUnit` with an echo; `status` text at ~l.1672 prints `u.reason`.
- `orchestrator/src/sdlc/core/stories.py:51` -- `block_reason` (read-only for this story).
- `orchestrator/tests/test_scheduler.py:69` -- `settle` helper; reuse for the new tests.

## Tasks & Acceptance

**Execution:**
- `orchestrator/src/sdlc/core/models.py` -- add `UnitReblocked` event and `ReblockUnit` action, register them in the unions.
- `orchestrator/src/sdlc/core/state.py` -- add `_unit_reblocked` (requires BLOCKED, sets `reason`), register in `_HANDLERS`.
- `orchestrator/src/sdlc/core/scheduler.py` -- emit `ReblockUnit` when the current reason differs from `u.reason`.
- `orchestrator/src/sdlc/app/loop.py` -- handle `ReblockUnit`: echo and apply `UnitReblocked`.
- `orchestrator/tests/test_scheduler.py` -- AC tests (scheduler, reducer, old-state load); `settle` applies reblocks.
- `orchestrator/tests/test_app_matrix.py` or a new test -- app echo and status output after one tick.

**Acceptance Criteria:**
- AC-1: Given a blocked unit whose current reason differs, when `decide` runs, then exactly one `ReblockUnit` for it is returned and applying it keeps it blocked with round unchanged.
- AC-2: Given a blocked unit whose reason is unchanged, when `decide` runs, then no `ReblockUnit` is returned and an idle run gets `Finish`.
- AC-3: Given the app runs one tick on such a run, then the log has one `   reblocked <scope>/<stage>: <reason>` line and `sdlc status` shows the new reason.
- AC-4: Given a state.json written without `unit_reblocked`, when loaded and resumed, then it behaves as before.
- AC-5: The tests above plus the existing suite and `sdlc run --dry-run` pass.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 15 findings — high 0, medium 1, low 12, false 2, maybe-false 0
- findings:
  - `[low]` `[patch]` Blind: AC-4 test only round-trips a state built by new code and never resumes — added `test_matrix_unchanged_block_reason_resumes_as_before`, which resumes a finished `unapproved-source` run and asserts no reblock line, no new `unit_reblocked` event, reasons unchanged.
  - `[low]` `[reject]` Blind: reducer accepts a reblock with an unchanged reason — the scheduler never emits one; a guard adds a branch for an unreachable case.
  - `[low]` `[patch]` Blind: persisted event not checked — the AC-3 app test now asserts exactly one new `unit_reblocked` record in `events.jsonl` with the new reason.
  - `[low]` `[reject]` Blind: no dry-run scenario takes the reblock path — `false` in fact: the `unapproved-source` scenario already writes two genuine reblocks (integrate units move from the sources reason to "waiting on …/build"); no fixture needed.
  - `[low]` `[reject]` Blind: unblocking after a reblock is untested — the unblock path is unchanged and does not read the stored reason; extra test adds little.
  - `[low]` `[reject]` Blind: reducer rejection tested on one status only — same single `!= BLOCKED` check; parametrising adds no coverage of distinct code.
  - `[low]` `[reject]` Blind: one-tick delay of `Finish` not asserted directly — `settle` plus the final `Finish(2)` assertion already shows the run ends; cosmetic.
  - `[low]` `[patch]` Blind: function-local imports in new tests — moved `json`, `pytest`, `CoreError`, `RunState` to module level.
  - `[false]` `[reject]` Blind: Code Map line numbers drift — the fix edits this build's spec; rejected by rule.
  - `[low]` `[reject]` Edge: `blocked_pair` stores a reason that is already stale before approval, so approving `y.example` plays no part — true, because `block_reason` checks dependencies before sources (out of scope to change); the test still reproduces the issue's exact state (unit showing a sources reason while a dependency is blocked) and shows the dependency reason after one tick.
  - `[low]` `[patch]` Edge: AC-4 not verified through a real resume — same root cause as the first Blind finding; fixed by the same new app test.
  - `[medium]` `[patch]` Verification gap: no test that a unit blocked through `OwnerReviewAwaited` is not reblocked (two copies of the reason text) — added `test_owner_review_block_is_not_reblocked`.
  - `[low]` `[patch]` Intent: AC-2 checked only at core level, not that nothing is written by the app — covered by the new resume test (no new events).
  - `[low]` `[reject]` Intent: AC-3 app test plants the stale reason by editing `state.json` rather than the issue's trigger — the trigger is covered at core level; the app test checks the log/status surfaces.
  - `[false]` `[reject]` Intent: AC-4 has no real older file — the new resume test loads a state.json written by a dry run with no reblock of the resumed unit; the state schema did not change, so an older file is structurally identical.

## Auto Run Result

- **Summary:** a blocked unit whose current `block_reason` differs from its stored reason now gets a `ReblockUnit` action; the app echoes `   reblocked <scope>/<stage>: <reason>` and records a `UnitReblocked` event that only replaces `reason` (unit stays blocked, round unchanged). Unchanged reasons produce nothing.
- **Files:**
  - `orchestrator/src/sdlc/core/models.py` — `UnitReblocked` event, `ReblockUnit` action, union entries.
  - `orchestrator/src/sdlc/core/state.py` — `_unit_reblocked` reducer (requires BLOCKED).
  - `orchestrator/src/sdlc/core/scheduler.py` — emits `ReblockUnit` in the BLOCKED branch.
  - `orchestrator/src/sdlc/app/loop.py` — carries out `ReblockUnit` with the log line.
  - `orchestrator/tests/test_scheduler.py` — AC-1, AC-2, AC-4, reducer guard and owner-review tests.
  - `orchestrator/tests/test_app_matrix.py` — AC-3 log/status/event test; AC-2/AC-4 resume test.
- **Review:** 5 patches (1 medium, 4 low), 0 deferred, 10 rejected (reasons in the triage log).
- **Follow-up review recommended:** false (one medium patched, a test only).
- **Verification:** `uv run pytest -q` 488 passed, 1 skipped; `ruff check` and `ruff format --check` clean; `uv run sdlc run --dry-run` exit 0.
- **Residual risks:** the dry-run scenario `unapproved-source` now logs two `reblocked` lines in a normal run (integrate units first blocked on sources in the same tick as their build, then on the build); this is the intended refresh. An ended run (like `20261205-190841-full`) shows the fresh reason only after `sdlc resume`.

## Verification

**Commands:**
- `cd orchestrator && uv run pytest -q` -- expected: all pass
- `cd orchestrator && uv run ruff check && uv run ruff format --check` -- expected: clean
- `cd orchestrator && uv run sdlc run --dry-run` -- expected: exit 0

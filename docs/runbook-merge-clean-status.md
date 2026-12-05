# Runbook: story PR not merged ("Pull request is in clean status")

Owner runbook. First seen in run `20261205-190841-full` on 2026-12-05 (stories `1-1-backend-scaffold` and `1-2-mobile-scaffold`, PRs #16 and #17).

## Symptom

- In `sdlc status`, a story's `integrate` row shows `gate 'ci_green' failed in round N`, while its PR on GitHub has every check green.
- The verdict `_bmad-output/sdlc/runs/<run-id>/verdicts/story:<key>/r<N>/ci_green.json` says:

  ```
  merge_pr failed: AdapterError('gh pr merge exit 1: GraphQL: Pull request Pull request is in clean status (enablePullRequestAutoMerge)')
  ```

- The story goes back to `build` for another round. Marghioala (Developer) rebuilds work that was already correct, so each lost round costs money. After the last round (`max_rounds`, 3 for stories), the story escalates.

## Cause

Zamolxe (Orchestrator) merges a story PR with `gh pr merge --auto --squash --match-head-commit <sha>` once `ci_green` passes (AD-20). GitHub refuses to enable auto-merge on a PR that can already merge, so a PR whose required checks have all finished green is refused. It only works when a check is still pending at that moment, which is why the failure is intermittent (story 9-4 merged; 1-1 and 1-2 did not).

## 1. The fix (factory change)

Proposed by Marghioala (Developer) from story `1-2-mobile-scaffold` and merged by the owner as PR #18. `orchestrator/src/sdlc/adapters/gh.py`, `GhCli.merge()`:

| Answer to `gh pr merge --auto` | What the orchestrator does |
|---|---|
| Success | Waits for the merge, as before |
| Refused with "is in clean status" | Merges at once with `gh pr merge <pr> --squash --match-head-commit <sha>`: still pinned to the reviewed head commit, never `--admin` |
| Any other error, or a timeout | Fails the step, as before |

The owner-review and protected-path refusals (AD-26, AD-27) run before either merge call, so they are unchanged. Tests: `test_real_merge_clean_status_merges_directly` and `test_real_merge_other_auto_error_raises` in `orchestrator/tests/test_real_adapters.py`.

A running `sdlc` process keeps the code it started with. The fix applies from the next `sdlc run`, `resume`, `story` or `fix` after the PR merges.

## 2. Recovering a run that hit the bug

If the fix is not yet in the running process, a story that hits this error loops `integrate` → `build` until its `integrate` unit escalates (`max_rounds: 2`). Recover like this:

1. **Do not merge the story PR by hand.** A resume re-runs the whole `integrate` stage (`rebase`, `tests_rebased`, `open_pr`, `ci_green`, `merge_pr`). After a manual squash merge, the rebased branch adds nothing to `main`, so `open_pr` cannot open a PR and the story fails again.
2. Make sure the fix (section 1) is on `main`; it is from PR #18 onward.
3. Let the run end, or pause it with `cd orchestrator && uv run sdlc pause`. To stop more lost build rounds sooner, pause as soon as you see the error.
4. Resume:

   ```
   cd orchestrator && uv run sdlc resume <run-id>
   ```

   The resume moves the escalated `integrate` unit back to `pending` and resets only its `ci_green` counter. When the story's `build` unit has passed, no Developer round runs; when `build` is the unit that escalated (its `max_rounds` reached first), the resume runs one more build round before `integrate`. `integrate` rebases onto `main`, reuses the open PR, waits for CI, and the fixed `merge_pr` merges it directly. Other escalated units, such as `stage:infra`, are retried in the same resume.
5. Close each escalation issue once the resume has passed its scope.

Do not edit `state.json` for this.

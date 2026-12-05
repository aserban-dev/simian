---
title: 'Static privacy policy, account-deletion and support pages'
type: 'feature'
created: '2026-12-05'
status: 'done'
baseline_revision: '2815b4cc03819e13ac9df377aa815676b47f569d'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-9-context.md'
warnings: []
deferred:
  - summary: >-
      Web page tests are not run by the story gate or CI.
    evidence: |-
      The gate runs only the origin/main sdlc-commands block (orchestrator pytest); ci.yml has no web job. Fix needs AGENTS.md sdlc-commands (owner PR; not editable on a story branch, ADR 0004) and a ci.yml web job (review_paths, owner).
    location: >-
      AGENTS.md sdlc-commands block; .github/workflows/ci.yml
    severity: medium
  - summary: >-
      Support address is the placeholder support@simian.example; nothing stops it shipping.
    evidence: |-
      No planning doc names a real address. Owner must supply it before story 12-2 publishes the pages; a deploy-time check could fail on .example.
    location: >-
      web/*.html, web/tests/test_pages.py SUPPORT
    severity: medium
  - summary: >-
      Whether Cloudflare (proxy in front of the API) is a personal-data recipient is undecided.
    evidence: |-
      Architecture .memlog.md:34 leaves it to Veronel (Security & Compliance); the PRD NFR-P3 list omits it. test_cloudflare_not_a_recipient pins the current PRD list until a decision.
    location: >-
      web/privacy.html recipients table
    severity: medium
  - summary: >-
      Privacy policy lacks controller identity, legal basis and transfers outside the EU.
    evidence: |-
      Controller identity is owner data not in the planning docs; legal basis and transfer safeguards belong to the NFR-P3 processing record (story 13-2), not yet written.
    location: >-
      web/privacy.html
    severity: medium (unverified)
  - summary: >-
      Restoring a backup up to 30 days old could bring back deleted accounts; policy wording undecided.
    evidence: |-
      ARCHITECTURE-SPINE.md:350 open question for Veronel and the owner. Pages state ageing only and promise nothing about restore.
    location: >-
      web/privacy.html, web/delete-account.html
    severity: medium (unverified)
---

<intent-contract>

## Intent

**Problem:** The store listings (FR-63.AC-4), Meta's Facebook Login settings (FR-10.AC-6) and App Store 1.2 need public URLs for a privacy policy, account-deletion instructions and a support contact; none exist, and `web/` does not exist yet.

**Approach:** Add plain static HTML pages under `web/` (no build step, no scripts, no external resources): `privacy.html`, `delete-account.html`, `support.html`, plus an `index.html` linking them and one local stylesheet. A stdlib-only Python test suite checks each AC against the page text.

## Boundaries & Constraints

**Always:** English only. One support address, identical on every page and in `mailto:` links. Content matches the PRD: NFR-P1 data list, the seven NFR-P3 recipients (Firebase Authentication and Cloud Messaging, Google Sign-In, Facebook Login (Meta), Sign in with Apple (iOS only), Google Maps Geocoding, Apple Push Notification service, Microsoft Azure), backup ageing (7-day point-in-time restore, 30-day backup copies), 30-day completion of mailed deletion requests, the Facebook note. Colours from `DESIGN.md` tokens (`surface-base #FFF8EE`, `ink-primary #231C16`, `primary #1D6B50`, dark variants), with `prefers-color-scheme`. Pages are accessible: `lang="en"`, one `h1`, semantic headings, viewport meta.

**Never:** No JavaScript, web fonts, analytics, images, iframes or any `http(s)` resource/link to an external domain (sources: []). No hosting or Terraform (story 12-2). No self-service deletion form. Never claim more than the system does (e.g. no promise that restored backups re-apply deletions). No invented real mailbox: use `support@simian.example` (RFC 2606 reserved) as the marked placeholder. Do not name Cloudflare as a personal-data recipient.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Page loads offline | Any page opened from disk | Renders fully with local CSS only | No external request possible |
| Dark mode | OS dark scheme | Dark tokens applied, contrast kept | — |
| Removed-app user | Opens deletion page | Can request deletion by email without the app | — |

</intent-contract>

## Code Map

- `web/` -- new; no prior files. Architecture top level is `mobile/`, `backend/`, `terraform/`, `ansible/`; `web/` is introduced here.
- `_bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md:160-171,213,544-550` -- FR-10, FR-17.AC-10, NFR-P1..P5 wording to mirror.
- `_bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/ARCHITECTURE-SPINE.md:185` -- PITR 7 days, `pg_dump` 30 days, Log Analytics 30 days, `westeurope`; `:350` open question on deleted users in backups.
- `_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md:14-45` -- colour tokens.
- `docs/compliance-register.md` -- empty register table; append rows, never delete.

## Tasks & Acceptance

**Execution:**
- `web/tests/test_pages.py` -- write first: unittest tests named after AC IDs (T-1) parsing pages with `html.parser` -- C-2/T-1.
- `web/delete-account.html` -- in-app path (Profile → Delete account), what is erased, mail request + 30 days, Facebook note, backup ageing -- AC-1.
- `web/privacy.html` -- data held (NFR-P1), recipients with data and purpose (NFR-P3), retention/backups (NFR-P5), deletion link, support contact -- AC-2, AC-3.
- `web/support.html`, `web/index.html` -- support address and links -- AC-3.
- `web/styles.css` -- design tokens, light/dark.
- `web/README.md` -- what the folder is, the test command, placeholder note, hosting by 12-2.
- `docs/compliance-register.md` -- rows for FR-10.AC-5, FR-10.AC-6, FR-10.AC-8, NFR-P2, NFR-P3 (policy part), NFR-P5, FR-17.AC-10 with evidence `web/tests/test_pages.py`.
- `AGENTS.md` sdlc-commands block -- not edited on this branch (ADR 0004); adding `python3 -m unittest discover -s web/tests -t web` to the gate is an owner action (deferred).

**Acceptance Criteria:**
- Given the deletion page, when read, then it names the in-app path, a `mailto:` support address, 30-day completion for emailed requests, and states that removing Simian in Facebook settings does not by itself delete Simian data (AC-1).
- Given the privacy page, when read, then it names all seven recipients, every NFR-P1 data item, and the 7-day / 30-day backup ageing (AC-2).
- Given any page, when parsed, then the same support address appears and no element loads or links an external `http(s)` URL (AC-3, sources: []).

## Spec Change Log

### 2026-12-05 — Round 2 (gate fix)
- Trigger: the r1 tests gate failed (AD-18, ADR 0004): the `AGENTS.md` sdlc-commands edit was committed on the story branch, not reverted, so the worktree block differed from the branch point `2815b4cc03819e13ac9df377aa815676b47f569d`.
- Amended: `AGENTS.md` restored byte-for-byte from the branch point; the earlier "Blind/Edge: AGENTS.md edit fails the gate" rejections were wrong. The web-test gate line stays a deferred owner action (frontmatter `deferred`), not an edit on this branch.
- Known-bad state avoided: any change to the `sdlc-commands` block on a story branch.
- KEEP: all `web/` pages, tests and compliance-register rows unchanged.

## Review Triage Log

### 2026-12-05 — Review pass
- verdicts: 35 findings — high 0, medium 7, low 15, false 9, maybe-false 4
- findings:
  - `[false]` `[reject]` Blind: AGENTS.md sdlc-commands edit fails the gate — the task prompt (AD-26) says such an edit is captured as an owner-review proposal and reverted before commit, so the gate block is unchanged on the branch.
  - `[medium]` `[defer]` Blind: Cloudflare excluded and pinned by a test — real open question (.memlog.md:34); needs Veronel/owner decision; deferred.
  - `[maybe-false]` `[defer]` Blind: GDPR content missing (controller, legal basis, rights, transfers, age, date) — patched rights, 13+ age and last-updated date; controller, legal basis and transfers deferred (owner data, story 13-2).
  - `[low]` `[patch]` Blind: "seven" recipients vs eight rows — renamed test to test_all_nfr_p3_recipients and register text to "the NFR-P3 recipients".
  - `[medium]` `[patch]` Blind: email path fails for Hide My Email / no-email users, no confirmation — added guidance, confirmation and reply wording.
  - `[medium]` `[patch]` Blind: no Apple revocation note for email path — added "If you signed in with Apple" section.
  - `[medium]` `[patch]` Blind: deletion backup test passes on unrelated "30 days" — asserts the exact backup sentences now.
  - `[false]` `[reject]` Blind: test_no_restore_promise unexplained — it enforces the spec's Never rule (no restore promise); not a defect.
  - `[low]` `[reject]` Blind: register over-claims Implemented — rows describe page content, caveats in-cell and in preamble; status means code merged.
  - `[low]` `[patch]` Blind: "logs carry no personal data" unsupported — reworded to "server logs ... are designed to exclude personal data" (C-9).
  - `[medium]` `[defer]` Blind: placeholder address can ship — deferred to owner/story 12-2.
  - `[low]` `[patch]` Blind: index bare, no date, table overflow — table now scrolls horizontally; date added to policy; index nav/description rejected as cosmetic.
  - `[low]` `[patch]` Blind: Firebase row omits avatar — added avatar URL.
  - `[false]` `[reject]` Edge: AGENTS.md edit fails gate — same as first Blind row.
  - `[medium]` `[patch]` Edge: privacy backup test passes on logs sentence — asserts exact backup sentences.
  - `[low]` `[patch]` Edge: EXTERNAL.match misses URL mid-attribute — now EXTERNAL.search.
  - `[low]` `[patch]` Edge: inline style not checked — "style" added to forbidden tags.
  - `[low]` `[patch]` Edge: tag denylist incomplete — added audio, source, picture, svg, form.
  - `[low]` `[reject]` Edge: fragment hrefs fail link test — no page uses one; adds branches for an unmet case.
  - `[low]` `[reject]` Edge: ../ hrefs escape web/ — no page uses one; extra guard not warranted.
  - `[low]` `[reject]` Edge: mailto with query fails same-address check — no page uses one.
  - `[low]` `[patch]` Edge: parser never closed — added self.close().
  - `[false]` `[reject]` Edge: discovery finds zero tests before 3.12 — web/tests/__init__.py plus -t web makes it a package; 20 tests ran.
  - `[medium]` `[defer]` VerificationGap: web tests not run by gate or CI — sdlc-commands line proposed to owner; CI job needs owner (review_paths); register preamble now says not yet gated.
  - `[false]` `[reject]` VerificationGap other: AGENTS.md edit misleads reviewers — it is the sanctioned proposal mechanism, explained in the result.
  - `[false]` `[reject]` Intent: reading B (store listings, About, Meta settings) — story AC-3 and epics assign hosting to 12-2, About to 10-3, listings to 13-1.
  - `[maybe-false]` `[defer]` Intent: placeholder address (reading C) — same root as placeholder deferral; owner question.
  - `[low]` `[reject]` Intent: register rows written by developer — task touches docs/compliance-register.md; Veronel reviews at stage 7.
  - `[maybe-false]` `[defer]` Intent: backup restore wording (reading D) — open question ARCHITECTURE-SPINE.md:350; deferred.
  - `[false]` `[reject]` Intent: NFR-P3 legal basis/retention — belongs to the processing record (13-2).
  - `[false]` `[reject]` Intent: AGENTS.md outside touches — sanctioned factory proposal.
  - `[false]` `[reject]` Intent: extra scope (index, dark mode, a11y, no externals) — spec constraints (sources: [], DESIGN tokens, NFR-A).
  - `[false]` `[reject]` Intent: tests at file-text level not served page — hosting is story 12-2; file is the outermost surface this story owns.
  - `[maybe-false]` `[reject]` Intent: Cloudflare test fixes the question — same root as the Cloudflare deferral; kept pending decision.
  - `[low]` `[reject]` Blind: index.html lacks nav and description — cosmetic, not met by reviewers in practice.

## Verification

**Commands:**
- `python3 -m unittest discover -s web/tests -t web -v` -- expected: all tests pass.
- `uv run --directory orchestrator pytest -q` -- expected: unchanged, passes.

## Auto Run Result

Status: done

**Summary:** Added static public pages under `web/` (privacy policy, account deletion, support, index) with one local stylesheet and a stdlib `unittest` suite (20 tests) that checks story AC-1..AC-3, no external resources and accessibility basics. Added compliance-register rows CR-9.4-1..7. Proposed adding the web tests to the `sdlc-commands` block (owner review).

**Files:**
- `web/privacy.html` -- NFR-P1 data, NFR-P3 recipients, backup ageing, rights, 13+, support address.
- `web/delete-account.html` -- in-app path, email path (30 days), Facebook and Apple notes, backups.
- `web/support.html`, `web/index.html` -- support address and links.
- `web/styles.css` -- DESIGN.md tokens, light and dark.
- `web/tests/test_pages.py`, `web/tests/__init__.py` -- content tests named by AC.
- `web/README.md` -- test command, placeholder note, hosting in 12-2.
- `docs/compliance-register.md` -- CR-9.4 rows and preamble.
- `AGENTS.md` -- unchanged from the branch point (round 2 removed the committed sdlc-commands edit that failed the gate).

**Review:** 35 findings; 15 patched (medium 5, low 10; applied directly by the parent session instead of re-engaging the implementation subagent, to stay within budget); 5 deferred (frontmatter `deferred`); 15 rejected with reasons in the triage log.

**Follow-up review:** `true`: 5 medium entries were patched (email path, Apple note, two weak backup tests counted as one root cause, rights/age wording). Unverified risk: the new policy and deletion wording (rights, confirmation step, Apple ID note) has not been reviewed by Veronel (Security & Compliance).

**Verification:** `python3 -m unittest discover -s web/tests -t web -v` -> 20 tests OK. `uv run --directory orchestrator pytest -q` -> 451 passed, 1 skipped (about 14 min).

**Residual risks:** placeholder support address; Cloudflare recipient decision; backup-restore wording; web tests not gated until the owner merges the proposal.

---
title: 'Apple privacy label, Play Data safety answers and the data processing record'
type: 'feature'
created: '2026-12-05'
status: 'done'
baseline_revision: '3cbb00bdc5f1b9432e25759e111ab1ceb6209539'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
  - '{project-root}/docs/standards/security-compliance.md'
warnings: []
deferred:
  - summary: >-
      Client SDK data (Firebase installation IDs, App Check attestation, client Maps SDK, Facebook SDK device data) is not inventoried in the declarations or record.
    evidence: |-
      Architecture spine lists these SDKs in the app; declarations map only NFR-P1 server data. Veronel (Security & Compliance) decides what each SDK collects.
    location: >-
      store/privacy/processing-record.md
    severity: medium
  - summary: >-
      Support mailbox (emailed rights and deletion requests) is not a processing activity; no DPO or Art. 8 (minors' consent age) entry.
    evidence: |-
      web/privacy.html invites requests by email; Art. 30(1)(a) asks for DPO details. Needs owner and Veronel decision.
    location: >-
      store/privacy/processing-record.md
    severity: medium
  - summary: >-
      store/privacy and web tests are not run by CI or the sdlc-commands tests gate.
    evidence: |-
      AGENTS.md sdlc-commands block runs only the orchestrator pytest; changing it is an owner-review change.
    location: >-
      AGENTS.md
    severity: medium
  - summary: >-
      FCM/APNs rows name notification content, web/privacy.html names only the push token.
    evidence: |-
      Recorded as an open question in processing-record.md; aligning the policy is a story 9-4 follow-up.
    location: >-
      web/privacy.html
    severity: low
---

<intent-contract>

## Intent

**Problem:** Before submission, both stores need privacy answers (Apple App Privacy label, Google Play Data safety form) and GDPR needs a data processing record; none exist, and they must match what the app really holds (NFR-P1) and the published `web/privacy.html`.

**Approach:** Write three owner-ready documents under `store/privacy/` (Apple label answers, Play Data safety answers, processing record), a README, a stdlib `unittest` suite that checks them against NFR-P1/P3/P4/P6/P7 and against `web/privacy.html`, and add compliance-register rows CR-13.2-n.

## Boundaries & Constraints

**Always:** Declare only data NFR-P1 allows; declare identity data (name, email, user ID) as shared with the sign-in providers in Play and as collected in Apple (NFR-P6); every NFR-P3 system has data, purpose, legal basis and retention; audience 13+ (NFR-P7); tracking "No"; legal bases are marked as assumptions for Veronel (Security & Compliance) to check and the owner to approve; cite rule IDs.

**Never:** Declare tips (StoreKit / Play Billing) as purchase history or any collected data; declare analytics, advertising, crash data or device location; contact any external system; edit `docs/source-register.md`; change `web/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Recipient drift | A recipient in `web/privacy.html` missing from the processing record | Test fails naming it | unittest failure |
| Empty cell | A processing-record row with a blank data/purpose/basis/retention cell | Test fails | unittest failure |
| Tips declared | "tip" appears in a purchase-history declaration row | Test fails | unittest failure |
| Forbidden category | Analytics, advertising, crash, location or tracking "Yes" declared | Test fails | unittest failure |

</intent-contract>

## Code Map

- `web/privacy.html` -- read-only source of truth for recipients table (8 `<tr><td>` rows) and retention facts (7-day PITR, 30-day backups, 30-day logs).
- `web/tests/test_pages.py` -- pattern to reuse: stdlib `unittest`, `HTMLParser`, run with `python3 -m unittest discover`.
- `docs/compliance-register.md` -- append rows after CR-9.4-7; columns ID | Requirement | Control | Enforced in | Evidence | Status; evidence is a path.
- `_bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md:544-550` -- NFR-P1..P7 text.
- `_bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/ARCHITECTURE-SPINE.md:140` -- push token unregistered on sign-out; no device location used.

## Tasks & Acceptance

**Execution:**
- `store/privacy/apple-privacy-label.md` -- data types table (type, collected, linked, tracking, purposes) plus answers to the tracking and audience questions -- AC-1, AC-3.
- `store/privacy/play-data-safety.md` -- overview answers, data types table (collected, shared, optional, purposes), security practices, target age group -- AC-1, AC-3.
- `store/privacy/processing-record.md` -- GDPR Art. 30 record: controller, one row per NFR-P3 system (system, data sent, purpose, legal basis, retention), systems that receive none, open question on backup restore -- AC-2.
- `store/privacy/README.md` -- what the files are, how to run the test, owner steps.
- `store/privacy/tests/test_declarations.py` -- checks of the I/O matrix and ACs.
- `docs/compliance-register.md` -- rows CR-13.2-1..4.

**Acceptance Criteria:**
- Given the three documents, when the test suite runs, then every NFR-P3 system and every `web/privacy.html` recipient has a complete processing-record row.
- Given the Apple and Play answers, when checked, then declared data types are a subset of NFR-P1, identity data is declared shared (Play) with the providers, tracking is "No", and tips appear only as "not collected".
- Given both store files, when checked, then the target audience is 13+.

### 2026-12-05 — Review pass
- verdicts: 24 findings — high 0, medium 6, low 9, false 6, maybe-false 3
- findings:
  - `medium` `defer` Blind: client SDK data not inventoried — deferred to Veronel/owner.
  - `medium` `defer` Blind: client Maps SDK missing from record — grouped with SDK inventory, deferred.
  - `medium` `defer` Blind: support mailbox not a processing activity — deferred.
  - `low` `defer` Blind: notification content vs policy mismatch — already an open question; deferred.
  - `false` `reject` Blind: register rows should not be Implemented — register defines Implemented as merged; Verified awaits approval.
  - `medium` `patch` Blind/Edge: Shared column unchecked — check_declarations now treats Shared=Yes as declared; test added.
  - `low` `reject` Blind: Personalization/Developer communications purposes missing from regex — no such purpose declared; adding is speculative.
  - `low` `reject` Blind/Edge: audience prefix check accepts contradictory answer — unlikely edit; parser added complexity.
  - `low` `patch` Blind/Edge: Collected compared with == vs startswith — now startswith.
  - `medium` `defer` Blind: no DPO or Art. 8 entry — deferred with mailbox item.
  - `maybe-false` `reject` Blind: Apple has no 13+ field — answer maps to age rating and Kids Category; owner enters it; low if true.
  - `low` `reject` Blind/Intent: Apple identity not declared shared — Apple has no shared field; collected covers third-party partners (assumption recorded).
  - `maybe-false` `reject` Blind: Play partial-deletion questions — owner answers in console; low if true.
  - `low` `reject` Edge: forbidden category only in Category column — all forbidden rows also name it in Data type.
  - `false` `reject` Edge: one-way substring match — all 8 recipients match today; test count guards drift.
  - `false` `reject` Edge: short name substring collision — no short names in NFR_P3 list.
  - `false` `reject` Edge: parser picks up other tables — privacy.html has one table; count test would fail loudly.
  - `false` `reject` Edge: escaped pipes — no cell contains a pipe.
  - `low` `reject` Edge: location mutation test passes on NFR-P1 error — still a failing check; cosmetic.
  - `false` `reject` Edge: IndexError without Azure row — loud failure is acceptable.
  - `low` `patch` Edge: tips Shared not checked — covered by the Shared patch and new test.
  - `low` `patch` Edge: subset check skips Shared rows — same patch.
  - `medium` `defer` VerifGap: tests not run by CI or gate — owner-only change; deferred.
  - `maybe-false` `reject` Intent: documents not tied to code — no product code exists yet; low until mobile lands.

## Design Notes

Orders are pretend purchases but are declared as Purchase History (conservative); tips are explicitly not declared (NFR-P4). Geocoding, Firebase, FCM, APNs and Azure act as service providers (Play "sharing" exemption); identity providers are declared shared per NFR-P6.

## Verification

**Commands:**
- `python3 -m unittest discover -s store/privacy/tests -t store/privacy -v` -- expected: all pass.
- `python3 -m unittest discover -s web/tests -t web` -- expected: still pass.

## Auto Run Result

Status: done

- **Summary:** Apple App Privacy answers, Play Data safety answers and a GDPR Art. 30 processing record under `store/privacy/`, with a stdlib test suite and compliance-register rows CR-13.2-1..4.
- **Files:** `store/privacy/apple-privacy-label.md`, `play-data-safety.md`, `processing-record.md`, `README.md`, `tests/test_declarations.py`, `tests/__init__.py`; `docs/compliance-register.md` (4 rows).
- **Review:** 4 findings patched (1 medium, 3 low, same root cause: Shared column unchecked; plus Collected comparison); 6 deferred (see frontmatter); 14 rejected with reasons in the triage log.
- **Follow-up review recommended:** false (one medium patch, no high).
- **Verification:** `python3 -m unittest discover -s store/privacy/tests -t store/privacy` — 27 tests OK; `python3 -m unittest discover -s web/tests -t web` — OK.
- **Residual risks:** legal bases and category mappings are assumptions awaiting Veronel (Security & Compliance) and owner approval; tests are not gated; SDK-collected data not yet inventoried.

# Compliance register

- **Maintained by:** Aglaia (Knowledge Keeper), from rows that Veronel (Security & Compliance) drafts at stage 7
- **Verified by:** Veronel (Security & Compliance) at stages 3, 4 and 7
- **Purpose:** link every compliance requirement to the control that enforces it and the evidence that the control works. If a row has no evidence by the end of the epic that introduces it, that epic is not done.

## Columns

- **Requirement:** where the obligation comes from.
- **Control:** the rule ID in `docs/standards/` and where it is enforced.
- **Evidence:** a test, a CI job, a file or a verdict that shows the control works. Use a path or a link, never prose alone.
- **Status:** `Planned` (no code yet) → `Implemented` (code merged) → `Verified` (evidence exists and passes). Use `Retired` for a requirement that no longer applies. Never delete a row.

## Register

Veronel (Security & Compliance) drafts rows at stage 3 (PRD) and stage 7 (each story diff). The CR-9.4 rows cover the page content only: hosting and the final URLs come in story 12-2, the store listings in 13-1. `support@simian.example` is a placeholder until the owner supplies the real support address. The web tests are not yet run by the story gate or CI; adding them to the `sdlc-commands` block is proposed to the owner. The same holds for the Flutter tests that are the evidence for the CR-1.7 rows.

| ID | Requirement | Control | Enforced in | Evidence | Status |
|---|---|---|---|---|---|
| CR-9.4-1 | FR-10.AC-5: Public page explains how to request account deletion | Content check, T-1 | `web/delete-account.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-2 | FR-10.AC-6: Meta data-deletion instructions page, with the Facebook note | Content check, T-1 | `web/delete-account.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-3 | FR-10.AC-8: Mailed deletion requests completed within 30 days (commitment stated on page; handling the requests is an owner process) | Content check, T-1 | `web/delete-account.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-4 | NFR-P2: Privacy policy page exists (publication at a store-listed URL: stories 12-2, 13-1) | Content check, T-1 | `web/privacy.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-5 | NFR-P3 (policy part): Privacy policy names the NFR-P3 recipients | Content check, T-1 | `web/privacy.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-6 | NFR-P5: Policy states backup ageing (7-day PITR, 30-day backups) | Content check, T-1 | `web/privacy.html` | `web/tests/test_pages.py` | Implemented |
| CR-9.4-7 | FR-17.AC-10: Support contact address on the privacy page (placeholder support@simian.example) | Content check, T-1 | `web/privacy.html`, `web/support.html` | `web/tests/test_pages.py` | Implemented |
| CR-13.2-1 | NFR-P3: Data processing record covers every system that receives personal data (data, purpose, legal basis, retention) and every `web/privacy.html` recipient; legal bases are assumptions pending Veronel (Security & Compliance) check and owner approval | Content check, S-9, T-1 | `store/privacy/processing-record.md` | `store/privacy/tests/test_declarations.py` | Implemented |
| CR-13.2-2 | NFR-P1, NFR-P4: Apple privacy label declares only NFR-P1 data; tips not declared; no analytics, advertising, crash data, location or tracking | Content check, S-9, T-1 | `store/privacy/apple-privacy-label.md` | `store/privacy/tests/test_declarations.py` | Implemented |
| CR-13.2-3 | NFR-P1, NFR-P4, NFR-P6: Play Data safety declares only NFR-P1 data, identity data shared with the sign-in providers, tips not declared | Content check, S-9, T-1 | `store/privacy/play-data-safety.md` | `store/privacy/tests/test_declarations.py` | Implemented |
| CR-13.2-4 | NFR-P7: Target audience 13+ in the App Store and Play declarations | Content check, T-1 | `store/privacy/apple-privacy-label.md`, `store/privacy/play-data-safety.md` | `store/privacy/tests/test_declarations.py` | Implemented |
| CR-13.1-1 | App Store 2.2, FR-63.AC-2: Listings present a complete entertainment app (never demo/test/beta/trial, or prueba/demostración), say purchases are pretend and tips are optional real payments, and use no donation or urgency wording | Content check, T-1 | `store/listings/en.json`, `store/listings/es.json` | `store/tests/test_listings.py`, `store/tests/test_ac_coverage.py` | Implemented |
| CR-13.1-2 | FR-63.AC-3: No third-party marketplace name in any listing text; no store names the other store (trade dress is checked only by owner review of the artwork) | Content check, T-1 | `store/listings/en.json`, `store/listings/es.json` | `store/tests/test_listings.py` | Implemented |
| CR-13.1-3 | FR-63.AC-4, NFR-P2, FR-10.AC-5: Privacy policy and account-deletion URLs set for both stores (https, `privacy.html`, `delete-account.html`; placeholder host `https://simian.example/` until story 12-2) | Content check, T-1 | `store/listings/*.json` (`common`) | `store/tests/test_listings.py`, `store/tests/test_ac_coverage.py` | Implemented |
| CR-1.1-1 | NFR-S3: API logs never contain tokens, IP addresses, URLs, DB URLs, headers, bodies or personal data; only C-9 allowlisted fields are emitted and the free-text message is dropped (the backend tests are not yet run by the story gate or CI) | Field allowlist, C-9, T-1 | `backend/crates/api/src/telemetry.rs` (`ALLOWED_FIELDS`) | `backend/crates/api/tests/logging.rs` (`ac4_drops_user_id_and_message`, `ac4_startup_failure_logs_code_not_db_url`) | Implemented |
| CR-1.7-1 | FR-64.AC-2 (PRD §7 Licences): every bundled font's licence permits app bundling and is recorded with the app (SIL OFL; origin and sha256 in `SOURCE.md`; the sha256 values are not yet checked by a test) | Asset check, T-1 | `mobile/assets/fonts/{fredoka,nunito}/` (`OFL.txt`, `SOURCE.md`), `mobile/pubspec.yaml` | `mobile/test/core/ui/assets_test.dart` | Implemented |
| CR-0048-1 | ADR 0048 (accepted risk): Simian shares the PostgreSQL server `csdevpg` with Creative Sounds; Simian's data lives only in database `simian` with its own roles, and Simian never changes the server or database `cs` | I-3, C-T2: shared resources are Terraform `data` sources only; Ansible acts only on `simian` | `terraform/envs/prod/`, `ansible/` (story 12-1, 12-6) | Story 12-1 AC-2 check that no shared resource is a managed `resource` | Planned |
| CR-0048-2 | ADR 0048 (accepted risk): ACR Basic `creativesoundsacr` has no repository-scoped permissions, so Simian's build identity can push to every repository in the shared registry | I-5, I-6: OIDC identity used only by the build workflow on `main`; images deployed by digest | `terraform/bootstrap/`, `.github/workflows/deploy.yml` (story 12-1, 12-4) | Story 12-4 workflow review | Planned |

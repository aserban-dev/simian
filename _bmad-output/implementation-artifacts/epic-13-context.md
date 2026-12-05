# Epic 13 Context: Store presence and release readiness

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Make Simian ready for submission to the App Store and Google Play: honest store listings that present it as a complete entertainment app (pretend purchases, optional real tips), store privacy declarations and a GDPR data processing record that match exactly what the app and backend really do, and automated proof that the core user journeys work end to end and are accessible. The epic closes the gap between built features and what the stores, Meta, Apple and GDPR require before launch.

## Stories

- Story 13.1: Store listing texts and assets
- Story 13.2: Privacy declarations and processing record
- Story 13.3: End-to-end journeys and accessibility audit

## Requirements & Constraints

**Personal data actually held (the single source every declaration must match):**
- Server side, signed-in users only: Firebase UID; display name, email and avatar URL from the sign-in provider; delivery addresses with coordinates; orders (with snapshotted address text and coordinates); wishlist; reviews; device push tokens; preferences (notifications, language, currency).
- After account deletion: only a temporary deletion marker (HMAC of the UID plus deletion time, no personal data), removed about 1 hour after Firebase Auth deletion succeeds.
- Guests have no server-side data. Card data is never collected (no card entry at all). Tip purchases are never stored and have no backend; tips must not be declared as purchase history.
- Publicly shown: only a reviewer's first name and last initial (or "Simian shopper"); email, avatar, full name and user id are never public.
- On-device only: cart, recent search queries, hidden reviewers, language/currency, cached catalogue and user data (cleared on sign-out and deletion).
- No analytics, no crash reporting (no Crashlytics, no Sentry) and no advertising in v1.
- Facebook SDK: automatic app-event logging, advertiser-ID collection and auto-init are off; Meta receives only what Facebook Login needs.

**Recipients of personal data (processing record must cover each, with data sent, purpose, legal basis, retention):** Firebase Authentication (identity); Firebase Cloud Messaging (push token); Google Sign-In (Google identity, name, email, avatar); Facebook Login / Meta (Facebook user ID, name, email, avatar); Sign in with Apple, iOS only (Apple user ID, name, email, possibly a relay address); Google Maps Geocoding (delivery address, only when an address is saved or edited); APNs (push token); Microsoft Azure (hosts all server data, West Europe). The privacy policy must name the same recipients.

**Systems that receive no personal data:** Cloudflare R2 (images), Apple App Attest / Google Play Integrity via Firebase App Check (device attestation), StoreKit / Play Billing (tips handled by the store), image sources and dev fixtures (seed time only).

**Retention facts:** account deletion is immediate for the database and Firebase Auth; PostgreSQL point-in-time restore keeps 7 days; Ansible `pg_dump` backups are kept 30 days; Log Analytics logs 30 days and exclude personal data (logs carry only an allowlisted field set, never user ids, emails, tokens, IPs, URLs or bodies); emailed deletion requests are completed within 30 days. Open question still with Veronel (Security & Compliance) and the owner: restoring a backup could bring back a deleted account.

**Audience:** target audience 13+ in the App Store age band and Play target age group (not "designed for children"; also keeps Facebook Login's 13+ minimum). This is separate from the 4+ / Everyone content rating, which describes content only. Reviews are the only user-generated content (filtered, reportable, removable, blockable, with a published support contact).

**Store listings:** texts for both stores in English and Spanish within character limits; state that purchases are pretend and tips are optional real payments; never "demo", "test", "beta" or "trial"; no third-party marketplace names or trade dress; category Entertainment; privacy policy URL, account-deletion URL and support contact listed. No urgency wording and no "donation" anywhere.

**E2E and accessibility:** UJ-1 to UJ-4 automated on iOS and Android against a dev backend with fake providers, no dead ends; checks for labels, 44 pt / 48 dp targets and 200% text; WCAG AA contrast, not colour alone.

## Technical Decisions

- Declarations and the processing record are documents, not code: story 13.2 writes under `store/privacy/` and adds rows to `docs/compliance-register.md` (columns ID, Requirement, Control, Enforced in, Evidence, Status; evidence must be a path, never prose; Status `Planned` -> `Implemented` -> `Verified`; never delete a row). The processing record is checked by Veronel (Security & Compliance) and approved by the owner.
- The published privacy page (`web/privacy.html`, from story 9-4) already lists data held, recipients and retention; declarations must agree with it. Existing register rows CR-9.4-1..7 cover the web pages; `support@simian.example` is a placeholder until the owner supplies the real address.
- Mobile integrations are gated by `IntegrationGate`: no SDK self-starts, Firebase is initialised only in its adapter, Messaging auto-init is off, Facebook `AutoInitEnabled`, `AutoLogAppEventsEnabled` and `AdvertiserIDCollectionEnabled` are `false`; a build test checks merged manifests and `Info.plist`.
- Sign in with Apple is iOS only and native; revocation happens on the device before `DELETE /me`; the backend never receives or stores an Apple token or code (ADR 0046 replaces the server-side approach of ADR 0044).
- Reviews expose a `reviewer_key` (HMAC), never a user id; `reviewer_label` is snapshotted at write time.
- Every external system needs an owner-`Approved` row in `docs/source-register.md` before it is contacted; stories here have `sources: []` and must contact nothing. Agents never edit the register's Status cells.
- Cite standards IDs (C-9 log allowlist, S-9 personal data, T-1/T-2 tests) in findings and commits.

## UX & Interaction Patterns

- Profile/Settings links the privacy policy (opens in the external browser, same URL as in both stores) and About (name, version, "purchases are pretend, tips are real", "Support Simian").
- Store assets: iOS 1024 px icon, Android adaptive and notification icons, Play feature graphic, screenshot plan, per DESIGN.md logo and EXPERIENCE.md store-presence guidance.
- Accessibility floor for 13.3: labels on every control, focus to sheet title and back, map not a focus trap, stacked layouts at 200% text, shimmer and marker animation off under Reduce Motion.

## Cross-Story Dependencies

- 13.1 depends on 1-7 (brand theme); its listings must carry the URLs from 9-4/12-2.
- 13.2 depends on 9-4 (public privacy, deletion and support pages); its answers must stay consistent with `web/privacy.html` and with the identity-provider, push, geocoding and deletion behaviour built in epics 4, 5, 7 and 9.
- 13.3 depends on 5-6 (checkout), 6-3 (map tracking), 9-3 (mobile account deletion) and 10-5 (tip sheet).

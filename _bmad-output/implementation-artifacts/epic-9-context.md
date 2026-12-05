# Epic 9 Context: Leaving: account deletion

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A signed-in user can delete their account from the app and every piece of their server-side data is erased at once, with third-party cleanup (Firebase Authentication deletion, on-device Sign in with Apple revocation) retried until it succeeds and never blocking the Simian deletion. Anyone, including someone who has already removed the app, can read public web pages explaining privacy, how to request deletion and how to contact support. Store review (App Store 5.1.1(v), Play account deletion, Meta Platform Terms) and GDPR depend on this epic.

## Stories

- Story 9.1: Account deletion API (DELETE /me transaction, deletion marker, Firebase deletion jobs)
- Story 9.2: Apple token revocation on deletion (on-device)
- Story 9.3: Mobile delete account
- Story 9.4: Privacy, support and deletion web pages

## Requirements & Constraints

**Deletion behaviour (9.1-9.3)**
- One confirmation step in Profile states what is erased (profile, addresses, orders, wishlist, reviews) and that it cannot be undone. Afterwards the app is in guest mode, user caches cleared, catalogue intact.
- The backend deletes profile, addresses, orders and order items, wishlist, reviews, device tokens and preferences; it recomputes the affected product ratings in the same transaction. Afterwards no row references the user except a deletion marker: an HMAC-SHA-256 of UID plus deletion time, with no personal data.
- A token for a deleted UID (for example a second device) gets 401 and creates no row. The marker check runs before lazy provisioning. The marker expires 1 h after the Firebase deletion succeeds.
- The Firebase Auth deletion retries with backoff until it succeeds (`USER_NOT_FOUND` counts as success). If it is still failing after 24 h, the owner is alerted daily, and the log never contains the raw UID.
- Integration tests: (a) a second device's token gets 401 and leaves no row; (b) the same while the Firebase deletion is failing; (c) after the marker expires, zero rows reference the user.

**Public pages (9.4)**
- **Deletion page:** explains the in-app path ("Delete account" in Profile) and gives a contact address for requests. It is a static explanation, not a self-service web app. Requests sent to the contact address are completed within 30 days. The Facebook note: a user who signed in with Facebook gets their data deleted through the in-app path or the contact address, and removing Simian in their Facebook settings does not by itself delete it. Meta's "User data deletion" setting uses this page as an instructions URL, not a callback endpoint.
- **Privacy policy:** published at a stable URL that both store listings and the app's Settings link use. It must state:
  - **The personal data held on the server:** Firebase UID, the provider's display name, email and avatar URL, delivery addresses with coordinates, orders, wishlist, reviews, device push tokens and preferences. After deletion only the temporary deletion marker remains. Guests have no server-side data. Card data and tip purchases are never stored. The only public personal data is a reviewer's first name and last initial.
  - **Every recipient that receives personal data:** Firebase (Authentication and FCM), Google Sign-In, Facebook Login (Meta), Sign in with Apple (iOS only), Google Maps Geocoding (delivery address), APNs (push token) and Azure (hosts all user data, `westeurope`). The privacy policy and the processing record must name the same list. The planning docs list Cloudflare only for R2 image hosting, with no personal data, even though the Cloudflare proxy sits in front of the API. Do not add Cloudflare as a personal-data processor without a recorded decision; raise it as an assumption or finding instead.
  - **Backup ageing:** deletion is immediate for the database and Firebase Auth, but database backups age out. The built-in point-in-time restore (PITR) keeps 7 days and the Ansible `pg_dump` backups keep 30 days. Log Analytics retention is 30 days, and logs carry no personal data.
- **Support contact address:** published on the privacy policy page; also shown in About (10-3) and in both store listings (13-1). The planning docs set no concrete address. Use an owner-supplied value or a clearly marked placeholder, never an invented real mailbox.
- Both store listings must carry the privacy policy URL and the deletion URL, so keep the URLs stable.
- TLS only: the pages are served over HTTPS.
- The pages contact no external system: no third-party scripts, fonts, analytics or embeds (`sources: []`). Anything else would need an `Approved` source-register row.

## Technical Decisions

- **Deletion transaction:** `DELETE /me` is one transaction under the marker's advisory lock: cascade-delete every user-owned row (including the user's jobs) via FK `ON DELETE CASCADE` from `users`, call `recompute_rating`, insert the marker, then insert a `firebase_delete_user` job with no `user_id`. That job payload is the only place the raw UID survives. A `marker_expire` job follows. Jobs are at-least-once on the in-process `jobs` table runner.
- **Outbound calls:** Firebase calls (`identitytoolkit.googleapis.com`, `oauth2.googleapis.com`) go only through `OutboundClient`, so the approval, switch, block and hold checks apply. Logs use only C-9 allowlisted fields.
- **Sign in with Apple:** iOS only. Revocation happens on the device (FlutterFire `revokeTokenWithAuthorizationCode`, up to 3 attempts) before `DELETE /me`. The server never sees an Apple code or token and has no Apple endpoint or job.
- **Repo layout:** the architecture's top level is only `mobile/`, `backend/`, `terraform/` and `ansible/`. `web/` is introduced by story 9.4 itself; neither the architecture nor the UX docs define its structure. Keep it plain static HTML/CSS with no build step, as the simplest option, and record that as an assumption.
- **Hosting is out of scope for 9.4:** Pacala (DevOps) decides it in story 12-2 (the Cloudflare edge Terraform module, which also serves R2 through a custom domain). Story 9.4 only produces the page files.
- **Open question, deleted users in backups:** restoring a backup up to 30 days old would bring deleted accounts back. The restore runbook and the privacy-policy wording are still open for Veronel (Security & Compliance) and the owner. The candidate fixes are keeping marker hashes for the backup window (this conflicts with the 1 h marker expiry) or a restore-replay deletion list. The policy wording must not claim more than the system does; flag the gap rather than resolve it.
- **Compliance register:** `docs/compliance-register.md` is empty. 9.4 may add rows (requirement → control → evidence path → status `Planned`/`Implemented`), and never deletes a row.

## UX & Interaction Patterns

- The only web surface is the static privacy and account-deletion pages; there is no other web UI.
- In the app, Profile → "Privacy policy" opens the policy in the external browser. "Delete account" is the last row, in danger colour, and its alert dialog reads: "Delete your account? This erases your profile, addresses, orders, wishlist and reviews. It can't be undone." On success the app shows the snackbar "Your account and data are deleted." On failure it shows the inline error "Couldn't delete your account. Try again."
- All copy in ARB files (English and Spanish); NFR-A accessibility floor applies.

## Cross-Story Dependencies

- 9.1 depends on the auth extractor (4-2), job runner (2-5), system blocks/holds (2-4), and the orders, reviews, wishlist and push backends (5-5, 8-4, 8-2, 7-2). 9.2 depends on 9.1 and 4-7. 9.3 depends on 9.1 and 4-8.
- 9.4 has no dependencies. Story 12-2 hosts its pages. 13-2 (privacy label, Data safety, processing record) depends on 9.4 and must name the same recipients. 10-3 (About and the privacy link) and 13-1 (store listings, which carry the privacy and deletion URLs) reuse the URLs and support address that 9.4 publishes.

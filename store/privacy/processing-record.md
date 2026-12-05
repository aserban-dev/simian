# Record of processing activities (GDPR Art. 30)

- **Story:** 13.2 (privacy declarations and processing record)
- **Requirements:** NFR-P1, NFR-P3, NFR-P5; rules S-9, T-1
- **Owner of this record:** Veronel (Security & Compliance) checks it; the owner approves it (NFR-P3 assumption)
- **Must agree with:** the recipients table and retention section of `web/privacy.html`
- **Status:** draft. Every legal basis below is an [ASSUMPTION] until Veronel (Security & Compliance) has checked it and the owner has approved it.

## Controller

| Field | Value |
|---|---|
| Controller | The Simian owner (legal name and address to be filled in by the owner) |
| Contact | support@simian.example (placeholder until the owner supplies the real address) |
| Data subjects | Signed-in users of the Simian iOS and Android apps, aged 13 and over. Guests have no server-side data. |
| Categories of personal data | NFR-P1 only: Firebase UID; display name, email and avatar URL from the sign-in provider; delivery addresses with coordinates; orders; wishlist; reviews; device push tokens; preferences (notifications, language, currency). After deletion: a temporary deletion marker (keyed hash of the UID and the deletion time, no personal data), removed about 1 hour after the Firebase Auth deletion succeeds. |
| Data never processed | Card data, tip purchases, device location, analytics, crash reports, advertising identifiers |
| Public disclosure | Only a reviewer's first name and last initial (or "Simian shopper") on their reviews |
| Security measures | TLS only (NFR-S1); secrets in Azure Key Vault (NFR-S2); logs carry only the C-9 allowlisted fields and no personal data (NFR-S3); ownership checks on every user-scoped endpoint (NFR-S4) |
| International transfers | [ASSUMPTION] Google, Meta and Apple may process data outside the EEA under their own transfer mechanisms; the owner confirms each provider's terms. Azure hosting is in West Europe. |

## Processing activities

One row per NFR-P3 system that receives personal data. Retention is what Simian controls; data kept by a provider under its own terms is noted as such.

| System | Data sent | Purpose | Legal basis | Retention |
|---|---|---|---|---|
| Firebase Authentication | Sign-in identity: Firebase UID, provider account ID, display name, email, avatar URL | Signing the user in and verifying their identity on every API call | [ASSUMPTION] Art. 6(1)(b) contract: needed to provide the signed-in account the user asks for | Until account deletion, which removes the Firebase Auth user immediately (NFR-P5) |
| Firebase Cloud Messaging | Device push token, notification content about the user's orders | Delivering push notifications (Android, and via APNs on iOS) | [ASSUMPTION] Art. 6(1)(b) contract for order updates the user asked for; the OS notification permission and the in-app notification preference let the user turn it off | Token unregistered on sign-out and deleted with the account; FCM keeps no Simian-controlled copy |
| Google Sign-In | Google account identity: ID, name, email, avatar (exchanged during sign-in) | Signing in with Google | [ASSUMPTION] Art. 6(1)(b) contract: the user chooses this sign-in method | Simian's copy is deleted with the account; Google keeps the user's Google account under Google's own terms |
| Facebook Login (Meta) | Facebook identity: ID, name, email, avatar (only what Facebook Login needs; app-event logging, advertiser ID and auto-init off, NFR-P6) | Signing in with Facebook | [ASSUMPTION] Art. 6(1)(b) contract: the user chooses this sign-in method | Simian's copy is deleted with the account; Meta keeps the user's Facebook account under Meta's own terms; the user can also remove Simian in Facebook settings |
| Sign in with Apple (iOS only) | Apple identity: ID, name, email, possibly a relay address | Signing in with Apple | [ASSUMPTION] Art. 6(1)(b) contract: the user chooses this sign-in method | Simian's copy is deleted with the account; the app revokes the Apple authorisation on the device before deletion; the backend never stores an Apple token or code |
| Google Maps Geocoding | Delivery address text (only when an address is saved or edited, NFR-C2) | Turning a delivery address into coordinates | [ASSUMPTION] Art. 6(1)(b) contract: needed to deliver the order the user places | Simian keeps the address and coordinates until the user deletes the address or the account; the request is processed by Google under the Maps Platform terms |
| Apple Push Notification service | Device push token, notification content about the user's orders | Delivering push notifications on iOS | [ASSUMPTION] Art. 6(1)(b) contract for order updates the user asked for; the OS notification permission and the in-app notification preference let the user turn it off | Token unregistered on sign-out and deleted with the account; APNs keeps no Simian-controlled copy |
| Microsoft Azure | All NFR-P1 data, hosted in West Europe (database, API, backups, logs without personal data) | Hosting the Simian server and database (processor) | [ASSUMPTION] Art. 6(1)(b) contract for the account data it hosts; Art. 6(1)(f) legitimate interest for backups and operational logs | Live database: until account deletion (immediate, NFR-P5). Point-in-time restore: 7 days. Scheduled `pg_dump` backups: 30 days. Log Analytics: 30 days, no personal data. Deletion marker: about 1 hour after Firebase Auth deletion. Emailed deletion requests: completed within 30 days. |

## Systems that receive no personal data

| System | What it handles |
|---|---|
| Cloudflare R2 | Product images only |
| Apple App Attest / Google Play Integrity (via Firebase App Check) | Device attestation; no account data |
| StoreKit / Google Play Billing | Tips, handled entirely by the store; Simian never stores a tip purchase |
| Image sources and dev fixtures | Used at seed time only |

## Open questions

- Restoring a database backup (within the 7-day point-in-time window or the 30-day `pg_dump` window) could bring back an account that was deleted after the backup was taken. Veronel (Security & Compliance) and the owner decide whether a restore must re-apply deletions (for example from the deletion markers) or whether the published backup-ageing statement is enough. Until then, `web/privacy.html` promises no re-application.
- The Firebase Cloud Messaging and APNs rows include notification content about the user's orders; `web/privacy.html` lists only the device push token for these recipients. Veronel (Security & Compliance) decides whether the policy should also name the notification content (a story 9-4 follow-up).
- The owner confirms each legal basis above, the controller's legal name and address, and each provider's transfer terms.

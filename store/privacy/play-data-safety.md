# Google Play Data safety answers

- **Story:** 13.2 (privacy declarations and processing record)
- **Requirements:** NFR-P1, NFR-P4, NFR-P6, NFR-P7; rules S-9, T-1
- **Source of truth:** NFR-P1 (PRD) and the published privacy policy `web/privacy.html`
- **Status:** draft for Veronel (Security & Compliance) to check; the owner enters the answers in Play Console

Sign in with Apple is iOS only, so the Android app shares identity data only with Google Sign-In and Facebook Login (Meta). Firebase (Authentication and Cloud Messaging), Google Maps Geocoding and Microsoft Azure act as service providers processing data on Simian's behalf, so transfers to them are not "sharing" under Play's definition. Identity data is declared as shared with the sign-in providers (NFR-P6). On-device data (cart, recent searches, hidden reviewers, cached catalogue) is not collected.

## Overview

| Question | Answer |
|---|---|
| Does your app collect or share any of the required user data types? | Yes |
| Is all of the user data collected by your app encrypted in transit? | Yes (TLS only, NFR-S1) |
| Do you provide a way for users to request that their data is deleted? | Yes: in the app (Profile, Delete account) and through the deletion page `web/delete-account.html` |
| Is data used for tracking or advertising? | No |

## Data types

| Category | Data type | Collected | Shared | Shared with | Optional | Purposes | NFR-P1 item | Notes |
|---|---|---|---|---|---|---|---|---|
| Personal info | Name | Yes | Yes | Google Sign-In, Facebook Login (Meta) | No (required to sign in; guests provide none) | App functionality, Account management | display name | Identity data exchanged with the sign-in provider (NFR-P6). |
| Personal info | Email address | Yes | Yes | Google Sign-In, Facebook Login (Meta) | No (required to sign in; guests provide none) | App functionality, Account management | email | Identity data exchanged with the sign-in provider (NFR-P6). |
| Personal info | User IDs | Yes | Yes | Google Sign-In, Facebook Login (Meta) | No (required to sign in; guests provide none) | App functionality, Account management | Firebase UID | Firebase UID and the provider account ID (NFR-P6). |
| Personal info | Address | Yes | No | None | No (required to check out) | App functionality | delivery addresses | Sent to Google Maps Geocoding as a service provider only when an address is saved or edited. Not device location. |
| Personal info | Other info | Yes | No | None | No (required to sign in) | App functionality, Account management | avatar URL | [ASSUMPTION] Avatar URL from the sign-in provider. |
| Financial info | Purchase history | Yes | No | None | No (required to place an order) | App functionality | orders | Pretend orders, declared conservatively. No money changes hands for an order. |
| App activity | Other user-generated content | Yes | No | None | Yes | App functionality | reviews | Product reviews. |
| App activity | Other actions | Yes | No | None | Yes | App functionality | wishlist, preferences | [ASSUMPTION] Wishlist and preferences (notifications, language, currency). |
| Device or other IDs | Device or other IDs | Yes | No | None | Yes | App functionality | device push tokens | FCM push token, sent to Firebase Cloud Messaging as a service provider. Unregistered on sign-out. |
| Financial info | Tips (Play Billing purchases) | No | No | None | None | None | none | Handled entirely by Google Play Billing; never stored and no backend (NFR-P4). Not declared as Purchase history. |
| Financial info | Credit card, debit card or bank account number | No | No | None | None | None | none | No card entry at all. |
| Location | Approximate location | No | No | None | None | None | none | The app does not use device location. |
| Location | Precise location | No | No | None | None | None | none | The app does not use device location. |
| App activity | App interactions | No | No | None | None | None | none | No analytics in v1. |
| App activity | In-app search history | No | No | None | None | None | none | Recent searches stay on the device. |
| App info and performance | Crash logs | No | No | None | None | None | none | No crash reporting (no Crashlytics, no Sentry). |
| App info and performance | Diagnostics | No | No | None | None | None | none | Server logs carry only the C-9 allowlisted fields and no personal data. |

## Security practices and audience

| Question | Answer |
|---|---|
| Data encrypted in transit | Yes |
| Users can request data deletion | Yes |
| Committed to the Play Families Policy | No (the app is not designed for children) |
| Independent security review | No |
| Target audience | 13+ (target age groups 13-15, 16-17 and 18 and over; NFR-P7). The Everyone content rating describes content only. |
| Appeals to children | No |
| Privacy policy URL | The published URL of `web/privacy.html` (set in story 12-2) |

## Assumptions

- "Optional" follows Play's guidance: data a signed-in feature needs is marked required, even though signing in itself is optional.
- Firebase, Google Maps Geocoding and Microsoft Azure are treated as service providers (Play's sharing exemption). Veronel (Security & Compliance) checks this and the owner approves it.

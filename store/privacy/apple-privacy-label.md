# Apple App Privacy label answers

- **Story:** 13.2 (privacy declarations and processing record)
- **Requirements:** NFR-P1, NFR-P4, NFR-P6, NFR-P7; rules S-9, T-1
- **Source of truth:** NFR-P1 (PRD) and the published privacy policy `web/privacy.html`
- **Status:** draft for Veronel (Security & Compliance) to check; the owner enters the answers in App Store Connect

Simian declares only the server-side personal data NFR-P1 allows. Data that stays on the device (cart, recent searches, hidden reviewers, cached catalogue) is not collected in Apple's sense and is not declared. Guests have no server-side data; every collected item below exists only for signed-in users.

## Questions

| Question | Answer |
|---|---|
| Do you or your third-party partners collect data from this app? | Yes |
| Do you or your third-party partners use data for tracking? | No. There is no advertising, no analytics and no advertising identifier; the Facebook SDK has automatic app-event logging, advertiser-ID collection and auto-init off (NFR-P6). |
| Is the app made for kids (Kids Category)? | No |
| Target audience | 13+. Simian is not designed for children; this also keeps Facebook Login's 13+ minimum (NFR-P7). The 4+ age rating describes content only. |
| Privacy policy URL | The published URL of `web/privacy.html` (set in story 12-2) |

## Data types

Every collected type is linked to the user (it belongs to a signed-in account), is never used for tracking, and is used only for App Functionality.

| Data type | Collected | Linked to user | Used for tracking | Purposes | NFR-P1 item | Notes |
|---|---|---|---|---|---|---|
| Name (Contact Info) | Yes | Yes | No | App Functionality | display name | Display name from the sign-in provider (Google, Facebook, Apple). Shown publicly only as first name and last initial on reviews. |
| Email Address (Contact Info) | Yes | Yes | No | App Functionality | email | From the sign-in provider; with Sign in with Apple it may be a relay address. Never shown publicly. |
| Physical Address (Contact Info) | Yes | Yes | No | App Functionality | delivery addresses | Delivery addresses typed by the user, with coordinates from Google Maps Geocoding. This is not device location. |
| User ID (Identifiers) | Yes | Yes | No | App Functionality | Firebase UID | Firebase UID and the sign-in provider's account ID; identity data received from the providers (NFR-P6). |
| Device ID (Identifiers) | Yes | Yes | No | App Functionality | device push tokens | [ASSUMPTION] APNs / FCM push token, declared conservatively; not an advertising identifier. Unregistered on sign-out. |
| Purchase History (Purchases) | Yes | Yes | No | App Functionality | orders | Pretend orders, declared conservatively. No money changes hands for an order. |
| Other User Content (User Content) | Yes | Yes | No | App Functionality | reviews, wishlist | Product reviews and the wishlist. |
| Other Data Types | Yes | Yes | No | App Functionality | avatar URL, preferences | [ASSUMPTION] The avatar URL from the sign-in provider and preferences (notifications, language, currency). |
| Tips (StoreKit in-app purchases) | No | No | No | None | none | Handled entirely by the App Store; never stored and no backend (NFR-P4). Not declared as Purchase History. |
| Payment Info (Financial Info) | No | No | No | None | none | No card entry at all. |
| Precise Location | No | No | No | None | none | The app does not use device location. |
| Coarse Location | No | No | No | None | none | The app does not use device location. |
| Search History | No | No | No | None | none | Recent searches stay on the device. |
| Product Interaction (Usage Data) | No | No | No | None | none | No analytics in v1. |
| Advertising Data (Usage Data) | No | No | No | None | none | No advertising in v1. |
| Crash Data (Diagnostics) | No | No | No | None | none | No crash reporting (no Crashlytics, no Sentry). |
| Performance Data (Diagnostics) | No | No | No | None | none | No performance monitoring in v1. |
| Other Diagnostic Data (Diagnostics) | No | No | No | None | none | Server logs carry only the C-9 allowlisted fields and no personal data. |

## Assumptions

- The push token and the avatar URL have no exact Apple category; they are declared under Device ID and Other Data Types to stay conservative. Veronel (Security & Compliance) checks these and the owner approves them.
- Identity data is declared as collected and linked; under Apple's definitions passing it to the sign-in providers is not tracking.

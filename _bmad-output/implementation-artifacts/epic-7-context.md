# Epic 7 Context: Delivery notifications

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A signed-in user who opts in after their first order gets exactly one push notification at each delivery stage (shipped, out for delivery, delivered) and lands on that order's detail when tapping it. This lets users follow a pretend parcel without opening the app, while keeping permission prompts contextual (never at launch) and making sure a shared phone never receives another user's notifications.

## Stories

- Story 7.1: Devices contract (`POST /me/devices`, `POST /me/devices/unregister`)
- Story 7.2: Device tokens, `push_stage` jobs at order creation and the FCM sender
- Story 7.3: Mobile push opt-in, token registration and notification deep link

## Requirements & Constraints

- Only signed-in users register devices; guests register nothing and get no notifications.
- After OS permission is granted, the app registers its FCM token with `POST /me/devices`; a token refresh re-registers it.
- On sign-out the device's token is unregistered from that user (best effort) so it gets no further delivery notifications.
- The push token travels in the JSON request body, never in the URL (keeps tokens out of URLs and logs; logs must never contain tokens or personal data).
- One notification per stage, arriving within 15 minutes of the stage timestamp; no stage notification is ever sent twice.
- With the profile's delivery-notification preference off, nothing is sent; the preference and devices are read at send time.
- Launch never shows the OS permission dialog. After the first successful order (after the tip sheet closes) a one-line opt-in appears, then the OS dialog; declining stops further prompts.
- Tapping a notification from cold start, background or foreground opens the matching order detail; if the user is signed out, deleted, or the order is not theirs, the app opens Home in guest mode silently with no error.
- No marketing pushes. Notification copy is localised (English and Spanish).
- FCM is an external system: it must have an `Approved` row in the source register, sit behind the `push.enabled` kill switch, and degrade cleanly when off or blocked.

## Technical Decisions

- **Contract-first:** `backend/openapi/simian.yaml` (hand-written OpenAPI 3.0.3) changes first; the Dart `dart-dio` client in `mobile/packages/simian_api/` is regenerated from it, never hand-edited. The route-set test must match the YAML to the axum router; integration tests validate responses against the schema. Errors are `application/problem+json` with a stable `code`.
- Device endpoints are authenticated `/me` routes: Firebase ID-token bearer auth plus App Check, 401 `unauthenticated`, per-user rate limit (120/min, burst 30) answering 429 `rate_limited` with `Retry-After` - reuse the security schemes and shared responses already defined for `/me`.
- **Data:** `devices` table owned solely by `store::devices`; `devices.token` is `UNIQUE`; registering an existing token reassigns it to the caller; unregister removes it. Rows are tied to `users`.
- **Jobs:** `POST /orders` writes three `push_stage` jobs (`run_at` = `shipped_at`, `out_for_delivery_at`, `delivered_at`) in the same transaction as the order. `push_stage` is the only at-most-once kind: on failure marked `failed`, never re-sent; the reaper fails it if still `sending` after 10 minutes. Jobs carry `user_id` with `ON DELETE CASCADE` and never change order data. Runner polls every 30 s with `FOR UPDATE SKIP LOCKED`. Jobs for a blocked system wait as pending.
- **Outbound:** FCM calls go only through `integrations::http::OutboundClient` with `System::fcm` (`fcm.googleapis.com`); OAuth token via `google_oauth_token` (`oauth2.googleapis.com`).
- **Mobile:** notification taps (`getInitialMessage`, `onMessageOpenedApp`) are handled only by `core/push`, which hands them to `go_router`. `UserSession.signOut()` first calls `POST /me/devices/unregister` (best effort), then clears the `user` scope. The push adapter lives in `core/integrations/push` with its `/config` key `push.enabled`. Strings only in ARB files.
- Naming: JSON fields `snake_case`, timestamps RFC 3339 UTC with `Z`, job kinds `snake_case` verbs.

## UX & Interaction Patterns

- Opt-in is an in-place card on the order confirmation (not a sheet): "Want a ping when your parcel ships, heads out and arrives?" [Turn on] [Not now]; Turn on is followed by the OS dialog.
- Notification titles: "Your parcel has shipped 📦" / "Your parcel is out for delivery" / "Delivered! Your pretend parcel has arrived."; body: "Order #<order number>".
- Profile has a Notifications toggle (preference stored on the profile; built in epic 8).
- Deep link target: Orders tab -> that order's detail.

## Cross-Story Dependencies

- 7.1 depends on 4-1 (identity contract: `/me`, `bearerAuth`, `appCheck`, 401/429 responses).
- 7.2 depends on 7.1, 5-5 (orders API, stage timestamps), 2-5 (job runner), 2-4 (system blocks/holds).
- 7.3 depends on 7.2, 6-2 (mobile orders/detail screen), 5-6 (mobile checkout confirmation and tip sheet), 2-6 (mobile integration gate).
- Sign-out unregister (epic 4) and the notification preference toggle (story 8-3) use the 7.1 endpoints and the preference read by 7.2.

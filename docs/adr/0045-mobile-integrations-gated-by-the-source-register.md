# 0045. Gate every mobile provider SDK on an `Approved` register row, in code, before any switch or default

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4 (round 3, review findings SEC-7, SEC-13, SEC-15)
- **Rules touched:** S-1, S-8, NFR-P6, FR-4.AC-4, FR-4.AC-5, NFR-S6, C-12

## Context

ADR 0043 enforces register approval in the backend `OutboundClient`. The app talks to providers directly through their SDKs (Firebase core, Auth, Messaging, App Check; Google, Facebook and Apple sign-in; Google Maps; App Store and Play billing; the image CDN). Until now each was guarded only by its `/config` key, and with nothing cached the app uses the flavor's compiled defaults. A key set by `simian-seed flags set`, or a compiled default, could therefore turn on a system whose register row is not `Approved` (S-1). FR-4.AC-4 ships a provider only after approval. Spine AD-15, AD-16, AD-21.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Keep `/config` keys only; reviewers check that no key is on for an unapproved system | No build step | Approval stays a convention; compiled defaults are unchecked |
| B. The server forces client keys false for unapproved systems in `GET /config` | One place | The compiled defaults and a stale cache still decide while offline or before the first fetch |
| C. The mobile build embeds the register's approvals; an adapter whose rows are not all `Approved` is never initialised, whatever `/config` or the defaults say; the server also forces those keys false | Approval checked by code on both sides; compiled defaults cannot bypass it | A register change needs a new app build to enable a system (disabling stays instant) |

## Decision

Option C.

1. **Approval table.** `mobile/tool/gen_approvals.dart` parses `docs/source-register.md` into `mobile/lib/core/integrations/approvals.g.dart`: `(system, domain, status)` per row. The file is committed. CI runs the tool with `--check` and fails when it is stale, so a register change always reaches the next build.
2. **One adapter, named rows.** Each adapter in `mobile/lib/core/integrations/` declares the register rows it contacts: `firebase_core` (Firebase project rows), `auth` (Firebase Authentication), `auth_google`, `auth_facebook`, `auth_apple`, `push` (FCM), `integrity` (App Check), `maps` (Google Maps SDK), `tips_apple`, `tips_google` (store billing), `images` (the public CDN row, ADR 0043). Adapters that depend on Firebase also name the `firebase_core` rows. A test fails when an adapter names no row, or names a row the table does not have.
3. **Gate.** `IntegrationGate.enabled(adapter)` is true only when every named row is `Approved` **and** the adapter's `/config` key (or compiled default) is on. Approval is checked first and cannot be overridden by any key, default, flavor or environment. An adapter that is not enabled is never initialised: no SDK `initialize`, no plugin method call, no network. Its feature degrades exactly as when its key is off (ADR 0040).
4. **SDK start-up traffic.** No SDK starts itself:
   - Firebase: `Firebase.initializeApp` runs only inside the `firebase_core` adapter, after the gate. Android removes `com.google.firebase.provider.FirebaseInitProvider` from the merged manifest (`tools:node="remove"`). Messaging auto-init is off (`firebase_messaging_auto_init_enabled=false` on Android, `FirebaseMessagingAutoInitEnabled=NO` on iOS). Analytics is not a dependency, and its collection is deactivated in both manifests in case a transitive dependency adds it.
   - Facebook (NFR-P6): `AutoInitEnabled`, `AutoLogAppEventsEnabled` and `AdvertiserIDCollectionEnabled` are `false` in `Info.plist` and in the Android manifest meta-data. The SDK is initialised explicitly by `auth_facebook` only after the gate. No App Events call exists in the code.
   - Google Maps: the map widget is built only when `maps` is enabled; otherwise the static fallback from the UX spec is shown.
   - Images: the image loader fetches only URLs whose host is the `images` row's pinned CDN host; anything else shows the placeholder.

   A build test reads the merged Android manifest and `Info.plist` of each flavor and fails when any of these settings is missing.
5. **Authentication as a whole (SEC-15).** The client key `auth.enabled` switches the `auth` adapter. When it is off (or the rows are not approved), the app runs as a guest: no Firebase Auth call and no token refresh. The `user` scope is kept, not cleared; authenticated features show the unavailable state. Turning it back on resumes the session.
6. **Server mirror.** `GET /config` forces a client key to `false` when the server's embedded register (ADR 0043, `build.rs`) shows any of that adapter's rows as not `Approved`. A shared table `contract/client-integrations.yaml` maps each client key to its rows; both generators read it, and a test fails when the two sides disagree.
7. **Compiled defaults.** A test fails when a flavor's compiled default is `true` for an adapter whose rows are not `Approved` in the committed table. The gate makes such a default harmless anyway; the test keeps the defaults honest.

## Consequences

- With today's empty register, every mobile adapter is off: the app runs as a guest with placeholder images and no map, push, tips or integrity. Development uses the local fakes behind the same adapters.
- A newly approved system reaches users only with the next app release.
- The client-key list in ADR 0040 gains `auth.enabled`.

## Implementation status (story 2-6)

The decision stands. These notes record where the code differs today.

| Decision item | As built in story 2-6 | Open until |
|---|---|---|
| 1. Approval table | `approvals.g.dart` holds `approvedRows` (the names of `Approved` rows only), `adapterRows` and `keyAdapters` from `contract/client-integrations.yaml`. It does not hold `(system, domain, status)` tuples. CI job `mobile` runs `--check` | — |
| 2. Adapters | `Adapter` is an enum of the 11 adapters. Their rows come from the contract, and a test requires rows and a key for each. No adapter code exists yet | The first SDK story |
| 3. Gate | `IntegrationGate.keyOn` / `enabled` in `mobile/lib/core/integrations/integration_gate.dart`. `/config` switches are cached for 5 min in the `catalogue` scope, with fallback to `flavor_defaults.dart`. A running app does not re-read `/config` after the TTL or on resume | The first SDK story |
| 4. Start-up traffic | Main `AndroidManifest.xml` and `Info.plist` switch off Firebase init, FCM auto-init and the three Facebook settings. The test reads the source sets, not the merged manifest per flavor. Analytics collection is not switched off | A plugin story (merged-manifest check, Analytics keys) |
| 7. Compiled defaults | Tested. Every key is off in every flavor except `reviews.write_enabled`, which names no external system | — |

## Compliance

Implements S-1 and S-8 on the client, FR-4.AC-4 (a provider ships only after approval) and NFR-P6 for the Facebook SDK. Together with ADR 0043, no code path on server, seed or app contacts a system whose row is not `Approved`, whatever the flags say.

# Simian: initial specification

**App name:** Simian
**Version:** 0.7
**Date:** 5 December 2026
**Status:** approved by the owner on 5 December 2026. This file is the input to stage 1 (Pompiliu (Analyst), product brief).

**Changes from 0.1:** backend in Rust instead of Python/FastAPI (§2); guests browse without an account, and an account is created only when they want to buy (§3); optional real-money tips to the developer, for guests too, proposed after each order at $3 / $5 / $10 (§21); branding requirements for the team (§20); a recommended plan for the initial catalogue and its images (§17–§19); a section for security and compliance (§22) and a list of external systems (§23).

**Changes from 0.2:** the backend is deployed to Azure Container Apps in a named subscription, with 1 replica by default (§2, §2.3); Terraform is the infrastructure-as-code tool (§2.3); DPoP and app integrity checks for the mobile app are added as a brainstorming item, not a requirement (§22.1, OD-7); all code lives in this repository under `mobile/`, `backend/`, `terraform/` and `ansible/` (§2.4); Ansible runs database maintenance and TLS and Key Vault rotation (§2.5).

**Changes from 0.3:** OD-7 decided: app integrity (App Attest, Play Integrity) checked once per session plus per-user and edge rate limits is a requirement; DPoP is deferred to v2 (§22.1, §23, §25).

**Changes from 0.4:** tip implementation details (§21.3, §21.5, §22): fixed product IDs on both stores, prices shown from the store, purchase listener from app launch, pending purchases, the 3-day Android consume deadline, review submission and testing setup, and the store privacy declaration for tips.

**Changes from 0.5:** Sign in with Apple is iOS-only and is revoked on the device through Firebase; the backend holds no Apple token (§3.4, ADR 0046). The tip product IDs are no longer listed as per-environment configuration (§2.1); they are fixed in §21.3.

**Changes from 0.6:** one Azure environment, `prod` (§2.1, §2.3, §2.5). Simian reuses the Creative Sounds resources in the subscription (resource group, PostgreSQL server, Container Apps environment, Key Vault, container registry, Terraform state storage) and adds only its own database, container app, `simian-*` secrets and a dedicated state container `simian-tfstate`; it never changes the shared resources (§2.3, owner decision 6 December 2026).

---

## 1. Overview

A Temu-style mobile shopping application that **simulates** the full e-commerce experience without processing real transactions. Users browse a large product catalogue organised by category, add items to a basket, "pay" at checkout using pre-filled play cards, and track a simulated delivery to their address.

No real money moves for purchases. No real cards are stored. No goods are shipped. The single exception is the optional tip jar (§21), which takes real money through the App Store or Google Play and is kept visibly separate from the pretend checkout.

### 1.1 Goals

- Provide a realistic, polished end-to-end shopping UX, positioned as a shopping playground (entertainment), not a demo
- Exercise a complete mobile stack: guest browsing, accounts, catalogue, cart, checkout, order history, delivery tracking, push notifications, in-app purchase
- Avoid regulatory scope (PCI-DSS, GDPR obligations around payment data) by never handling payment instruments ourselves: pretend checkout uses hardcoded play cards, and real tips are handled entirely by the platform stores

### 1.2 Explicit non-goals

- Real payment processing for products
- Real fulfilment or logistics integration
- Storing user-entered credit card data (deliberately excluded, see §6.3)
- Our own payment flow for tips: tips use only the platform stores' in-app purchase (§21)

---

## 2. Technology Stack

| Layer | Choice | Notes |
|---|---|---|
| Mobile client | Flutter (latest stable) | iOS + Android flavors |
| Authentication | Firebase Authentication | Google, Facebook, Apple sign-in; used only when a guest creates an account (§3) |
| Push notifications | Firebase Cloud Messaging | APNs key configured for iOS; signed-in users only |
| Backend | **Rust (stable toolchain)** | REST API, acts as an OAuth2 resource server. Proposed crates: `axum` + `tokio` (HTTP), `sqlx` (Postgres, compile-time checked queries), `jsonwebtoken` (Firebase ID-token validation), `tracing` (structured logs). Loredan (Architect) confirms or changes the crates in an ADR at stage 4 |
| Seed and admin tooling | **Rust** | A CLI binary in the same Cargo workspace as the API, sharing its data model (§16) |
| Database | PostgreSQL | Catalogue, users, orders, addresses |
| Image CDN | Cloudflare R2 | Public URLs, no backend proxying |
| Maps | Google Maps (Flutter SDK) | Mobile map SDK is free; geocoding metered |
| Tips | Apple StoreKit 2 and Google Play Billing, through Flutter's `in_app_purchase` plugin | Consumable in-app products; the stores are merchant of record (§21) |
| Backend hosting | **Azure Container Apps (ACA)**, subscription `CREATIVE-SOUNDS` (`70368780-188c-47cf-b9f8-5263c0cfa9dd`) | The Rust API runs as one container app with **1 replica** by default; the replica count is a Terraform variable (§2.3). Keep image traffic off the backend |
| Infrastructure as code | **Terraform** | All Azure resources are defined in Terraform (§2.3) |
| Operations | **Ansible** | Database maintenance, TLS and Key Vault rotation (§2.5) |

### 2.1 Build flavors

Two flavors, `ios` and `android`, plus environment configuration for API base URL, Firebase project and Maps API key: `prod` (the Azure environment, §2.3) and `dev` (a local backend on the developer's machine; no Azure resources). The tip product IDs are not per environment: they are fixed in §21.3 and identical everywhere.

### 2.2 API contract

The API is contract-first: an OpenAPI document is written first and both the Rust server types and the Flutter client are generated or checked from it (`docs/standards/coding.md` C-3). How the Rust side is generated or verified against the contract is decided at stage 4.

### 2.3 Deployment and infrastructure

- **Target:** the Rust backend is packaged as a container image and deployed to **Azure Container Apps** in the Azure subscription **`CREATIVE-SOUNDS`** (ID `70368780-188c-47cf-b9f8-5263c0cfa9dd`).
- **One environment:** Simian has a single Azure environment, **`prod`**. There is no Azure `dev` or `staging`; development and tests run locally and in CI.
- **Shared resources (owner decision, 6 December 2026):** the subscription already hosts the Creative Sounds app. Simian **reuses** its resources and adds only its own items to them. It creates no resource group, PostgreSQL server, Container Apps environment, Key Vault, container registry or state storage account of its own.

| Existing resource (Creative Sounds) | Name | Simian adds |
|---|---|---|
| Resource group | `cs-dev-rg` (region `westeurope`) | Simian's own resources below go into this group |
| PostgreSQL Flexible Server 16 (Burstable `Standard_B1ms`, private endpoint, public access disabled, password auth) | `csdevpg` | A new database `simian` and Simian's own database roles. The existing database `cs` is never touched |
| Container Apps environment (Consumption profile, VNet-integrated) | `cs-dev-cae` | A new container app for the Simian API, 1 replica |
| Key Vault (RBAC authorization, private endpoint, public access disabled) | `creativesounds-dev-kv` | New secrets, all named with the prefix `simian-` |
| Container registry (Basic, admin user disabled) | `creativesoundsacr` (`creativesoundsacr.azurecr.io`) | Simian image repositories, for example `simian/api` |
| Terraform remote state: storage account in `cs-tfstate-rg` | `creativesoundstfstate` (existing containers `tfstate` and `medai-tfstate`) | A dedicated blob container **`simian-tfstate`** for Simian's state |
| Log Analytics workspace | none exists | See "Logs and alerts" below |

- **Ownership rule:** Simian's Terraform reads the shared resources only as `data` sources and never creates, changes, imports or destroys them. Simian's state holds only Simian's own resources (the `simian` database, the container app and its identity, role assignments scoped to Simian, `simian-*` secrets, Simian alerts). A `terraform destroy` of Simian must leave Creative Sounds untouched.
- **Private networking:** PostgreSQL and Key Vault accept traffic only through private endpoints in `cs-dev-vnet`. Anything that writes Key Vault secrets or connects to the database (Terraform for secret values, Ansible, migrations from outside the app) must run from inside that network (for example over the existing VPN) or use a path the architecture defines. Migrations at API startup run inside the environment and are not affected.
- **Logs and alerts (deferred, owner decision 6 December 2026):** the shared Container Apps environment has no log destination and the subscription has no Log Analytics workspace. The Terraform includes a Log Analytics workspace and the alert rules behind a flag that is **off** (`enable_log_analytics = false`); nothing of it is deployed now. When the owner turns it on, the owner also points `cs-dev-cae`'s logs at that workspace (Creative Sounds' logs then flow there too). Until then, monitoring is the scheduled `/readyz` health check. Any change to a shared resource is made by the owner only.
- **Replicas:** **1 replica** by default. The count is a Terraform input variable (for example `api_replicas`, default `1`). Minimum and maximum replicas are both set from it unless the architecture adds autoscaling later.
- **IaC:** **Terraform** defines every resource Simian owns. Nothing Simian owns is created by hand in the portal. The bootstrap of the state container `simian-tfstate` is the only owner step outside the main configuration.
- **Who does what:** Pacala (DevOps) writes the Terraform and runs `terraform plan` only. Applying the plan is done by the owner (repo policy: agents never run `terraform apply` or `destroy`).
- **Recorded in ADR 0048**, which replaces the earlier per-environment design of ADR 0041 (own resource group, server, environment, Key Vault and registry per environment).

### 2.4 Repository layout

All Simian code lives in **this repository** (`aserban-dev/simian`), a monorepo with one top-level folder per part:

| Folder | Contents |
|---|---|
| `mobile/` | Flutter app (iOS and Android) |
| `backend/` | Rust Cargo workspace: the API and the seed/admin CLI (§16) |
| `terraform/` | Terraform for all Azure resources (§2.3) |
| `ansible/` | Ansible playbooks for day-2 operations: database maintenance, TLS certificate and Key Vault secret rotation (§2.5) |

The existing factory folders (`orchestrator/`, `sdlc/`, `_bmad/`, `_bmad-output/`, `docs/`, `scripts/`, `.claude/`, `.github/`) stay where they are. Each product folder gets its own `CLAUDE.md` with its conventions.

The infrastructure standard (`docs/standards/infrastructure.md` I-1, I-2) and Pacala (DevOps)'s agent definition (`.claude/agents/devops-release.md`) name `terraform/` as the infrastructure folder.

### 2.5 Operations with Ansible

Terraform creates the Azure resources (§2.3); **Ansible** runs the recurring operations on them. Playbooks live in `ansible/`.

| Area | Playbooks must cover |
|---|---|
| **Database backup and restore** | On-demand backup of the PostgreSQL database to Azure storage, on top of the platform's automatic backups; restore of a chosen backup into a new or existing database; a restore test that proves a backup is usable |
| **Read-only database users** | Create, list and remove read-only roles (for support and reporting), with access limited to the tables they need |
| **Database password rotation** | Rotate the application's and the read-only users' database passwords, write the new values to Azure Key Vault, and restart or refresh the container app so it picks them up without downtime |
| **TLS certificate rotation** | Renew or replace the API's TLS certificates and update the Container Apps custom domain binding; report certificates close to expiry |
| **Key Vault secret and key rotation** | Rotate secrets and keys held in Key Vault (database credentials, third-party API keys where the provider allows it), keep the previous version until the app has switched, then disable it |
| **Related** | One inventory, `prod` (§2.3), variables for schedules and retention, and a dry-run (`--check`) mode where the modules support it. Playbooks act only on Simian's database `simian`, its roles and its `simian-*` secrets, never on Creative Sounds' |

Rules:

- Ansible connects to Azure APIs and to PostgreSQL only; it does not SSH into hosts (there are none: the API runs on Container Apps). PostgreSQL and Key Vault are private (§2.3), so playbooks run from inside `cs-dev-vnet` (for example over the existing VPN).
- Secrets come from Key Vault at run time; none are stored in the repo, in inventories or in logs (`docs/standards/coding.md` C-4).
- Agents write the playbooks and check them with `ansible-lint` and `ansible-playbook --syntax-check`. **Only the owner runs playbooks against a real environment**, the same as `terraform apply`.
- Whether rotations run on a schedule (for example from GitHub Actions) or by hand is decided at stage 4 by Loredan (Architect) in an ADR, together with the backup retention and the rotation intervals.

---

## 3. Access, Accounts and Authentication

### 3.1 Guest access (no account)

Anyone can open the app and use it without signing in. A guest can:

- Browse categories, search, filter and sort products
- Open product detail pages and read reviews
- Change language and currency (stored on the device only)
- Tip the developer (§21)
- Read the photo credits, privacy policy and about screens

The app never asks for an account on launch.

### 3.2 Actions that need an account

These actions open the account prompt (§3.3) instead of running, for a guest:

| Action | Why it needs an account |
|---|---|
| Add to basket | The basket belongs to a user, and every next step (checkout, orders) needs one |
| Open checkout or place an order | Orders and delivery addresses are stored per user |
| Save to wishlist | Stored per user |
| Write a review | Reviews are attributed to a user |
| Add a delivery address | Stored per user |
| Delivery notifications | Tied to a user's orders and devices |

The basket and orders tabs stay visible to guests; opening them shows a friendly empty state with a "Create an account" action (§13).

### 3.3 Account prompt and sign-up flow

1. A guest triggers an action from §3.2, for example taps "Add to basket".
2. A bottom sheet explains why an account is needed in one line ("Create a free account to fill your basket") and offers the providers (§3.4). It can be dismissed; the guest keeps browsing.
3. The first successful sign-in with a provider **creates** the account: the backend provisions the user row lazily on the first authenticated call (§3.5). There is no separate registration form.
4. After sign-in the app **completes the action the guest started** (the product lands in the basket) and returns to the same screen.
5. The guest's device preferences (language, currency) are copied to the new profile.

The same sheet offers "Sign in" for returning users; for social providers, sign-up and sign-in are the same step.

### 3.4 Providers

- Google Sign-In
- Facebook Login
- Sign in with Apple, **iOS only** (mandatory on iOS when other social logins are offered: App Store guideline 4.8). Android offers Google and Facebook only.

Firebase issues the ID token for every provider (§3.5); the backend never receives or stores an Apple token. When an Apple user deletes their account, the app revokes Sign in with Apple **on the device**: it re-authenticates with Apple, passes the fresh authorization code to Firebase (`revokeTokenWithAuthorizationCode`), then deletes the account (guideline 5.1.1(v)). The Apple key Firebase needs for revocation is entered in the Firebase console, not on the backend.

### 3.5 Token flow

1. The client authenticates through the Firebase SDK
2. The client obtains a Firebase ID token
3. The client sends it as `Authorization: Bearer <token>` on every call to an endpoint that needs an account; public endpoints (§15) are called without a token
4. The Rust backend validates the token: RS256 signature against Google's published Firebase signing keys (cached, refreshed per their cache headers), issuer `https://securetoken.google.com/<project-id>`, audience `<project-id>`, expiry and issued-at; then extracts the Firebase UID
5. On the first successful authenticated call, the backend provisions a user row keyed by the Firebase UID

### 3.6 Notes

- The backend never issues its own session tokens; the Firebase UID is the canonical user identity
- Token refresh is handled by the Firebase SDK on the device
- Sign-out returns the app to guest mode: it clears user-scoped caches (basket, orders, addresses, wishlist) but keeps the public catalogue cache
- **In-app account deletion is required** (App Store guideline 5.1.1(v); Google Play's account deletion policy): from the profile, a user deletes their account and all their data in the app, with a web URL for the same request listed in the stores (§22)

---

## 4. Product Catalogue

### 4.1 Data model (conceptual)

**Category**
- `id`, `slug`, `name` (localised), `parent_id` (nullable, supports nesting), `sort_order`, `image_url`

**Product**
- `id`, `sku`, `title` (localised), `description` (localised), `category_id`
- `base_price` (stored in a single base currency, see §8.2), `discount_percentage` (nullable)
- `rating_average`, `rating_count`, `stock_status`
- `created_at`, `updated_at`

**ProductImage**
- `id`, `product_id`, `cdn_path`, `sort_order`, `alt_text`
- `source`, `source_url`, `creator_name`, `license` (for the credits screen, §18.5)
- Multiple images per product; the first is the primary/thumbnail

**Review**
- `id`, `product_id`, `user_id`, `rating` (1–5), `comment`, `created_at`
- Seeded reviews for demo realism; signed-in users may add their own

### 4.2 Browsing features (guests and users)

- Category grid on home, drill-down into subcategories
- Product listing with pagination / infinite scroll
- Product detail page: image carousel, title, price, description, rating summary, review list
- **Search**: full-text across title and description (Postgres `tsvector` is sufficient at this scale)
- **Filters**: category, price range, minimum rating
- **Sorting**: price ascending/descending, rating, newest

---

## 5. Images and CDN

### 5.1 Approach

Images live in **Cloudflare R2** and are served over **public URLs**. The Flutter client fetches them directly. The backend stores only the path/URL reference and never proxies image bytes, which keeps bandwidth off the Azure-hosted API.

### 5.2 Access control: accepted trade-off

Public URLs are, by definition, accessible outside the app. This is **accepted** for a simulation app with non-sensitive stock imagery.

Options deliberately **not** taken (documented for future reference):
- Signed URLs with expiry: reintroduces a token round-trip per image
- Referer/hotlink protection: trivially spoofed, and awkward for native mobile clients

If protection becomes necessary later, Cloudflare signed URLs are the upgrade path.

### 5.3 Client-side handling

- Images cached on disk (`cached_network_image` or equivalent)
- Per-image placeholder and error fallback: a single failed image must never break a grid
- Appropriately sized variants (thumbnail and detail, produced by the seed pipeline, §19)

---

## 6. Cart and Simulated Checkout

All of §6 needs an account (§3.2).

### 6.1 Cart

- Add / remove / change quantity
- Cart persisted locally and (optionally) synced server-side per user
- Running subtotal in the user's active currency

### 6.2 Checkout flow

1. Review basket
2. Select delivery address (from saved addresses, or add new)
3. Select a play card
4. Confirm → backend creates an `Order`
5. Confirmation screen with order number, estimated delivery window, and the line "No real money moved"
6. The optional tip sheet ($3 / $5 / $10) is proposed on top of the confirmation (§21.3)

Checkout **requires connectivity**: it is not queued offline. The user is told so explicitly if offline.

### 6.3 Play cards (demo payment cards)

**No user-entered card data is ever collected or stored.** The app ships with a small set of hardcoded play cards, purely cosmetic:

- e.g. `4242 4242 4242 4242`, any name, any future expiry
- A "declined" play card to exercise the failure path

Play cards are styled as toys so they can never be mistaken for the real-money tip sheet (§21), even when the tip sheet appears right after an order.

Rationale: avoids PCI-DSS scope and GDPR obligations around payment data entirely.

---

## 7. Orders and Delivery Tracking

### 7.1 Order model

**Order**
- `id`, `user_id`, `created_at`, `total`, `currency`
- `delivery_address_id`
- `origin_lat`, `origin_lng` (fake warehouse assigned at checkout)
- `destination_lat`, `destination_lng` (geocoded delivery address)
- Status stage timestamps: `processing_at`, `shipped_at`, `out_for_delivery_at`, `delivered_at`

**OrderItem**
- `id`, `order_id`, `product_id`, `quantity`, `unit_price_at_purchase`, `title_snapshot`, `image_snapshot`

> Line items snapshot title/price/image so historical orders stay correct even if the catalogue changes.

### 7.2 Simulated delivery progression

At checkout the backend assigns **timestamps to all four stages up front**, spread across a plausible window. No background jobs, no cron, no live courier feed.

The client compares the current time against the stored timestamps to determine the present stage. This is deterministic, trivially testable, and looks entirely convincing.

### 7.3 Map tracking

- Backend returns `origin`, `destination`, and the delivery time window
- Client interpolates the parcel's position **along a straight line** between the two points based on the elapsed fraction of the window
- Google Maps widget renders the route polyline plus an animated marker
- All motion is computed **on-device**: the server stays stateless with respect to parcel position

**Future enhancement:** swap the straight line for a real road route (Directions API) without changing the data model.

### 7.4 Order history

- List of past orders, newest first
- Tap through to order detail: line items, totals, address, current delivery status, map
- Cached locally for offline viewing

---

## 8. Localisation, Currency, and Language

### 8.1 Language

- Detected automatically from the **device locale** via Flutter's built-in localisation
- Falls back to English if no translation exists
- User can override language in settings (guests: on the device; users: on the profile)

### 8.2 Currency

- **Default** derived from the device locale (Spain → EUR, US → USD)
- **Overridable**: for guests on the device, for users on their profile. Locale and currency preference are not always the same (e.g. an American living in Madrid)
- Prices stored **once** in a base currency in Postgres; conversion applied at display time
- Tip prices are **not** converted by the app: the stores show them in the user's store currency (§21)

### 8.3 Exchange rates

- **Phase 1:** hardcoded fixed conversion rates
- **Phase 2:** live rates from an exchange-rate API

Implementation requirement: all conversion goes through a **single currency service** with a stable interface. The rest of the app is blind to whether the rate is hardcoded or fetched, so the upgrade is a one-file change.

---

## 9. User Profile (signed-in users)

- Display name and avatar (from the auth provider; the mascot face as placeholder)
- **Multiple saved delivery addresses**, with one marked default
- Address fields geocoded to lat/lng **once at save time** and stored, which avoids repeat Geocoding API calls
- Wishlist / favourites: save products for later, accessible from profile
- Notification preferences
- Language and currency overrides
- Sign out (back to guest mode); **delete account** in the app (§3.6)

---

## 10. Push Notifications

- Firebase Cloud Messaging for both platforms; signed-in users only
- **iOS setup:** create an APNs authentication key in the Apple Developer account and upload it to the Firebase project; Firebase then talks to APNs on our behalf
- Triggers: delivery stage changes (shipped, out for delivery, delivered), plus optional promotional messages
- Tapping a notification deep-links to the relevant order detail screen
- Permission requested contextually (after the first order), not on first launch

---

## 11. Offline Behaviour and Caching

### 11.1 Strategy: cache-then-network

Show cached content **immediately**, then refresh from the backend in the background and update the UI. Applies to guests and users alike.

### 11.2 What is cached

| Data | Store | Behaviour |
|---|---|---|
| Catalogue (categories, products) | Drift or Hive | Cache-first, background refresh; guests and users |
| Product images | Disk cache | Previously viewed images load offline |
| Order history | Drift or Hive | Last known state viewable offline; users only |
| Cart | Local, authoritative | Fully usable offline; users only |
| Checkout | Not cached | Requires connectivity; user told explicitly |
| Tips | Not cached | Requires connectivity and the store; user told explicitly |

### 11.3 Cache invalidation

- Time-based TTL on catalogue data
- Pull-to-refresh forces a fetch
- User-scoped caches cleared on sign-out and account deletion

---

## 12. Error States

**Principle:** never surface a raw error; always explain what happened and offer a next step.

- **Distinguish** failure types: no internet connection, backend unreachable, backend error response, single image failed to load, store purchase failed or cancelled
- **Always offer retry**: never a dead end
- **Degrade gracefully**: one broken image shows a placeholder, it does not break the grid
- **Prefer inline, gentle messaging** over modal alert dialogs
- Show a persistent but unobtrusive offline banner when connectivity is lost
- Loading states use skeletons/shimmer rather than bare spinners where a layout is predictable
- A cancelled tip is not an error: return quietly to the previous screen

---

## 13. Empty States

Every empty state is **helpful, not blank**: a mascot illustration (§20), a friendly line of copy, and a clear action out.

| Screen | Message | Action |
|---|---|---|
| Basket, guest | "Make an account to start filling a basket" | Create an account |
| Empty basket | "Your basket's feeling lonely" | Browse products |
| Orders, guest | "Your pretend parcels will show up here" | Create an account |
| No orders yet | "No orders yet" | Start shopping |
| Empty wishlist | "Nothing saved yet" | Browse products |
| No search results | "Nothing matched that search" | Clear filters / suggestions |
| No addresses | "Add a delivery address" | Add address |

---

## 14. Responsive and Adaptive Layout

The same app reflows by screen size rather than stretching a fixed phone design.

- **Breakpoints** drive layout switching, not just scaling
- Product grid: ~2 columns on phone, 4–5 on tablet
- Tablet may use **master–detail** (list left, product right); phone navigates between separate screens
- Both portrait and landscape supported on tablets
- Respect safe areas, notches, and dynamic island

### 14.1 Accessibility

- Scalable text honouring the OS font-size setting (no hardcoded font sizes that break at 200%)
- Sufficient colour contrast (WCAG AA for every text/background pair of the palette, §20); do not rely on colour alone
- Semantic labels on interactive elements and images for screen readers
- Minimum touch target sizes

---

## 15. Backend API (indicative)

Endpoints marked **public** are callable without a token (guests). All others require a valid Firebase ID token.

| Method | Path | Access | Purpose |
|---|---|---|---|
| GET | `/categories` | public | Category tree |
| GET | `/products` | public | List; supports `category`, `q`, `min_price`, `max_price`, `min_rating`, `sort`, pagination |
| GET | `/products/{id}` | public | Product detail incl. images |
| GET | `/products/{id}/reviews` | public | Reviews, paginated |
| POST | `/products/{id}/reviews` | account | Add a review |
| GET | `/me` | account | Profile (provisions the user on first call) |
| PATCH | `/me` | account | Update preferences (language, currency) |
| DELETE | `/me` | account | Delete the account and all of the user's data |
| GET/POST/PATCH/DELETE | `/me/addresses` | account | Saved addresses (geocoded on write) |
| GET/POST/DELETE | `/me/wishlist` | account | Wishlist |
| POST | `/orders` | account | Create order: assigns stage timestamps and origin warehouse |
| GET | `/orders` | account | Order history |
| GET | `/orders/{id}` | account | Order detail incl. tracking payload |
| POST | `/me/devices` | account | Register FCM token |
| GET | `/credits` | public | Image sources and creators for the credits screen |

Tips need no backend endpoint in phase 1 (§21.4).

---

## 16. Admin and Data Seeding

### 16.1 Phase 1: seed tool

A **Rust CLI** (`simian-seed`, in the backend's Cargo workspace) that:
- Ingests and normalises product data (§17)
- Resolves, processes and uploads images to Cloudflare R2 and writes back the public paths (§18, §19)
- Generates plausible seeded reviews and ratings
- Is run by a human or CI job, never by the API at runtime

### 16.2 Phase 2: admin web interface

Deferred. A simple web UI for CRUD on categories, products and images, served by the same Rust backend with a separate admin auth path.

---

## 17. Initial Catalogue: Product Data

Target catalogue shape, using Temu as the reference: broad, cheap, non-perishable consumer goods. **No food or beverages.** Target size for the first public release: **2,000–5,000 products** across 8 top-level categories, enough to exercise infinite scroll, search and filters.

### 17.1 Recommended approach

Real retailer data carries real brand names and copyrighted product photos, which a public app must not show. So the catalogue is built in two layers:

| Layer | Source | Used for | In public builds? |
|---|---|---|---|
| Templates | **DummyJSON** (`dummyjson.com/products`, ~200 products, 24 categories, no key) | Field shapes, category mix, price bands, review style | Its records: no. Its structure: yes |
| Generated catalogue | **Deterministic generator** in `simian-seed`: per category, titles from templates (attribute + material + item + variant, e.g. "Ribbed Cotton Crew Socks, 5-Pack"), templated descriptions, synthesised prices (§17.3) and ratings | The actual 2,000–5,000 products | **Yes** |
| Dev fixtures | DummyJSON records with their own images; FakeStoreAPI (~20 products) | Local development and tests | No |

Generated titles contain **no real brand names**. The generator is seeded per product ID, so every run produces the same catalogue.

### 17.2 Category map

| App category | DummyJSON template categories | Gaps filled by the generator |
|---|---|---|
| Clothing | `mens-shirts`, `womens-dresses`, `tops` | Underwear, socks, loungewear |
| Shoes | `mens-shoes`, `womens-shoes` | Slippers, kids' shoes |
| Phones & accessories | `smartphones`, `mobile-accessories` | Cases, cables, chargers (generic) |
| Computers | `laptops`, `tablets` | Peripherals |
| Sport | `sports-accessories` | Sports apparel |
| Bags & accessories | `womens-bags`, `sunglasses`, `mens-watches`, `womens-watches`, `womens-jewellery` | |
| Beauty | `beauty`, `fragrances`, `skin-care` | |
| Home | `furniture`, `home-decoration`, `kitchen-accessories` | Storage, textiles |

**Excluded on ingest:** `groceries` (food), `vehicle`, `motorcycle`.

### 17.3 Price synthesis rules

Prices are generated deterministically so seeds are reproducible:

- Assign a plausible band per category (e.g. underwear €4–15, t-shirts €6–25, trainers €15–60, smartphones €90–900, laptops €250–1,500)
- Bias toward the low end of each band to match the Temu feel
- Use "charm pricing" endings (`.99`, `.49`)
- Give a subset a `discount_percentage` and a struck-through original price
- Seed the RNG with the product ID so repeated runs produce identical data

### 17.4 Sources not used

| Source | Why not |
|---|---|
| Kaggle "Fashion Product Images" and similar scraped retail datasets | Real brands and retailer photography; licence unclear for a public app |
| Datafiniti electronics pricing | Real brands; only useful for price bands, which §17.3 already covers |
| Open Food Facts | Food is out of scope |

---

## 18. Initial Catalogue: Images

The seed tool downloads images once, processes them and re-hosts them on R2 (§5), so a source must **allow downloading and re-hosting**.

### 18.1 Recommended sources

| Source | Role | Why | To verify before use |
|---|---|---|---|
| **Pixabay API** | Primary product images | Its API docs forbid permanent hotlinking and tell apps to **download images to their own server**, which is exactly our R2 model. Free key, permissive content licence | Rate limit and caching rules; ban on systematic mass downloads (keep pools small, §19.2); attribution where results are shown |
| **Pexels API** | Secondary pool where Pixabay is thin | Large library, free key, attribution requested ("Photo by … on Pexels") | Whether its API terms allow re-hosting on our CDN (not confirmed) |
| **Openverse** | Gap filler | Search across openly licensed images | Use **only CC0 and Public Domain Mark** results, to avoid attribution and share-alike duties per image |
| **Burst by Shopify** | Hand-picked category banners and home hero images | Purpose-made e-commerce photography | No API; the site appears to be in maintenance mode: download a small set by hand, keep the licence page |
| **Lorem Picsum** | Placeholders | No key; for layout and skeleton testing in dev only | Never in public builds |

### 18.2 Sources not used

| Source | Why not |
|---|---|
| Unsplash API | Its API guidelines require hotlinking from Unsplash's CDN, which conflicts with re-hosting on R2 |
| DummyJSON and Kaggle images | Licence unclear for a public app; dev fixtures only |

### 18.3 Optional: generated product images

If stock pools look too generic for some categories, product shots can be generated with an image model in one consistent style (white background, soft shadow). The owner decides; it costs money per image and needs a short ADR on the model's terms. Not part of phase 1.

### 18.4 Image rules

- Product shots only: no visible brand logos, no recognisable people where avoidable (queries favour "product, white background")
- One primary image per product, plus 0–2 extra images from the same category pool. Stock libraries do not have several angles of the same item, so the carousel shows related shots, not the same product from other sides
- Every image keeps its source, source URL, creator and licence (§4.1)

### 18.5 Attribution in-app

A **"Photo credits"** screen under Settings lists the sources and, per image, the creator with a link, served from `/credits` (§15). This meets Pexels' and Pixabay's attribution requests and costs one static screen.

---

## 19. Image-to-Product Mapping Pipeline

Products are generated and images come from stock pools, so the seed tool binds them deterministically and stores the result as `ProductImage` rows (§4.1).

### 19.1 Strategy

Resolve images by **category-keyed search**, never by product title: searching "Ribbed Cotton Crew Socks, 5-Pack" returns little; "socks product white background" returns usable shots.

### 19.2 Category → search-query map

Maintain an explicit lookup so results stay on-brief and repeatable:

| Category | Query |
|---|---|
| `mens-shirts` | `mens shirt flat lay white background` |
| `underwear` | `folded underwear product photography` |
| `womens-shoes` | `womens shoes product white background` |
| `sportswear` | `activewear clothing flat lay` |
| `smartphones` | `smartphone product shot white background` |
| `laptops` | `laptop product photography white background` |

Fetch a **pool** of 30–60 images per sub-category, then deal them out to products in that sub-category round-robin. This avoids every t-shirt sharing one photo while keeping API calls in the low hundreds.

### 19.3 Pipeline steps

1. **Generate** product records (§17) into a staging table
2. **Normalise** into the schema in §4.1: map categories, drop excluded ones, synthesise prices
3. **Resolve images** per §19.1–19.2
4. **Process**: resize to a standard set (thumbnail 300 px, detail 1200 px), convert to WebP, strip EXIF
5. **Upload** to R2 under a deterministic key: `products/{product_id}/{index}.webp`
6. **Persist** `ProductImage` rows with `cdn_path`, `sort_order`, attribution fields and `alt_text` (generated from category and title for screen readers, §14.1)
7. **Verify**: assert every product has at least one image and every `cdn_path` returns HTTP 200; fail the run loudly if not

### 19.4 Implementation requirements

- **Idempotent**: re-running must not duplicate rows or re-upload unchanged images; key on source ID
- **Cached downloads**: keep a local copy of fetched images so re-runs do not hit the image APIs again
- **Deterministic**: seed the RNG with the product ID so the same product always gets the same photos
- **Attribution captured** for the credits screen (§18.5)
- **Rate-limit aware**: throttle to each source's limits, recorded in `docs/source-register.md`
- **Manual override**: a simple CSV of `product_id, image_url` that wins over automatic resolution, for fixing the handful of comically wrong matches that always appear

---

## 20. Branding

The team generates the branding as part of the run. Safta (UX Designer) owns it at stage 2, in `DESIGN.md` and the brand assets it references. The owner chooses among the proposed variants.

| Element | Requirement |
|---|---|
| Name | **Simian** |
| Logo | A monkey. Propose **several variants** (at least three, with different concepts), each shown as an app icon at small sizes (24–60 px) on light and dark backgrounds. Original artwork only; note a trademark check for the name and mark before launch |
| Colours | A full palette for light and dark themes, with every text/background pair meeting WCAG AA (§14.1) |
| Fonts | Typefaces for titles and body, licensed for bundling in a mobile app (for example SIL Open Font License) |
| Store presence | App Store texts (name, subtitle, promotional text, keywords, description) and Google Play texts (title, short description, full description), each within the store's character limit. The texts present Simian as a complete app where purchases are pretend (§22), and mention that tips are optional real payments (§21) |
| Voice | Tone of voice for in-app copy, with examples; anything near a "pay" button makes clear it is pretend; no fake urgency |
| Store assets | App icons per platform (iOS 1024 px, Android adaptive icon), Android notification icon, Google Play feature graphic, screenshot plan |

---

## 21. Support Simian: Optional Tips

### 21.1 Requirement

Anyone, **including guests**, can give the app owner a small, optional tip. A tip unlocks nothing.

### 21.2 Feasibility analysis

| Question | Finding | Consequence |
|---|---|---|
| Can tips use an external link (PayPal, Ko-fi, Stripe)? | Apple: tips to a developer that is not an approved nonprofit go through In-App Purchase. App Review has rejected an external "Tips" link (guideline 3.1.1; the nonprofit exception in 3.2.1(vi) does not apply to an individual). Google: donations to a recipient that is not tax-exempt must use Google Play Billing or be removed; Google relaxed its billing rules in late 2025, but how that applies to tips is not confirmed | **Use the stores' in-app purchase on both platforms.** No external donation links in the app |
| Can guests tip without an app account? | Yes. In-app purchase is tied to the device's Apple ID or Google account, not to our account system. The purchase needs no user ID from us | Guests and users see the same tip jar |
| Does it bring real-payment compliance into scope? | No card data reaches the app or backend. The stores process the payment, act as merchant of record, collect VAT/sales tax and handle refunds | PCI-DSS stays out of scope; only the stores' developer agreements apply |
| What does it cost? | The stores keep a commission on each tip (15% under both stores' small-business programmes, if enrolled) | Net tip is about 85% of the price |
| Is a tip tax-deductible for the giver? | No: the owner is not a charity. Copy must say "tip" or "support", never "donation to a cause" | Copy rule in §21.3 |
| Does a real-money feature clash with a pretend-payment app? | It could confuse users and App Review if the two look alike | The tip jar uses only the native store sheet and real-money wording; play cards never appear there (§6.3) |

**Verdict: feasible for guests and users**, with platform in-app purchase as the only payment path. Veronel (Security & Compliance) re-checks the current guideline text at stage 3.

### 21.3 Behaviour

- **After an order is created**, the app proposes the tip screen: once the order confirmation (§6.2 step 5) is shown, a tip sheet offers **$3, $5 and $10**. It has a clear "Not now" that closes it at once; it never blocks the order confirmation or the order itself
- Other entry points, for guests and users: Settings → "Support Simian", and the About screen
- Three **consumable** in-app products at **$3, $5 and $10** (USD reference prices), with the **same product IDs on both stores**: `simian.tip.3`, `simian.tip.5`, `simian.tip.10`. These IDs are fixed: Apple never allows a deleted product ID to be reused
- **Prices come from the store:** the app loads the products from the store and shows the store's localised price string (for example "€3,49"); it never displays a hard-coded "$3". If the products cannot be loaded, the tip entry points show an unavailable message instead of prices
- Screen copy states: "This is a real payment through the App Store / Google Play. It's optional and unlocks nothing."
- After a successful purchase: a thank-you screen with the mascot; the purchase is then **finished** (iOS `finishTransaction`) or **consumed** (Android). On Android this must happen within 3 days or Google refunds the purchase automatically
- **Purchase listener from app launch:** the app subscribes to the store's purchase updates when it starts, not only when the tip screen is open, so purchases that complete later (Ask to Buy, slow payment methods, the app killed mid-purchase) are still finished or consumed and thanked once
- **Pending purchases:** a purchase awaiting approval or payment shows "Waiting for approval…" with no thank-you; the thank-you appears only when the store reports it complete. A pending purchase that is later declined closes quietly
- Cancel returns quietly; a failure shows an inline message with retry (§12)
- Needs connectivity; offline, the entry point explains why it is unavailable

### 21.4 Backend

None in phase 1: the app verifies and finishes the purchase on the device and stores nothing about it. Server-side receipt validation or a "supporters" count is a later option and would need an ADR (personal data, §22).

### 21.5 Owner prerequisites

- Apple: Paid Apps Agreement accepted, banking and tax forms completed (W-8BEN if the owner is outside the US), three consumable products created in App Store Connect with the IDs in §21.3. The first products must be **submitted for review together with an app version**, each with a review screenshot
- Google: payments profile set up in Play Console, three in-app products created with the IDs in §21.3
- Both: enrol in the small-business commission programmes if eligible
- **Testing setup**, so Eufrosina (QA) can test tips without real charges:
  - Apple: a StoreKit configuration file in the Xcode project for local tests, and Sandbox tester accounts in App Store Connect for TestFlight builds
  - Google: License tester accounts in Play Console, and the app uploaded to at least the **internal testing track** (products are not returned to an app that has never been uploaded)

---

## 22. Security, Privacy and Compliance

Veronel (Security & Compliance) turns this section into the TBD rules of `docs/standards/security-compliance.md` at stage 3.

- **Personal data stored:** for users only: Firebase UID, display name, email and avatar URL from the provider, delivery addresses with coordinates, orders, wishlist, reviews, device push tokens, preferences. Guests: none on the server.
- **Not stored:** card data (none collected), tip purchases (§21.4), IP addresses in logs.
- **GDPR:** EU users are expected. Needs a privacy policy (URL in both stores), in-app account deletion that erases the user's data (§3.6), data minimisation, and a data processing record covering Firebase, Google Maps and Azure.
- **Store declarations:** Apple privacy "nutrition label" and Google Play Data safety form, consistent with the list above. Tip purchases are handled entirely by the stores and are not collected by Simian, so they are not declared as purchase history.
- **Store positioning risk:** App Store guideline 2.2 rejects "demos, betas and trial versions". Simian must be presented as a complete entertainment app (a shopping playground), never as a demo or test app, in the listing and in the app.
- **Pretend payments:** every checkout screen says no real money moves; listing texts say the same (§20).
- **Age rating:** no user-generated content beyond reviews (moderation: report and remove), no real purchases except tips. Expected rating: 4+ / Everyone; confirm in the store questionnaires.
- **Licences:** image licences and attributions tracked per image (§18); fonts licensed for app bundling; logo is original work (trademark search before launch, §20).

### 22.1 Mobile app protection: app integrity (DPoP deferred to v2)

**Decided by the owner (OD-7, 5 December 2026)**, after a brainstorming session (`_bmad-output/brainstorming/brainstorm-dpop-vs-app-integrity-2026-12-05/`).

**Threat model.** Simian holds no money (purchases are pretend; tips go through the stores), so the threat is abuse, not theft: request floods and scripted or multi-account abuse of the API.

**Requirements (v1):**

- **App integrity, checked once per session:** the app proves it is a genuine, unmodified Simian build on a genuine device using **Apple App Attest** on iOS and the **Google Play Integrity API** on Android, then uses a short-lived integrity token on its API calls. Integrity is not checked on every request (Play Integrity quotas and latency).
- **Per-user rate limits** on the API; app integrity cannot tell a bot driving a genuine app from a person.
- **Rate limiting at the edge** in front of Container Apps for the public guest endpoints (§15): they need no token, so a flood needs neither the app nor an account.

**Decided at stage 4 by Loredan (Architect) with Veronel (Security & Compliance), in an ADR:** whether to use App Attest and Play Integrity directly or through **Firebase App Check**; the integrity token lifetime; whether write calls (`POST /orders`, `POST /reviews`) use single-use (replay-protected) tokens; behaviour on rooted or jailbroken devices; and the rate-limit values.

**Accepted risk until v2:** the token issued after the integrity check is a bearer token, so it can be replayed from another machine until it expires. A short lifetime and the rate limits keep this small.

**Each service adopted** is an external system in §23 and needs a source-register row.

---

## 23. External Systems

Each system below needs a row in `docs/source-register.md`. Only the owner sets it to `Approved`; until then, stories that use it stay blocked.

| System | Used for | When | Personal data sent |
|---|---|---|---|
| Firebase Authentication | Accounts | Runtime | Yes (identity) |
| Firebase Cloud Messaging / APNs | Delivery notifications | Runtime | Push token |
| Google Maps SDK and Geocoding API | Map, address coordinates | Runtime | Delivery address (geocoding) |
| Cloudflare R2 | Image hosting | Runtime (client), seed (upload) | No |
| Azure (subscription `CREATIVE-SOUNDS`) | Backend on Container Apps, Postgres; managed with Terraform | Runtime, deploy | Yes (hosts user data) |
| Apple App Store / StoreKit | Tips | Runtime | Handled by Apple |
| Google Play Billing | Tips | Runtime | Handled by Google |
| Pixabay API, Pexels API, Openverse | Product images | Seed only | No |
| Burst by Shopify | Hand-picked banners | Manual, once | No |
| DummyJSON, FakeStoreAPI | Templates, dev fixtures | Seed and dev only | No |
| Apple App Attest | App integrity on iOS (§22.1) | Runtime | No (device attestation only) |
| Google Play Integrity API | App integrity on Android (§22.1) | Runtime | No (device attestation only) |
| Firebase App Check | Only if chosen at stage 4 to wrap the two above (§22.1) | Runtime | No |
| Exchange-rate API | Live rates | Phase 2 | No |

---

## 24. Cost Notes

- **Google Maps mobile SDK**: free for rendering maps in the app
- **Geocoding API**: metered with a monthly free cap; mitigated by geocoding each address **once** on save
- **Cloudflare R2**: no egress fees, which is why images bypass the backend
- **Firebase Auth / FCM**: free at demo scale
- **Store commission on tips**: 15–30% of each tip (§21.2)
- **Developer accounts**: Apple Developer Program (yearly fee) and Google Play (one-time fee)
- **Generated images** (§18.3), if chosen: per-image cost

Verify current pricing before launch; Google's Maps Platform pricing model changed in 2025 to per-SKU free caps.

---

## 25. Open Questions and Owner Decisions

Decisions the owner makes before or during the run:

| # | Decision | Default if not decided |
|---|---|---|
| OD-1 | Which logo variant, from those Safta (UX Designer) proposes at stage 2 | The UX Designer's recommendation |
| OD-2 | Tip amounts | **Decided: $3 / $5 / $10**, proposed after each order (§21.3) |
| OD-3 | Use Pexels if re-hosting is confirmed, or Pixabay + Openverse only | Pixabay + Openverse only |
| OD-4 | Generated product images (§18.3) | No |
| OD-5 | Store category: Entertainment, Lifestyle or Games › Simulation | Entertainment |
| OD-6 | Approve each external system in `docs/source-register.md` | Nothing is approved by default |
| OD-7 | Mobile app protection (§22.1) | **Decided: app integrity (App Attest, Play Integrity) checked once per session, plus rate limits; DPoP deferred to v2** |

Future work:

- Real road-following delivery routes via Directions API
- Live exchange-rate API integration
- Admin web interface
- Signed CDN URLs if image protection becomes a requirement
- Server-side cart sync across devices
- Analytics / crash reporting (Firebase Crashlytics)
- Server-side tip receipt validation (§21.4)
- **v2 TODO: DPoP (RFC 9449)** so the token issued after the integrity check cannot be replayed from another machine (§22.1). Preferred design from the brainstorming session: generate the DPoP key in the Secure Enclave / Android Keystore and attest it once with App Attest / Play Integrity, so each key stands for one genuine install; the key's thumbprint then also serves as a rate-limit key that is expensive to multiply. Firebase ID tokens cannot be DPoP-bound, so this needs backend-issued short-lived tokens and a change to §3.6

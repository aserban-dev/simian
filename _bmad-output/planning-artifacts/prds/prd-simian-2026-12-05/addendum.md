---
title: "PRD Addendum: Simian"
created: 2026-12-05
updated: 2026-12-05
---

# Addendum: detail for downstream documents

The PRD states capabilities. This file holds the technical "how" the spec already fixes or proposes, so Loredan (Architect), Safta (UX Designer) and Pacala (DevOps) find it in one place. Spec sections (§n) refer to `docs/initial-spec.md` v0.5, which stays the source.

## Stack given by the spec (§2) — for Loredan (Architect) to confirm in ADRs

- Mobile: Flutter (latest stable), flavors `ios` and `android`, environments `dev` (local backend) and `prod` (spec v0.7 §2.1). Local stores: Drift or Hive (§11.2). Images: `cached_network_image` or equivalent (§5.3). Tips: Flutter `in_app_purchase` over StoreKit 2 and Play Billing (§2).
- Backend: Rust stable; proposed `axum` + `tokio`, `sqlx`, `jsonwebtoken`, `tracing`. Seed CLI `simian-seed` in the same Cargo workspace (§16.1).
- Data: PostgreSQL; search with `tsvector` (§4.2).
- Images: Cloudflare R2 public URLs (§5); signed URLs are the later upgrade path (§5.2).
- Auth and push: Firebase Authentication, FCM with an APNs key (§3, §10).
- Hosting: Azure Container Apps, subscription `CREATIVE-SOUNDS`, 1 replica via a Terraform variable (§2.3). Terraform for all Azure resources; Ansible for day-2 operations (§2.5).
- Repository layout: `mobile/`, `backend/`, `terraform/`, `ansible/`, each with its own `CLAUDE.md` (§2.4).

## Indicative API surface (§15)

Public: `GET /categories`, `GET /products` (`category`, `q`, `min_price`, `max_price`, `min_rating`, `sort`, pagination), `GET /products/{id}`, `GET /products/{id}/reviews`, `GET /credits`.
Account: `POST /products/{id}/reviews`, `GET|PATCH|DELETE /me`, `/me/addresses` (CRUD), `/me/wishlist` (GET/POST/DELETE), `POST|GET /orders`, `GET /orders/{id}`, `POST /me/devices`.
PRD additions the contract needs: review report (FR-17.AC-5), idempotency key on `POST /orders` (FR-21.AC-5), device unregistration on sign-out (FR-9.AC-3). Note that `min_price`/`max_price` arrive in the display currency and must be converted to the base currency through the same currency rules as FR-31 before querying.

## Decisions the spec assigns to stage 4

- Crates; PostgreSQL offering; registry; Terraform state backend; region; secret delivery to the container app (§2.3).
- OpenAPI generation or verification on the Rust side (§2.2).
- Rotation schedule (GitHub Actions or manual), backup retention and intervals (§2.5).
- App Attest/Play Integrity directly or via Firebase App Check; integrity token lifetime; single-use write tokens; rooted/jailbroken behaviour; rate-limit values; edge rate-limit product (§22.1).
- New from the PRD: the delivery-notification trigger (FR-37.AC-3). Stage progression has no background job (§7.2), yet FCM sends at stage times need something to fire them. Options: a scheduled send per stage created at order time (for example a lightweight scheduler or queue with delayed delivery), or on-device local notifications scheduled from the stage timestamps (needs no server, but is not FCM and does not reach a second device). The PRD only fixes the observable behaviour.

## Data model notes (§4.1, §7.1)

- Category, Product, ProductImage, Review, Order, OrderItem as in the spec. PRD adds: a review report flag or table (FR-17.AC-5); an address snapshot on Order (FR-33.AC-4); a play-card identifier on Order (FR-22.AC-4); notification preference and language/currency on the user.
- Base currency EUR (PRD assumption, FR-30.AC-3).

## For Safta (UX Designer)

- Branding deliverables (§20): at least three logo concepts, light/dark palette with every pair WCAG AA, bundle-licensed fonts, store texts within limits, store assets and a screenshot plan.
- Play cards versus tip sheet: separation is a hard requirement (FR-22.AC-3, FR-48). Play cards toy-like; tip sheet plain and serious, native store sheet only.
- Empty-state copy (§13) and voice: no fake urgency anywhere.
- "Temu-style" means the catalogue genre only; avoid its name, trade dress and look.

## For Eufrosina (QA)

- Tip testing needs a StoreKit configuration file, Sandbox testers, Play licence testers and an internal-track upload (§21.5).
- Pure-function tests for stage derivation (FR-26.AC-2) and marker interpolation (FR-27.AC-2).

## Draft source-register rows (PRD §8) — for Veronel (Security & Compliance) to check, the owner to enter

Spec §23 does not list the sign-in identity providers. These drafts use the register's columns. Terms, limits and the Checked date are left for Veronel's check; only the owner sets the status.

| System | Domain | Status | Purpose | Terms | Auth | Personal data sent | Limits | Checked | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Google Sign-In | accounts.google.com | Proposed | Sign-in provider through Firebase Auth (FR-4) | Google APIs Terms; Google Identity branding rules | OAuth client per environment | Google account ID, name, email, avatar | To check | — | Kill switch per FR-4.AC-5 |
| Facebook Login (Meta) | facebook.com, graph.facebook.com | Proposed | Sign-in provider through Firebase Auth (FR-4) | Meta Platform Terms, Developer Policies; data-deletion instructions URL required (FR-10.AC-6) | Facebook app ID and secret per environment (secret in Key Vault / Firebase) | Facebook user ID, name, email, avatar | To check | — | SDK auto app events and advertiser ID off (NFR-P6); users 13+ (NFR-P7) |
| Sign in with Apple | appleid.apple.com | Proposed | Sign-in provider on iOS only, native flow (guideline 4.8, FR-4.AC-2); contacted only from the device | Apple Developer Program License Agreement; Sign in with Apple guidelines | Bundle ID with the Sign in with Apple capability; Services ID, team ID, key ID and private key entered in the Firebase Apple provider settings (Firebase needs them to revoke); none on the Simian backend | Apple user ID, name, email or relay address | To check | — | On-device token revocation on account deletion through Firebase (FR-10.AC-7) |

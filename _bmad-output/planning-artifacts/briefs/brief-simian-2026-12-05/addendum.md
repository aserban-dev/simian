---
title: "Product Brief Addendum: Simian"
created: 2026-12-05
updated: 2026-12-05
---

# Addendum: detail for downstream documents

The brief leaves out detail that belongs in the PRD, the UX documents or the architecture. This file points to where that detail lives in `docs/initial-spec.md` (v0.5). It does not copy the detail, so the spec stays the single source.

## For the PRD (Onofrei (PM))

- Guest and account split, and the account-prompt flow: §3.1–§3.3. The list of gated actions (§3.2) is a ready-made requirement set.
- Indicative API surface, with public and account endpoints marked: §15.
- Offline and caching matrix: §11.2. Error principles: §12. Empty-state copy: §13.
- Tip behaviour, including listener-from-launch, pending purchases and the 3-day consume rule: §21.3. Owner prerequisites and test setup: §21.5.
- Open owner decisions still unresolved: OD-1 (logo), OD-3 (Pexels), OD-4 (generated images, default no), OD-5 (store category, default Entertainment), OD-6 (source-register approvals). OD-2 and OD-7 are decided.

## For UX (Safta (UX Designer))

- Branding deliverables, owned at stage 2: §20. These are logo variants (at least 3), palette with WCAG AA pairs, fonts licensed for bundling, store texts within character limits, store assets and a screenshot plan.
- Adaptive layout and accessibility: §14.
- Visual separation of play cards and the tip sheet: §6.3, §21.2.
- Avoid the reference product's trade dress. "Temu-style" describes the catalogue genre only.

## For architecture (Loredan (Architect))

- The spec fixes most of the stack: Flutter; a Rust API (axum, tokio, sqlx and jsonwebtoken are proposed); PostgreSQL; Cloudflare R2; Firebase Auth and FCM; Azure Container Apps in subscription `CREATIVE-SOUNDS` with 1 replica as a Terraform variable; Terraform; Ansible; and the monorepo layout `mobile/`, `backend/`, `terraform/`, `ansible/` (§2–§2.5).
- Build flavors (§2.1): the Flutter app has two flavors, `ios` and `android`. Each builds against three environments, `dev`, `staging` and `prod`. Per environment the app is configured with its own API base URL, Firebase project and Google Maps API key. The tip product IDs are the same everywhere (`simian.tip.3`, `simian.tip.5`, `simian.tip.10`, spec §21.3). So the PRD and architecture plan three Firebase projects and three Maps keys, and the owner provisions each before its environment runs.
- ADRs the spec assigns to stage 4: confirming the crates; the PostgreSQL offering, registry, state backend, region and secret delivery; generation or verification of the OpenAPI contract; rotation scheduling, backup retention and intervals; and App Check or direct integrity, token lifetime, single-use write tokens, rooted-device behaviour and rate-limit values (§2, §2.2, §2.3, §2.5, §22.1).
- Delivery simulation is stateless: all four stage timestamps are set at order creation and position is interpolated on the device (§7.2–§7.3).
- Single currency-service seam for the switch from fixed to live rates: §8.3.
- Seed and image pipeline requirements (idempotent, deterministic, cached, rate-limited, manual-override CSV): §16–§19.

## For Security and Compliance (Veronel (Security & Compliance))

- Personal-data inventory, store declarations, GDPR, age rating and licences: §22.
- Threat model (abuse, not theft) and accepted bearer-token replay risk until v2: §22.1.
- The 14 external systems that need source-register rows: §23.

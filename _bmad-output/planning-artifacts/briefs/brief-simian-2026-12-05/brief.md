---
title: "Product Brief: Simian"
status: final
created: 2026-12-05
updated: 2026-12-05
author: Pompiliu (Analyst)
source: docs/initial-spec.md (v0.5, approved 2026-12-05)
run: 20261205-190841-full (stage analysis, step brief, round 1)
---

# Product Brief: Simian

## Executive Summary

Simian is a mobile shopping playground for iOS and Android. It gives people the full experience of a large, cheap-goods marketplace: browse thousands of products, fill a basket, "pay" with a toy play card, and watch a parcel travel across a map to their door. No money changes hands for purchases, no card is ever entered, and nothing ships.

The one real payment in the app is an optional tip to the developer ($3, $5 or $10). It goes only through the App Store or Google Play, and it is designed to look nothing like the pretend checkout.

Simian has two jobs. For users it is entertainment: the fun of shopping without the cost, the regret or the dark patterns. For the owner it is a complete, production-grade mobile product: guest browsing, social sign-in, catalogue and search, cart, checkout, order tracking, push notifications, in-app purchase, accessibility, localisation, and infrastructure as code. All of it ships publicly on both stores. It is not a demo, and it must never be presented as one (App Store guideline 2.2).

## The Problem

- **For users** [ASSUMPTION]: browsing cheap-goods marketplaces is entertaining in itself, but every session pushes toward spending, with countdown timers, "only 2 left" banners and gamified coupons. People who enjoy the browse, the basket and the anticipation of a delivery have no safe place to do it. Today they window-shop and close the app, or they buy things they did not need.
- **For the owner**: a full consumer mobile stack only proves itself when it is shipped, reviewed by both stores and run in production. Real commerce brings PCI-DSS scope, payment-data obligations under GDPR, and logistics. Simian removes those by never handling a payment instrument. The only real money is tips, and the stores act as merchant of record for them.

The spec contains no user research. The user-side problem is the analyst's inference from the spec's positioning ("shopping playground (entertainment), not a demo"). The PRD should treat it as a hypothesis.

## The Solution

A polished Flutter app backed by a small Rust API.

- **Browse freely, sign up only when needed.** Anyone can open the app and browse categories, search, filter, sort, read reviews, change language and currency, and tip. Sign-in is asked for only when a guest adds to the basket, checks out, saves to the wishlist, writes a review or adds an address. Google, Facebook and Apple sign-in work through Firebase. After sign-in, the action the guest started completes.
- **A believable catalogue.** 2,000–5,000 generated, brand-free products across 8 categories (no food). Prices are deterministic charm prices with discounts, and the images are licensed stock, re-hosted on a CDN and credited in the app.
- **Pretend checkout, real feel.** The user picks an address and a play card (one of them always declines), then confirms. The confirmation states "No real money moved."
- **Delivery you can watch.** All four delivery stage timestamps are set at checkout. The app moves a parcel along a map line from a fake warehouse to the address and sends push notifications at each stage.
- **Optional tips.** After an order, and from Settings and About, a tip sheet shows store-localised prices for three consumable products. A tip unlocks nothing, and the copy says plainly that it is a real payment.
- **Built to be kind.** The app works offline from its caches and gives friendly error and empty states with a mascot. It adapts to phones and tablets, meets WCAG AA, honours OS text scaling, and avoids fake urgency.

## What Makes This Different

Simian has no technical moat, and the brief does not claim one. Its differences are deliberate choices:

- **Zero financial risk by design.** It has the shopping loop of a cheap-goods marketplace without that loop's purpose, which is getting money. It uses no dark patterns and no fake urgency (a voice rule in §20).
- **End-to-end realism.** Many shopping-simulation apps stop at the cart. Simian carries on through order history, a moving parcel on a map and delivery notifications.
- **Honest separation of pretend and real money.** Play cards are styled as toys. Tips use only the native store sheet and real-money wording.

Risk to manage: the spec's reference is "Temu-style". Simian should borrow the *genre* (broad, cheap, discount-heavy catalogue), never Temu's name, trade dress, logo or look. Safta (UX Designer)'s branding (original monkey mascot, own palette) is the guard against this.

## Who This Serves

[ASSUMPTION] The spec names no personas. The PRD should confirm these.

- **The recreational browser.** Adults who enjoy scrolling deals and filling baskets but want to spend less. For them, success is a satisfying "order" and a parcel to watch, with no charge.
- **Families and younger users.** The expected age rating is 4+ / Everyone. A child can "shop" safely. Real money is possible only through a tip in the store sheet, which platform parental controls (Ask to Buy) already gate.
- **The supporter.** Any user, guest or signed in, who likes the app and wants to give $3–$10.
- **The owner (secondary).** They want a shipped, store-approved, maintainable reference product. It runs on Azure Container Apps, is managed with Terraform and Ansible, and is built by the agent factory.

## Success Criteria

[ASSUMPTION] The spec sets no metrics. These follow from its requirements and are offered for Onofrei (PM) to confirm or replace in the PRD.

| Area | Signal |
|---|---|
| Store approval | Accepted on both stores without a rejection under 2.2 (demo), 3.1.1 (tips) or 4.8 (Sign in with Apple), and with the tip products approved alongside the app version |
| Core loop | A new guest can browse, sign up at add-to-basket, check out with a play card and see the order on the map in one sitting, with no dead ends |
| Catalogue quality | Every product has at least one image that returns HTTP 200, and no real brand names appear. Seed runs are reproducible |
| Trust | No user ever enters card data, and every checkout screen and store listing says the money is pretend |
| Tips | Purchase, pending, decline, cancel and restart-mid-purchase cases all work in sandbox. Every completed tip is finished or consumed within Android's 3-day window |
| Privacy | In-app account deletion erases all of the user's data. Store privacy declarations match what is stored (§22) |
| Quality | WCAG AA for every palette pair. The layout holds at 200% text. Nothing breaks offline: there is always a retry or an explanation |
| Cost | Runs at hobby scale (1 API replica, free tiers for Firebase, Maps SDK and R2 egress) |

## Scope

**In v1:** guest browsing, social sign-in with lazy account creation, catalogue, search, filters and sort, product detail and reviews, cart, pretend checkout with play cards, orders and simulated delivery with a map, FCM delivery notifications, profile with addresses and wishlist, account deletion, language and currency overrides (fixed rates), offline caching, phone and tablet layouts, accessibility, photo credits, tips through StoreKit 2 and Play Billing, app integrity checked once per session (App Attest and Play Integrity) with per-user and edge rate limits, the Rust seed CLI and image pipeline, Terraform for Azure, Ansible playbooks for day-2 operations, and branding with store listing texts and assets.

**Out of v1 (spec §1.2, §25):** real payments and fulfilment, user-entered cards, external donation links, server-side tip validation, a web admin UI, live exchange rates, road-following routes, signed CDN URLs, server-side cart sync across devices, analytics and crash reporting, generated product images (OD-4), and DPoP (v2).

## Key Risks and Dependencies

- **App Review.** There are three exposures: being seen as a demo (2.2), confusion between pretend and real payments, and tip handling (3.1.1). Veronel (Security & Compliance) re-checks the current guideline text at stage 3.
- **External systems.** Fourteen systems (spec §23) each need an owner-`Approved` row in `docs/source-register.md`. Until a row is approved, the stories that use that system stay blocked (OD-6).
- **Image licensing.** Re-hosting is confirmed only for Pixabay. Pexels depends on OD-3, and Openverse is limited to CC0 or PDM.
- **Owner prerequisites outside the factory.** Store agreements, banking and tax forms, the three tip products, tester accounts, the APNs key, the Firebase project, the Azure subscription, and every `terraform apply` and Ansible run against a real environment.

## Vision

If Simian lands, it becomes a light, ad-free "shopping without spending" toy that people keep for the browse and the parcel animation, funded modestly by tips. For the owner it becomes a reference product for the whole factory. The v2 list in the spec extends both sides without changing the core: real routes, live rates, an admin UI, DPoP-bound tokens and server-side tip validation.

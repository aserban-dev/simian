# 0034. Make `POST /orders` idempotent by key and price it on the server, rejecting a total mismatch

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** FR-21.AC-3/5/7/8, FR-22, FR-24

## Context

A double tap or a retry after a timeout must create at most one order (FR-21.AC-5). The server prices from the catalogue (FR-21.AC-7) and must refuse an order whose total differs from the one the user saw (FR-21.AC-8). One play card always declines (FR-22.AC-2). Spine AD-9.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. `Idempotency-Key` header, `UNIQUE(user_id, idempotency_key)` on `orders` | Simple; the DB enforces it | Key stays on the order row |
| B. A separate idempotency table with TTL | General | More moving parts for one endpoint |

## Decision

Option A. A replay with the same key returns the original order (200). A first success returns 201. The request carries `currency` and `displayed_total_minor` in that currency, and the server compares totals in that currency after converting with its current rates (ADR 0030). The order persists `currency`, `rate_ppm`, per-line `unit_price_eur_minor` and `unit_price_display_minor`, and `total_display_minor`. Order screens show these stored amounts. A total mismatch returns 409 `price_changed` with current lines and total, and creates nothing. Play card `decline` returns 402 `card_declined` and creates nothing. The order row stores only `play_card_id`. The order, its items, its stage timestamps and its three `push_stage` jobs are written in one transaction.

## Consequences

- The client generates the key when the user taps Confirm and reuses it on retries of that attempt; a new attempt after `price_changed` gets a new key.

## Compliance

PCI-DSS stays out of scope: no card data exists (FR-22.AC-1).

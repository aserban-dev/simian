# 0030. Store money as EUR minor units and convert with one integer rule, tested by shared vectors on both sides

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-6, FR-15.AC-1, FR-20.AC-2, FR-21.AC-7/8, FR-24.AC-3, FR-30, FR-31, FR-47.AC-2, NFR-M2

## Context

Prices are stored once in a base currency (EUR, FR-30.AC-3) and converted for display through one currency service (FR-31). The client must convert offline (cart subtotal, FR-20.AC-2/3). The server must convert too: for price filters (FR-15.AC-1) and to compare the client's displayed total with its own (FR-21.AC-8). If the two results ever differ, every order is rejected. Spine AD-4.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Server returns converted prices only | One implementation | The cart cannot change currency offline; the cache is per currency |
| B. Base prices on the wire; rates from `GET /currencies`; an integer rule implemented once per side, with shared test vectors | Offline-capable; exact agreement provable | Two implementations to keep equal |
| C. Floating-point conversion | Simple | Rounding differs between Dart and Rust |

## Decision

Option B. Wire fields are `*_eur_minor: i64`. Rates are integer parts-per-million, defined in `domain::currency` (phase-1 constants) and served by `GET /currencies`. Unit conversion: `round_half_away_from_zero(eur_minor × rate_ppm / 1e6)` to the target minor unit. A line is the converted unit × quantity, and a total is the sum of lines. `backend/openapi/currency-vectors.json` is run by both test suites. Price filter bounds convert back to EUR widened (floor/ceil), then results are re-checked on display price. Only `domain::currency` and `mobile/lib/core/currency` may use a rate (lint test on each side, FR-31.AC-1). Tip prices never pass through either.

## Consequences

- C-6 (coding.md) is this rule.
- Live rates (phase 2) change only `domain::currency`'s rate source and the `/currencies` payload (FR-31.AC-3, NFR-M2).
- FR-24.AC-3: an order stores `currency`, the converted line prices and the total.

## Compliance

No compliance impact: no payment data. Tip prices stay store-owned (S-rules on IAP unaffected).

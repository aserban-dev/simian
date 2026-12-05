# 0033. Plan all stage timestamps at order creation and derive stage and parcel position on the device

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** FR-24, FR-25, FR-26, FR-27, FR-28, NFR-M2

## Context

The spec stores four stage timestamps up front and derives the current stage on the device (§7.2, FR-25, FR-26). The marker moves along a straight line (FR-27) and must be replaceable by road routes later (NFR-M2). Spine AD-8.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Server stores a `status` column updated by a job | Familiar | Contradicts FR-25.AC-4; drift between status and timestamps |
| B. Timestamps planned once; pure `stage_at` and `position_at` on the client | Matches the spec; works offline; trivially testable | Server must expose timestamps, not a stage |

## Decision

Option B. `domain::delivery::plan(order_id, created_at)` returns the four timestamps (2–5 days total, deterministic from the order id) and the origin warehouse (from a fixed fictional list, indexed by the order id). Orders snapshot line title, unit price, image path, address text and coordinates. `mobile/lib/core/delivery/` holds `stage_at(timestamps, now)` and `position_at(origin, destination, shipped_at, delivered_at, now)` (clamped to [0, 1], origin before `shipped_at`). The order detail screen re-evaluates them with a timer set to the next boundary (FR-26.AC-3).

## Consequences

- Road routes later replace `position_at`'s path source only.
- Boundary unit tests on both functions (FR-26.AC-2, FR-27.AC-2).

## Compliance

No compliance impact: coordinates come from the user's stored address (already in NFR-P1).

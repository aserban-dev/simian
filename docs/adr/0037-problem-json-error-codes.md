# 0037. Return RFC 9457 problem+json with a closed set of error codes, mapped to localised copy on the device

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-7, C-8, FR-42, FR-55.AC-1, FR-33.AC-3, NFR-L1

## Context

The app shows distinct, localised messages and never shows server text, status codes or stack traces (FR-42). Separately built screens must map failures the same way. Spine AD-12.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. problem+json with a `code` enum in the contract; one client mapper | Standard; exhaustive switch in Dart | Enum changes go through the contract |
| B. HTTP status only | No schema | `409 price_changed` and `409` conflicts are indistinguishable |

## Decision

Option A. The codes are `unauthenticated`, `integrity_required`, `not_found`, `validation_failed` (with a `fields` map of field → reason code), `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `unavailable` and `internal`. On the client, `core/errors` maps code plus transport state (`offline`, `unreachable`) to ARB strings and a next action. Unknown codes fall back to the generic retry message.

## Consequences

- `title` is for developers only and is never displayed.
- `internal` responses carry a request id; the client may show it in About for support, never on the error itself.

## Compliance

Error bodies never echo input, tokens or personal data (C-9).

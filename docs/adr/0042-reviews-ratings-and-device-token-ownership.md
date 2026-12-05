# 0042. Give reviews one shape for seeded and user reviews, recompute ratings in one function, and make device tokens unique

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-7, FR-10.AC-2, FR-17, FR-36, FR-37, FR-59, NFR-P1

## Context

Five paths change product ratings: review submit, review edit, CLI remove, CLI block (FR-17.AC-5/8) and account deletion (FR-10.AC-2). Seeded reviews have no user (FR-17.AC-6, FR-59). Users hide a reviewer on their own device without seeing a user id (FR-17.AC-9). A shared device must not receive a previous user's notifications (FR-36, FR-9.AC-3). The stage-4 adversarial review found that stories could build these incompatibly. Spine AD-18.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. One `reviews` table with nullable `user_id`, a snapshotted `reviewer_label`, a public `reviewer_key`; one `recompute_rating` function; `UNIQUE(devices.token)` with reassignment | One shape and one writer | Denormalised rating must always go through the function |
| B. Compute ratings by aggregate on every read | No denormalisation | Sorting and filtering by rating (FR-15, FR-16) become slow |

## Decision

Option A, as specified in spine AD-18. `reviewer_key` is an HMAC (log-key family, separate secret) of `user_id`, or of the seed label for seeded reviews.

## Consequences

- Blocking a user hides their reviews and recomputes every affected product in one transaction.
- Registering an existing token moves it to the caller, so the earlier user stops receiving its notifications.

## Compliance

NFR-P1 / FR-17.AC-1: only the first name and last initial are public, and `reviewer_key` is not reversible to a user. Device tokens remain the only push data stored.

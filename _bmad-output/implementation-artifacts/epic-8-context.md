# Epic 8 Context: Profile, wishlist and reviews

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A signed-in user sees their profile, saves products to a wishlist and rates and reviews products; anyone can read reviews. The owner can moderate reviews from the seed CLI (required for App Store guideline 1.2 on user-generated content). The epic starts contract-first: wishlist and review endpoints are added to the OpenAPI YAML and the generated Dart client before any backend or mobile work.

## Stories

- Story 8.1: Contract for wishlist, reviews list, submit, report
- Story 8.2: Wishlist API
- Story 8.3: Mobile profile and wishlist
- Story 8.4: Reviews API
- Story 8.5: Mobile reviews
- Story 8.6: Review moderation CLI

## Requirements & Constraints

- Wishlist: save and remove from product detail, list from Profile, open detail from the list. Saving the same product twice keeps one entry. Gated for guests.
- Profile shows the provider display name and avatar, or the mascot placeholder. Guests see only the settings rows with a "Sign in" row. The delivery-notifications toggle is stored on the profile.
- Reviews are public to read: paginated by cursor, newest first. Each shows a reviewer label (first name plus last initial such as "Ana P.", or "Simian shopper" when there is no name). Email, avatar, full name and user id are never public. Seeded reviews look identical to user reviews.
- Submit: rating 1-5, comment at most 1,000 characters, checked against a per-language objectionable-words list living with the backend. A failure returns `validation_failed` and stores nothing. One review per user per product; submitting again edits it.
- Reporting needs an account; a reported review stays visible until the owner removes it. The owner CLI lists reports (newest first, with counts), removes a review, and blocks a user (their reviews are hidden, they cannot write new ones, and ratings drop them).
- "Hide reviews from this person" works for guests, is per device, has Undo, and persists in the `catalogue` scope.
- Product detail shows the first page of reviews with "load more". The rating shows "No ratings yet" when the count is 0.
- A review write switch (`reviews.write_enabled`) off returns 503 `unavailable`. Rate limit for review submit: 10/min per user.

## Technical Decisions

- The OpenAPI YAML is hand-written 3.0.3 and the single source; change it first, regenerate the Dart client (`tool/generate.sh`, never hand-edit). Route and response-schema tests compare the YAML with the router.
- Errors are problem+json with a `code` from the contract enum (`unauthenticated`, `not_found`, `validation_failed`, `rate_limited`, `unavailable`, ...); the device maps codes to ARB strings. Authenticated 429 carries `Retry-After`.
- Tables: `reviews(id, product_id, user_id NULL, reviewer_label, rating, comment, created_at, hidden_at NULL)`, `review_reports(review_id, user_id, created_at)`, `review_blocks(user_id)`. `reviewer_label` is snapshotted at write time; `user_id` is NULL for seeded reviews. The public payload carries `reviewer_key` (HMAC of the user id, or of the seed label) for device-side hiding.
- `store::reviews::recompute_rating(tx, product_id)` is the only writer of `rating_average` and `rating_count`; it counts visible reviews by non-blocked users. Every path calls it: submit, edit, CLI remove, CLI block, account deletion.
- Each table has one owning `store` module (reviews, wishlist); review validation is a pure function in `domain`. Dependency directions between crates are test-enforced.
- Every user-scoped query has a `user_id` predicate; resources not owned return 404. Missing values are `null`, never `0` or `""`.
- Logs never contain user ids, tokens or bodies (C-9 allowlist). After changing `sqlx::query!` queries, run `cargo sqlx prepare --workspace`.
- Mobile: wishlist data lives in the Drift `user` scope (wiped on sign-out); hidden reviewers live in the `catalogue` scope (survive sign-out).

## UX & Interaction Patterns

- Four tabs (Shop, Basket, Orders, Profile); settings rows live in Profile.
- Review composer: five labelled star buttons, a counter such as "212 / 1000", inline validation, and "Update review" when the user already has one.
- Review overflow menu: Report (needs an account, confirms by snackbar) and Hide reviews from this person (no account, Undo).
- Wishlist has an empty state; the heart on product detail toggles.

## Cross-Story Dependencies

- 8.1 depends on 4.1 (identity contract); 8.2 and 8.4 depend on 8.1 and 4.2 (AuthUser extractor); 8.3 on 8.2 and 4.8; 8.5 on 8.4 and 4.5 (account sheet); 8.6 on 8.4.
- Epic 9 account deletion depends on 8.2 and 8.4: it cascades wishlist and reviews and recomputes affected ratings.

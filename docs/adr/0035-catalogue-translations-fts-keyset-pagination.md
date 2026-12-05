# 0035. Store catalogue text per language with PostgreSQL full-text search and keyset pagination

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** FR-11–FR-16, FR-29.AC-4, FR-58.AC-6, NFR-PF1, NFR-PF3

## Context

Search uses PostgreSQL `tsvector` with no external service (§4.2, NFR-PF3). Titles and descriptions exist per language with an English fallback (FR-29.AC-4). Infinite scroll must have no duplicates or gaps, and sorting must be stable across pages (FR-12.AC-1, FR-16.AC-1). Spine AD-10.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. `product_translations(product_id, lang, title, description, tsv GENERATED)` with GIN index; opaque keyset cursor | Adds languages without schema change; per-language stemming; stable pages | Join per query |
| B. Columns per language on `products` | No join | Schema change per language |
| C. Offset pagination | Simple | Duplicates and gaps when data changes; slow deep pages |

## Decision

Option A, with `categories` handled the same way. The `tsv` column uses the language's config (`english`, `spanish`). Search queries the requested language and English. The cursor is base64url of (sort value, id), with `id` as the final tie-break. Image payloads carry R2 paths only, joined with the configured CDN base URL on the client (FR-18.AC-1).

## Consequences

- Rating filters and sorts use the denormalised `rating_average` / `rating_count` on `products`, updated in the review transaction.
- Adding a language needs only new translation rows and a text-search config.

## Compliance

No compliance impact: public catalogue data only.

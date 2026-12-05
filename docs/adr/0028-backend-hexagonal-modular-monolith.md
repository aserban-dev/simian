# 0028. Build the backend as a hexagonal modular monolith of five crates

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-5, C-12, C-B2, FR-57.AC-1, NFR-C1

## Context

One API replica (NFR-C1) and one seed CLI share the same catalogue rules and tables. FR-57.AC-1 forbids any seeding path in the API. Stories will be built in parallel, so table ownership and dependency direction must be fixed. Spine AD-2.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. One crate with modules | Simplest | Nothing stops handlers calling SQL or the API linking seed code |
| B. Hexagonal workspace: `domain`, `store`, `integrations`, `api`, `seed` | The compiler enforces direction; pure domain is easy to test | More `Cargo.toml` files |
| C. Microservices | — | Contradicts the single replica and the hobby-scale cost |

## Decision

Option B. `domain` holds pure rules and port traits and depends on no workspace crate. `store` (sqlx) and `integrations` (outbound HTTP, ADR 0040) implement the ports. `api` (axum) wires them together. `seed` builds `simian-seed` and is never a dependency of `api`. Each table has one owning `store` module.

## Consequences

- FR-57.AC-1 is enforced by the crate graph, and a test checks that `api`'s dependencies exclude `seed`.
- Pure functions (pricing, stage plan, currency, review validation) get plain unit tests.
- Cross-module reads go through the owning module's functions, not shared SQL.

## Compliance

Supports S-1..S-8: every outbound call is confined to `integrations` (ADR 0040).

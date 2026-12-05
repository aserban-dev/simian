# 0029. Keep `backend/openapi/simian.yaml` as the contract, generate the Dart client, and verify the server against it

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-3, NFR-M1, C-B3, C-M3

## Context

NFR-M1 and C-3 require a contract-first API, with the server and the Flutter client generated from or checked against one OpenAPI document. Rust has no mature server generator for axum. Spine AD-3.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Hand-written YAML; Dart client generated (`openapi-generator`, `dart-dio`); server types annotated with `utoipa`, and a test compares the server's rendered document with the YAML | YAML is the source; drift fails CI; no fragile Rust generator | The server side is checked, not generated |
| B. Server-first: utoipa generates the YAML | Little duplication | Not contract-first (C-3) |
| C. Generate Rust server stubs | Fully generated | Generators for axum are immature; generated code fights the hexagonal layout |

## Decision

Option A, revised after the stage-4 review. A second, utoipa-derived document would create two sources, and utoipa emits OpenAPI 3.1, which `dart-dio` supports only partly. So the contract is a hand-written OpenAPI 3.0.3 file, `backend/openapi/simian.yaml`, and it is the only source. The client is generated into `mobile/packages/simian_api/` with a pinned `openapi-generator` and never edited. The server is checked by two tests: `contract_routes` (the YAML's path/method set equals the axum router's) and response validation in integration tests (every response body is validated against the YAML schema with the `openapiv3` and `jsonschema` crates). The scaffold story proves that nullable and enum fields round-trip in Dart.

## Consequences

- An API change is one PR that touches the YAML, the regenerated client and the server.
- `currency-vectors.json` sits beside the contract as a shared fixture (ADR 0030).

## Compliance

No compliance impact. The contract documents which endpoints are public (FR-8.AC-4), which Veronel (Security & Compliance) can review in one file.

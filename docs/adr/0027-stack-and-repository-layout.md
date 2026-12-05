# 0027. Use Flutter, Rust (axum/sqlx), PostgreSQL, Terraform and Ansible in a four-folder monorepo

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-3, C-11, coding.md stack sections (C-B*, C-M*, C-T*, C-A*), I-1, FR-57, FR-65, FR-66, FR-67

## Context

Spec §2 fixes the stack: Flutter for both platforms with `ios`/`android` flavors and `dev`/`staging`/`prod` environments, a Rust backend, PostgreSQL, Cloudflare R2 images, Firebase Auth and FCM, Azure Container Apps, Terraform and Ansible. It also fixes the repository layout (`mobile/`, `backend/`, `terraform/`, `ansible/`, each with a `CLAUDE.md`, §2.4). It leaves the Rust crates and the mobile local store open (§2.2, §11.2). Spine AD-1.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Spec stack, axum + tokio + sqlx + tracing, Drift on mobile | Matches the spec's proposal; sqlx checks SQL at compile time; axum is the most used tokio web framework | sqlx offline mode needs `.sqlx/` metadata committed |
| B. Spec stack with actix-web + diesel | Mature | Different runtime model; diesel's DSL is heavier for FTS queries |
| C. Change the stack | — | The spec makes it binding |

## Decision

Option A. Mobile uses Flutter stable, Riverpod, go_router and Drift (SQLite, chosen over Hive for relational cache queries and typed migrations). Backend uses Rust stable with axum, tokio, sqlx (PostgreSQL, rustls), tracing, reqwest, and openapiv3 + jsonschema for contract tests, in one Cargo workspace that also builds `simian-seed`. Versions are the newest stable at scaffold time, pinned by lockfiles and toolchain files.

## Consequences

- Each top-level folder has one check command (coding.md C-B1, C-M1, C-T1, C-A1).
- The scaffold story must verify current versions on the web; this ADR was written without web access.
- sqlx offline metadata (`backend/.sqlx/`) is committed, so CI builds without a database.

## Compliance

No compliance impact: this names technologies only. External systems are governed by ADRs 0038–0041 and the source register.

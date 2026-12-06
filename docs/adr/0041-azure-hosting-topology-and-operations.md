# 0041. Host each environment in its own Azure resource group: Container Apps, PostgreSQL Flexible Server, ACR, Key Vault and Log Analytics

- **Status:** Superseded by [0048](0048-one-prod-environment-on-shared-creative-sounds-resources.md)
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** I-1..I-10, S-2, C-4, FR-65, FR-66, FR-67, NFR-R2, NFR-R3, NFR-C1, NFR-P5, NFR-S1, NFR-S2

## Context

Spec §2.3 fixes Azure Container Apps with one replica set by a Terraform variable, Terraform for all resources and Ansible for day-2 operations without SSH. It leaves open the PostgreSQL offering, registry, state backend, region, secret delivery, backup retention and rotation schedule (addendum "Decisions the spec assigns to stage 4"). Spine AD-17.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. PostgreSQL Flexible Server B1ms, public endpoint with TLS and a firewall allowlist (Container Apps static egress IP + owner IP during playbook runs) | Cheapest; Ansible from the owner's machine reaches it | Public endpoint (mitigated by firewall, TLS and strong credentials) |
| B. Private access (VNet-integrated) PostgreSQL | No public endpoint | Ansible needs a jump runner inside the VNet (no SSH allowed), or a Container Apps job; more cost and complexity |
| C. PostgreSQL in a container | Cheapest | No managed backups or PITR; data on ephemeral storage |

## Decision

Option A. Each of `dev`, `staging` and `prod` is one resource group in `westeurope` and is tagged `project=simian` and `env`. It contains a Container Apps environment (consumption) with app `simian-api`, where `api_replicas` (default 1) sets min = max. It also contains PostgreSQL Flexible Server 17 Burstable B1ms (TLS required, 7-day PITR, firewall as above), ACR Basic (shared by environments, in the `prod` group, read through a managed identity), Key Vault (RBAC mode, read by the app's user-assigned identity via Container Apps Key Vault secret references) and Log Analytics (30-day retention) with alert rules that mail the owner. The rules are a closed list in the Terraform observability module: 5xx rate, restarts, readiness failures, and one per alert event: `firebase_deletion_overdue`, `external_system_blocked` and `external_system_throttled`. The backend logs these events only through one `alerts` module whose event enum is the same list; a test fails when the enum and the Terraform rule list differ (round 3, SEC-10). Blocks and holds set by `simian-seed` outside Azure reach these rules because the API announces them from the database (ADR 0043). A cost budget alert is set at the owner's ceiling.

Images are built by GitHub Actions (OIDC) and tagged with the git SHA. A revision always pins the image digest, never `latest`. Probes: `/healthz` (process alive) and `/readyz` (DB reachable, migrations applied). Terraform state lives in an owner-bootstrapped storage account (`terraform/bootstrap`, blob lease locking, one key per environment). Backups are Ansible `pg_dump` to a storage container with 30-day retention, on demand and before each prod migration. Rotation runs quarterly on the owner's calendar through Ansible.

## Consequences

- Infrastructure rules I-3, I-6 and I-10 are written from this ADR.
- The privacy policy states that backups age out within 30 days (NFR-P5).
- A scheduled GitHub Actions health check calls `/readyz` on each environment and opens an issue on failure (Pacala (DevOps), stage 6).
- [ASSUMPTION] Region `westeurope`: the audience is EU-first (EUR base, Spanish). The owner may change the variable.

## Compliance

S-2 / NFR-S2: secrets only in Key Vault and the CI secret store. NFR-S1: Container Apps ingress `allowInsecure = false`, and PostgreSQL requires TLS. Only the owner runs `apply` and Ansible against real environments (I-2, FR-67.AC-7). User data stays in the EU region.

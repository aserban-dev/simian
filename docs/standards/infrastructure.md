# Infrastructure standard

- **Followed by:** Pacala (DevOps)
- **Verified by:** Veronel (Security & Compliance), plus `terraform plan` in CI
- **Status:** complete. The deployment target is Azure: one `prod` environment on the shared Creative Sounds resources (ADR 0048). Loredan (Architect) wrote I-3, I-6 and I-10 at stage 4 (issue #8, PR #10); PR #31 set the single environment. No rule is TBD.

- **I-1** Every cloud resource is defined as code (Terraform or OpenTofu) under `terraform/`. Nothing is created or changed by hand in a console.
- **I-2** Every PR that touches `terraform/` runs `fmt -check`, `validate` and `plan`, and the plan is attached to the PR. **Only a human runs `apply`.** Agents never do.
- **I-3** Azure, region `westeurope`, one environment, `prod`, on the shared Creative Sounds resources in `cs-dev-rg` (ADR 0048). Shared resources (`csdevpg`, `cs-dev-cae`, `creativesounds-dev-kv`, `creativesoundsacr`, `cs-dev-vnet`, `creativesoundstfstate`) are only `data` sources: Simian's Terraform never creates, changes, imports or destroys them. Simian owns the database `simian`, the container app `simian-api` (consumption, `api_replicas` default 1 as both minimum and maximum), its identity `simian-api-id` and the `simian-*` secrets. Only HTTPS 443 on the API ingress is public, `allowInsecure = false`, restricted to Cloudflare IP ranges (ADR 0039). PostgreSQL and Key Vault are reached only through their private endpoints; data-plane work from outside the app runs over the owner's VPN. Images are served from Cloudflare R2 public URLs.
- **I-4** Infrastructure state is kept in a remote backend with locking. State files are never committed.
- **I-5** GitHub Actions authenticates to the cloud provider through OIDC. No long-lived cloud credentials are stored anywhere.
- **I-6** The API ships as a multi-stage Docker image (a Rust builder, then a minimal distroless runtime that runs as non-root). It is pushed to ACR tagged with the git SHA, and every revision pins the image digest; `latest` is never used. Migrations run at startup under a PostgreSQL advisory lock. The mobile app ships through the stores only.
- **I-7** Deployment happens only from GitHub Actions, after a merge to `main`. Agents never deploy or open remote sessions.
- **I-8** Every resource Simian owns is tagged `project=simian` and `env=prod`. A cost budget filtered on `project=simian` alerts at the owner's ceiling.
- **I-9** Kill switches and integration config live in configuration the app reloads without a deploy (`security-compliance.md` S-8).
- **I-10** Container Apps probes: liveness `/healthz` and readiness `/readyz` (DB reachable, migrations applied). A scheduled GitHub Actions workflow calls `/readyz` on `prod` and opens an issue on failure. Log Analytics and its alert rules (5xx rate, restarts, readiness failures, one per `alerts` event) are in Terraform behind `enable_log_analytics`, default `false`, and are not deployed until the owner turns them on (ADR 0048). A budget alert is set at the owner's ceiling (I-8).

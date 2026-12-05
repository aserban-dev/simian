# Infrastructure standard

- **Followed by:** Pacala (DevOps)
- **Verified by:** Veronel (Security & Compliance), plus `terraform plan` in CI
- **Status:** seed. The deployment target is not decided yet. Loredan (Architect) decides it at stage 4 (ADR) and completes every rule marked **TBD**.

- **I-1** Every cloud resource is defined as code (Terraform or OpenTofu) under `terraform/`. Nothing is created or changed by hand in a console.
- **I-2** Every PR that touches `terraform/` runs `fmt -check`, `validate` and `plan`, and the plan is attached to the PR. **Only a human runs `apply`.** Agents never do.
- **I-3** Azure, region `westeurope`, one resource group per environment (`dev`, `staging`, `prod`). The API runs on Azure Container Apps (consumption) with `api_replicas` (default 1) as both minimum and maximum (ADR 0041). Only HTTPS 443 on the API ingress is public, `allowInsecure = false`, restricted to Cloudflare IP ranges (ADR 0039). PostgreSQL Flexible Server accepts TLS connections only from the Container Apps static egress IP and, during a playbook run, the owner's IP. Images are served from Cloudflare R2 public URLs.
- **I-4** Infrastructure state is kept in a remote backend with locking. State files are never committed.
- **I-5** GitHub Actions authenticates to the cloud provider through OIDC. No long-lived cloud credentials are stored anywhere.
- **I-6** The API ships as a multi-stage Docker image (a Rust builder, then a minimal distroless runtime that runs as non-root). It is pushed to ACR tagged with the git SHA, and every revision pins the image digest; `latest` is never used. Migrations run at startup under a PostgreSQL advisory lock. The mobile app ships through the stores only.
- **I-7** Deployment happens only from GitHub Actions, after a merge to `main`. Agents never deploy or open remote sessions.
- **I-8** Every resource is tagged `project=simian` and `env=<env>`. A cost alert is set at the owner's ceiling.
- **I-9** Kill switches and integration config live in configuration the app reloads without a deploy (`security-compliance.md` S-8).
- **I-10** Container Apps probes: liveness `/healthz` and readiness `/readyz` (DB reachable, migrations applied). Log Analytics alert rules (5xx rate, restarts, readiness failures, `firebase_deletion_overdue`) email the owner. A scheduled GitHub Actions workflow calls `/readyz` on each environment and opens an issue on failure. A budget alert is set at the owner's ceiling (I-8).

# 0039. Rate-limit users in process and public traffic at a Cloudflare proxy in front of the API

- **Status:** Proposed (needs the owner to approve a source-register row for Cloudflare DNS/proxy)
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-9, S-3, I-3, FR-55, FR-56, NFR-C1, NFR-S3, SM-7

## Context

Authenticated endpoints are limited per user (FR-55), and public endpoints at the edge in front of Container Apps (FR-56). The product runs at hobby cost (NFR-C1, SM-7), and logs must never contain IP addresses (NFR-S3). Spine AD-14.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Azure Front Door Standard + WAF rate-limit rule | Azure-native, Terraform `azurerm` | About $35/month base fee before traffic, which breaks hobby scale |
| B. Cloudflare proxy (DNS on Cloudflare) + one WAF rate-limiting rule; ingress allows only Cloudflare IP ranges | Free plan; Cloudflare is already the R2 vendor; IPs stay at the edge | New Cloudflare product in use; needs the `cloudflare` Terraform provider |
| C. In-process limit for public routes too | No vendor | Floods still reach the container (fails FR-56.AC-1) |

## Decision

Option B for public traffic: 300 requests per 10 s per IP on the API hostname. Per-user limits are in process with `governor`, keyed by user id: 120/min with burst 30, and 10/min for `POST /orders` and review writes. Both return 429 `rate_limited` with `Retry-After`. The values live in `flags` (ADR 0040) and are tuned after the FR-56.AC-2 load test.

## Consequences

- An IP allowlist alone does not authenticate the origin, because any Cloudflare tenant can proxy to it. A Cloudflare request rule therefore injects an `X-Origin-Auth` secret header (stored in Key Vault and the Cloudflare config, rotated with the other secrets), and the API rejects requests that lack it.
- R2 images are served through a custom domain, never the rate-limited `r2.dev` URL.
- `terraform/modules/edge` manages the Cloudflare zone records and rule. Container Apps ingress `ip_security_restriction` allows the published Cloudflare ranges (a variable, refreshed by the owner).
- TLS is end to end: the Cloudflare edge certificate plus the Container Apps managed certificate for the custom domain, Cloudflare in "Full (strict)" mode (FR-67.AC-4 covers the origin certificate).
- [ASSUMPTION] The Cloudflare free plan's rate-limiting rule (one rule, 10 s period) is still offered. The infra story verifies this; if it is not, the fallback is option A with a cost note to the owner.
- Draft register row: `Cloudflare (DNS, proxy, WAF) | api.cloudflare.com | Proposed | Edge TLS and rate limiting for the API (FR-56) | Cloudflare Self-Serve Subscription Agreement | API token per zone (CI secret) | Client IPs and requests transit Cloudflare | To check | — | Data processing record (NFR-P3) needs Cloudflare as a processor`.

## Compliance

Client IPs are processed by Cloudflare as a processor and never reach API logs (C-9, NFR-S3). NFR-P3 and the privacy policy must add Cloudflare; Veronel (Security & Compliance) to confirm.

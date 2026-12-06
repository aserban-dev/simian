<!-- bmad:context -->
<!-- Seeded 2026-11-27 from the price-checker agent factory (docs/agent-team-reuse.md). Managed by bmad-project-context; edits inside this block are replaced on refresh. Keep anything you want preserved outside the markers. -->

## simian

The product is defined in `docs/initial-spec.md`. It is built by the BMAD agent team and Zamolxe (Orchestrator) copied from price-checker. When a product question is ambiguous, choose the simplest option that meets the spec and record it as an assumption. The method is `docs/automation-plan.md`; BMAD outputs go to `_bmad-output/`. The stack is not chosen yet: Loredan (Architect) decides it at stage 4, and the TBD rules in `docs/standards/` are completed then.

## Policy

- Follow the rules in `docs/standards/` and cite their IDs (C-, T-, S-, I-, D-) in findings and commits. A rule marked TBD is not enforced yet.
- Never approve an external system, run `terraform apply`/`destroy`, push or merge to `main`, or open SSH to a deployed host. The guard hook blocks these; escalate to the owner instead.
- Never contact an external system unless `docs/source-register.md` marks it `Approved`. To propose one, draft its row with Status `Proposed`.
- Never edit `.claude/settings*.json`, `.claude/hooks/` or `docs/source-register.md` Status cells to get past a block; ask the owner.
- Never read `.env*`, `*.tfstate*`, `*.tfvars`, `~/.ssh` or `~/.azure`.
- Every architecture decision gets an ADR from `docs/adr/0000-template.md`, added to the index in `docs/adr/README.md` (D-2). simian's own ADRs start at 0027; the lower numbers that remain are the factory's.

## Where things are

- Spec (stage 1 input): `docs/initial-spec.md`
- Standards and who verifies each: `docs/standards/README.md`
- Review verdict JSON format: `docs/standards/review-findings.md`
- Custom agents: `.claude/agents/`; BMAD agent overrides: `_bmad/custom/*.toml`
- Guardrails: `.claude/settings.json`, `.claude/hooks/guard.py` (rules G1–G5 in `docs/automation-plan.md` §5)
- Registers: `docs/source-register.md`, `docs/compliance-register.md`
- Factory design: `_bmad-output/planning-artifacts/architecture/architecture-orchestrator-2026-11-16/` (the orchestrator spine) and ADRs 0001–0005, 0019, 0021–0025
- How this factory was copied, and what to tune: `docs/agent-team-reuse.md`
- CI: `.github/workflows/ci.yml`. The aggregate job `ci` is the one required check; it needs `orchestrator`, `secret-scan`, `vulnerability-scan` and the product jobs `backend`, `mobile`, `api-client` and `terraform` (fmt and validate only, no plan or credentials) (story 12-3). The `web/` and `store/` unittests are not in CI yet.
- Product code (Aglaia (Knowledge Keeper) adds each part here as it lands):
  - `backend/`: the Rust Cargo workspace (toolchain in `backend/rust-toolchain.toml`) with crates `domain`, `store`, `integrations`, `api` (`simian-api` binary) and `seed` (`simian-seed` stub), whose dependency directions a test enforces; `/healthz` and `/readyz` probes; forward-only sqlx migrations in `backend/migrations/` applied at startup under the advisory lock; a C-9 allowlist JSON log layer; config only from `SIMIAN_*` variables (story 1-1, ADR 0028); an in-process jobs runner and reaper over the `jobs` table, polling every 30 s, with per-kind delivery semantics in `domain::jobs::semantics` (story 2-5, ADR 0032); the hand-written OpenAPI 3.0.3 contract `backend/openapi/simian.yaml` (probes, catalogue reads, AD-12 problem errors, and the public `GET /config` `ClientConfig` contract of story 2-1, marked `x-simian-pending: 2-2-flags-config` until story 2-2 serves it; the identity operations `GET|PATCH|DELETE /me` with the `bearerAuth` and `appCheck` security schemes, the 401 `Unauthenticated` response and a required `Retry-After` on 429, pending stories 4-2 and 9-1, story 4-1; `POST /me/devices` and `POST /me/devices/unregister` with a `DeviceToken` body and no URL parameters, pending story 7-2, story 7-1), the router's `ROUTES` table and the `contract_routes` test that compares them (story 1-3, ADR 0029); the catalogue tables (`migrations/0003_catalogue.sql`, per-language translations with English fallback, `tsv` search columns) and the public `GET /categories`, `GET /products` (opaque keyset cursor, 20 per page) and `GET /products/{id}`, with integration tests that validate every response against the contract (story 1-4, ADR 0035). Commands and rules: `backend/CLAUDE.md`.
    - Tests: `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` (from `backend/`; `DATABASE_URL` points at a PostgreSQL 16 server, the shared server's version (ADR 0048), whose user may create databases). CI job `backend` runs `cargo fmt`, `clippy` and these tests against a `postgres:16` service (story 12-3); the `tests` gate does not yet.
    - Pitfall: after adding or changing a `sqlx::query!` query, run `cargo sqlx prepare --workspace` against a migrated database and commit `backend/.sqlx/`, or the offline build fails.
  - `mobile/`: the Flutter app (iOS and Android, Flutter pinned in `mobile/.fvmrc`) with flavors `dev`/`staging`/`prod`, environment values only in `mobile/config/<env>.json`, `lib/core/` layers, one Drift store with `catalogue` and `user` scopes, a `go_router` four-tab shell and en/es ARB strings (story 1-2, ADR 0036); guest browsing in the Shop tab (home category grid, subcategories, infinite cursor-paged listing, product detail carousel) over the generated client in `lib/core/api/simian_client.dart`, with CDN images through a disk cache and EUR prices from `*_eur_minor` (story 1-6); categories and product pages read cache-then-network from the `catalogue`-scope `cache_entries` table (Drift schema v2, 24 h TTL, injected clock), pull to refresh on Home and listings, and an offline banner on every tab driven by request outcomes and a `/healthz` probe in `lib/core/connectivity/` (story 3-6, AD-11); one error mapper in `lib/core/errors/` (AD-12 code → localised copy), and in `lib/core/ui/states/` the inline `ErrorPanel`, seven mascot `EmptyState`s drawn from `mobile/assets/mascot/*.svg` by a `CustomPainter`, and `SkeletonBlock` whose shimmer stops under Reduce Motion (story 3-7, FR-42, FR-43); breakpoints in `lib/core/ui/adaptive/breakpoints.dart` (phone = shortest side < 600 dp), breakpoint column counts in content-sized listing rows, a listing | detail split on tablets at expanded or medium-landscape width, the rail only on expanded tablets, and safe-area bodies (story 3-8, FR-45). Commands and layout rules: `mobile/CLAUDE.md`.
    - Tests: `flutter test` (from `mobile/`). CI job `mobile` runs `flutter analyze` and `flutter test` (story 12-3); the `tests` gate does not yet.
    - Pitfall: the app fails at startup when the `--flavor` and the `--dart-define-from-file` config name different environments, or when a config key is missing. Only the `dev` flavor builds were verified; base iOS configurations and the `Runner` scheme are unflavored, release builds still use debug signing, and the Android release manifest lacks `INTERNET`, so release builds cannot load the catalogue.
  - `mobile/packages/simian_api/`: the Dart `dart-dio` client generated from `backend/openapi/simian.yaml` by `tool/generate.sh` (pinned `openapi-generator-cli` 7.17.0; needs `java`), never hand-edited (C-M3); the app uses it through `mobile/lib/core/api/` (story 1-6) (story 1-3, ADR 0029). See `mobile/CLAUDE.md`.
    - Tests: `dart test` (from `mobile/packages/simian_api/`) and `cargo test -p simian-api --test contract_routes --test contract_config --test contract_identity --test contract_devices` (from `backend/`, no database). CI job `api-client` regenerates the client, fails when it differs from the committed one, and runs `dart test`; job `backend` runs the cargo tests (story 12-3). The `tests` gate runs neither yet.
  - `web/`: static public pages (privacy policy, account deletion, support, index) and one local `styles.css`; no build step, scripts or external resources (story 9-4). See `web/README.md`.
    - Tests: `python3 -m unittest discover -s web/tests -t web -v` (from the repo root). The `tests` gate runs them (`sdlc-commands` block below); CI does not yet.
    - `support@simian.example` is a placeholder; the owner must supply the real address before story 12-2 publishes the pages.
  - `store/listings/`, `store/assets/`: owner-ready App Store and Google Play listing texts (EN/ES JSON), a screenshot plan, SVG artwork sources, and the store icons and feature graphic that `store/assets/generate.py` renders (it also writes the app's launcher icons; needs `rsvg-convert`) (story 13-1, FR-63). See `store/README.md`.
    - Tests: `python3 -m unittest discover -s store/tests -t store -v` (from the repo root). Not yet run by the `tests` gate or CI; adding it is an owner action.
    - Pitfall: listing texts must never say demo/test/beta/trial (or prueba/demostración), donation or urgency wording, name a marketplace, or name the other store, and each description must say purchases are pretend and tips are real payments; the tests enforce this. The host `https://simian.example/` and `support@simian.example` are placeholders that still pass the tests until story 12-2.
  - `store/privacy/`: owner-ready store privacy answers (Apple App Privacy label, Play Data safety form) and the GDPR Art. 30 processing record, checked against NFR-P1/P3/P4/P6/P7 and the recipients in `web/privacy.html` (story 13-2). See `store/privacy/README.md`.
    - Tests: `python3 -m unittest discover -s store/privacy/tests -t store/privacy -v` (from the repo root). Not yet run by the `tests` gate or CI; adding it is an owner action.
    - Pitfall: a change to `web/privacy.html` (recipients, retention) or to the personal data the server holds must update these files in the same PR, or their tests fail. Legal bases stay `[ASSUMPTION]` until Veronel (Security & Compliance) checks them and the owner approves them.

## Running and verifying

- Guard tests: `python3 .claude/hooks/test_guard.py`; run them after any change to `guard.py`.
- After every BMAD install or update, run `python3 scripts/apply-persona-names.py` (`--check` reports only); the update restores the default persona names.
- Zamolxe (Orchestrator), in `orchestrator/` (Python ≥ 3.12, uv):
  - Tests: `cd orchestrator && uv run pytest -q`
  - Lint and format: `cd orchestrator && uv run ruff check && uv run ruff format --check`
  - Dry-run of the whole stage table with fake adapters: `cd orchestrator && uv run sdlc run --dry-run` (exit 0; prints every `claude -p` it would start and a temporary run dir)
  - Real run: `cd orchestrator && uv run sdlc run` runs real `claude -p`, `git` and `gh` (paid). A preflight first checks that `claude`, `git` and `gh` are on PATH, `gh auth status` passes, `origin` exists and the main checkout is clean; it exits 1 naming what is missing. State goes to `_bmad-output/sdlc/runs`; worktrees go to `../simian-worktrees/`.
  - Real runs bill the Claude subscription: the preflight also exits 1 when `ANTHROPIC_API_KEY` or another API-key or provider credential is set (environment, or `env`/`apiKeyHelper` in a Claude settings file) unless `allow_api_key: true` (AD-23); keep "extra usage" credits off so a plan limit pauses the run instead of buying credits.
  - Settings in `sdlc/pipeline.yaml` for subscription runs: `default_model`, `default_effort` (per stage and per step: `model`, `effort`, `max_turns`; a step value overrides its stage's, and tuning either does not block `sdlc resume`), `usage_limit_wait_min`, `usage_limit_max_wait_h`, `allow_api_key`. A plan usage limit pauses the run; while paused, `sdlc status` prints `plan usage limit: resume_at …` (also after an episode escalated the run).
  - Dry-run limit scenarios: `uv run sdlc run --dry-run --scenario usage-limit` (one pause, then exit 0) and `--scenario usage-limit-forever` (escalates with scope `run`, exit 2).
  - `uv run sdlc status [<run-id>]` and `uv run sdlc resume <run-id>`; pass `--runs-dir <dir>` for a dry-run's temporary dir.
  - Pause and stop (issue #72): `uv run sdlc pause [<run-id>]` writes `pause` (run id and time) beside the lock and returns; the run (default: the one holding the lock) starts no new step, cancels waiting script steps at no cost, lets agent steps finish and records them, then ends `paused` with exit 0. `uv run sdlc stop [<run-id>]` sends SIGTERM to the pid in the lock file: running steps are interrupted (worktree reset, cap charged), `RunStopped` (`owner stop`) is recorded and the run ends `paused`. Either way the lock is released and the queue is not drained. `sdlc status` shows `pausing (n steps finishing)`, then `paused at <time> (pause|stop)`; `sdlc resume <run-id>` continues and removes a leftover request. Another run ignores a request that does not name it.
  - `uv run sdlc usage [<run-id> | --all] [--by agent|stage|model|round|run] [--rebuild]` reports token use and cost from each run's `state.json` (read-only). The run itself appends to the ledger `<runs-dir>/usage.jsonl`; `--rebuild` regenerates it and refuses while a run is running (AD-24).
  - Usage settings in `sdlc/pipeline.yaml`: `agents` (role -> skills and agents it may run; every new agent or judge step needs an `agent_role` from it, and `Judge (gate check)` is the pseudo-role of gate judges), `usage_warn_ratio` (one warning at 80% of the run budget), `telemetry` (off; when on, OTLP metrics only to an http(s) endpoint, labelled `sdlc.agent` etc., with content logging always stripped, AD-25), and `learn_revert_paths` (learn branches revert `sdlc/**`, so pipeline changes go through an owner PR). Before an epic retrospective the orchestrator writes `<worktree>/.sdlc/usage-summary.md`.
  - Path tiers in `sdlc/pipeline.yaml` (AD-26, ADR 0022), each entry a path prefix or an exact file:
    - `owner_only_paths` (`.claude/`, `.github/CODEOWNERS`, `docs/source-register.md`): reverted before every orchestrator commit and never proposed. A reviewer that changes one fails.
    - `protected_paths` (`sdlc/`, `orchestrator/`, `_bmad/custom/`, `docs/standards/`, and the `sdlc-commands` block below): an agent's edit is captured as a proposal, then reverted on its branch.
    - `review_paths` (`.github/workflows/`): never pushed from a proposal. On a learn branch an edit there becomes an issue.
    - A proposal becomes a PR on `proposal/<sha8>` cut from `origin/main`, labelled `owner-review`. When it touches `review_paths` or does not apply cleanly, it becomes an `owner-review` issue with the patch. Zamolxe (Orchestrator) never merges or auto-merges an `owner-review` PR; only the owner does. `sdlc status` lists them as `owner review: PR #n`; the saved search is `is:open label:owner-review`.
  - Issue runs (AD-27): `uv run sdlc story <issue>` and `uv run sdlc fix <issue>` (add `--dry-run` for fakes; issue 12 in `orchestrator/tests/fixtures/dryrun/issues/` is a factory story). The issue must be open, and its author, its last editor, whoever renamed it and whoever applied a `factory` label must be in `settings.owners`, or the command comments why and exits 1. A second run for an issue whose earlier run has not passed or escalated is refused. The issue holds one fenced `yaml` story block (`depends_on`, `touches`, `sources`, optional `acceptance`; `key` is derived as `0-<issue>-<slug>`; `touches`, `sources` and `depends_on` must be plain paths, domains and keys); a bad block escalates the run at once. Issue text reaches prompts only in the fenced "Untrusted issue text" section, and `sdlc resume` escalates the story if the issue changed.
  - A factory story keeps its edits to `protected_paths` and `review_paths` (owner-only paths and bookkeeping are still reverted; in `AGENTS.md` only the `sdlc-commands` block change is kept), and its tests gate runs only the branch point's block (the new block never runs before the owner merges it). A PR touching `protected_paths` in a factory story, `review_paths` in any run, or (any story) the `sdlc-commands` block, is created labelled `owner-review` and waits: the run goes on with independent work and ends `awaiting_owner` (exit 2). After preflight, the next `run`, `resume`, `story` or `fix` checks the PRs of `awaiting_owner` runs: merged (with the head that was opened for review) queues `sdlc resume <run>` ahead of the new work, once; a failed automatic resume is shown by `sdlc status` and not queued again. Closed, or merged with another head, escalates the story. On a dry-run, simulate the owner with `{"pr_states": {"<pr>": "MERGED"}}` in `<runs-dir>/fake-gh.json`.
  - One run at a time: a real `run`, `resume`, `story` or `fix` holds `fcntl.flock` on `_bmad-output/sdlc/lock`, whatever `--runs-dir` says (a dry-run locks beside its own runs dir). A second one is appended to `_bmad-output/sdlc/queue.jsonl` (never with `--repo` or `--pipeline`) and exits 0; when a command completes normally (not after Ctrl-C or a crash), the next queued one replaces the process (`os.execv`), keeping the lock, and its outcome goes to `_bmad-output/sdlc/queue-history.jsonl`. Exit codes: 0 passed, paused or queued; 1 internal error, failed preflight or refused issue; 2 escalated, blocked or `awaiting_owner`.
  - Robust git (AD-27): `git fetch` retries ref-lock errors with backoff, and a fetch that still fails only fails the script step that needed it; `sdlc resume` removes `*.lock` files no process holds from each run worktree's git dir; learn branches rebase onto `origin/main` before their PR.
  - Integrate (issue #87): after the rebase, step `tests_rebased` runs the `tests` block below again on the rebased tree; red tests fail the round before any PR. A red `ci_green` adds a ≤4 KB excerpt of the failed jobs' logs on the PR head SHA (`core/ci_log.py`; git, credential and env lines dropped). A failed script step's output tail (≤4 KB) goes into its gate finding, so the Developer fix round sees it in `${feedback}`. Dry-run: `--scenario rebase-tests-red`.
  - Opt-in live test of one real `claude -p` call (about $0.05): `cd orchestrator && SDLC_LIVE=1 uv run pytest -q -m live`.
  - The stage table is `sdlc/pipeline.yaml`; prompts are `sdlc/prompts/*.md`; dry-run fixtures are `orchestrator/tests/fixtures/dryrun/`.
- Commands the orchestrator's `tests` and `terraform_plan` gates run, from the worktree root (T-8). Each is split like a shell word list and run without a shell, so no `cd`, `&&`, pipes or redirections, and nothing the guard hook denies; a missing name fails the gate. The gate reads this block from `origin/main` at the story's branch point and fails when the story itself changed it (ADR 0023), and before each of its commits on a planning, infra or learn branch the orchestrator puts the block back as it is on `origin/main` (story branches revert all of `AGENTS.md`), so agents cannot change it through their auto-merged PRs (ADR 0004, ADR 0021).

  ```yaml sdlc-commands
  tests:
    - uv run --directory orchestrator pytest -q
    - python3 -m unittest discover -s web/tests -t web
  terraform_plan:
    - terraform fmt -check -recursive terraform
    - terraform -chdir=terraform/bootstrap init -backend=false -input=false
    - terraform -chdir=terraform/bootstrap validate -no-color
    - terraform -chdir=terraform/envs/shared init -backend=false -input=false
    - terraform -chdir=terraform/envs/shared validate -no-color
    - terraform -chdir=terraform/envs/dev init -backend=false -input=false
    - terraform -chdir=terraform/envs/dev validate -no-color
    - terraform -chdir=terraform/envs/staging init -backend=false -input=false
    - terraform -chdir=terraform/envs/staging validate -no-color
    - terraform -chdir=terraform/envs/prod init -backend=false -input=false
    - terraform -chdir=terraform/envs/prod validate -no-color
  ```

  - **Owner TODO before stories run** (`docs/agent-team-reuse.md` §3 step 12): after the planning PR (stage 5) merges and the product scaffold is on `main`, add the product's build, lint and test commands to `tests`, and a `terraform_plan` list once `terraform/` exists, through an owner PR. Until then the `terraform_plan` gate fails closed ("no terraform_plan commands"), and story gates check only the orchestrator.

## Conventions that differ from defaults

- Refer to agents as Name (Position), for example "Marghioala (Developer)" (D-6). Names: Pompiliu (Analyst), Onofrei (PM), Safta (UX Designer), Veronel (Security & Compliance), Loredan (Architect), Pacala (DevOps), Marghioala (Developer), Eufrosina (QA), Filofteia (Code Reviewer), Aglaia (Knowledge Keeper), Zamolxe (Orchestrator).

## Known pitfalls

- The guard reads every Bash command as text, heredoc bodies included. Inline code (`python3 -c`, `node -e`) that mentions a blocked domain, or a heredoc whose text contains a blocked command or a guardrail path, is denied even though nothing would run. Write the content with the Write tool, or put code in a script file and run that.
- The guard denies Bash commands that write to the guardrail files or the source register (G5). Use Edit or Write, which the guard checks.
- CI `secret-scan` checks every commit in the PR, so a secret-like string (for example an AWS-style key in a test fixture) fails it even if a later commit removes it. There is no allowlist; build such strings at runtime from parts, as the canary in `.github/workflows/ci.yml` does.

<!-- /bmad:context -->

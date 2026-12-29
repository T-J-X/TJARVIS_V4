# Implementation 28 — Codex Workspace Setup

## Purpose

This file defines how the TJARVIS pack should be placed and used with Codex CLI, Codex UI/Web, GitHub, skills, and MCPs.

## Existing repository and cloud review

For an existing checkout start with [the V4 work queue](../TASKS.md).
Skip the new-repository and host provisioning examples below. Review the
current signed parent, open branches and PRs through GitHub. Keep a fresh
review branch per bounded task. The signed GitHub tree is authoritative
when a cloud export is incomplete.

### Tools and prerequisites

- Follow [the tool policy](17-mcp-tool-access-policy.md) and the eight
  [project skills](../skills/README.md). Project configuration and
  requirements describe policy and recommended tools. They do not establish
  connected accounts or grant access.
- On 2026-12-29 the cloud review used the GitHub connector for read-only
  refs, trees and open reviews, the cloud filesystem for isolated source
  and fixtures, and private Library for handoffs. The task board and
  GitHub reviews are sufficient for tracking. Recheck connector access
  with each environment change.
- Offline checks used Git 2.56.1, Rust and Cargo 1.96.1 with rustfmt and
  Clippy, Node 24.22.3, pnpm 10.34.10, Playwright 1.62.1 and Chromium
  156.0.8078.79. Use the committed locks and check current CI separately.
  The browser suites use the local Playwright runner on loopback.
- The cloud session offered product design audit, React best practices
  and frontend testing guidance. The Browser plugin was unavailable.
  Use the [dashboard checks](../skills/nextjs-dashboard/SKILL.md#dashboard-checks)
  with the pinned project runner. No live Discord, customer, payment or
  deployment connector is needed for these checks.
- Docker CLI 29.9.2 was present. No project PostgreSQL or Redis connection
  was configured. Podman, `just`, `psql` and `redis-cli` were absent.
  A separate runtime-window check used temporary synthetic tables in
  PGlite 0.5.17 with PostgreSQL 18.7 in WebAssembly. It covers selected
  SQL and worker inputs. Real service concurrency, migrations and cache
  invalidation remain unverified. Use isolated fixtures for service tests.

### Reproduce checks

In an isolated checkout without service credentials, use populated dependency
caches for the offline flags. Use a separate empty Cargo target directory
for each source export, including baseline and candidate checks. Sharing
build output between checkouts with different code and matching timestamps
can reuse a stale test binary. Dependency downloads may share a cache.
Run the applicable checks for the changed area.

```sh
git status --short --branch
git diff --check
git diff --cached --check
CARGO_TARGET_DIR="$(mktemp -d)" || exit 1
export CARGO_TARGET_DIR
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings
cargo test --locked --offline --workspace --all-features -- --test-threads=1
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch
cargo run --locked --offline -p tjarvis-bot
export NEXT_TELEMETRY_DISABLED=1
pnpm --dir apps/dashboard install --frozen-lockfile --offline --ignore-scripts
pnpm --dir apps/dashboard run typecheck
pnpm --dir apps/dashboard run lint
pnpm --dir apps/dashboard run test
pnpm --dir apps/dashboard run build
```

The disconnected bot should report an idle lifecycle and ignore its
sample event. The dashboard test command runs each `*.test.cjs` file
in a separate Node process. It checks the typed API client and local
examples for Audit, Tickets, Moderation, Onboarding, Events,
Translations, Verification, Auto-Responder and
[Dynamic Channel Names](../modules/35-dynamic-channel-names.md#compare-four-channel-name-examples).
The API
test invokes the locked Axum route fixture with Cargo in offline mode.
Run it from a complete Rust workspace with cached dependencies. None
of these tests needs a running server, browser or service credentials.

Use one local production build for both browser suites. With a compatible
Chromium on the runner, start the dashboard on loopback in one terminal.

```sh
pnpm --dir apps/dashboard run start --hostname 127.0.0.1 --port 3000
```

From the repository root in a second terminal, set `CHROMIUM_PATH` to
the local executable if needed. Stop the server after the checks.

```sh
pnpm --dir apps/dashboard run test:guild-scope http://127.0.0.1:3000
pnpm --dir apps/dashboard run test:admin-access http://127.0.0.1:3000
```

Record the command, environment, actual result and missing prerequisites.
Keep synthetic UI screenshots tied to the dashboard revision they depict.

### Owner signing handoff

Keep the source-only patch and evidence private. Record the base commit,
base tree, result tree, intended review branch, SHA-256 checksums, tests and
independent reviews. Replay the patch against its exact parent, compare the
tree and reverse the replay in an isolated index. Preserve unmaterialized
entries unchanged. If the selected parent or target branch moves, verify
the diff and rerun affected tests.

Keep the ordered branch deltas distinct from cumulative replay checks.
Apply a dependency once. Preserve the exact parent and result tree per
step and the private file IDs. Continue independent work while signatures
are queued. Dot coordinates owner-local GPG signing. Verify the signature,
parent and tree before marking the handoff complete. Never transfer keys or
push unsigned commits as the owner.

## Historical host setup for a new environment

```txt
Ubuntu server = real development environment
GitHub repo = source of truth
Codex CLI on Ubuntu = implementation/build/test work
Codex UI/Web = branch, PR, review, and parallel-agent workflow
Mac = operator machine over SSH/Tailscale
```

## Repository root

The repo root must contain:

```txt
AGENTS.md
README.md
FILE_INDEX.md
architecture/
implementation/
modules/
codex-prompts/
contractor-prompts/
research/
ops/
apps/
crates/
migrations/
tests/
docs/
.codex/
skills/
```

Codex tasks must run from the repository root so `AGENTS.md` and project-level `.codex/config.toml` are visible.

## Ubuntu server placement

Recommended path:

```txt
~/projects/tjarvis
```

Example:

```bash
mkdir -p ~/projects/tjarvis
cd ~/projects/tjarvis
# unzip the pack so AGENTS.md is here at the repo root
```

## Initial Git setup for a new repository

After unpacking:

```bash
git init
git add .
git commit -m "chore: initialise TJARVIS architecture pack v0.6"
git branch -M main
git remote add origin git@github.com:<owner>/<repo>.git
git push -u origin main
```

## Codex CLI workflow

Use Codex CLI inside the Ubuntu repo folder:

```bash
ssh <user>@<tailscale-host>
cd ~/projects/tjarvis
codex
```

First implementation task should be platform bootstrap, not a module:

```txt
Read AGENTS.md and codex-prompts/platform-foundation/02-monorepo-bootstrap.md.
Create one branch for monorepo bootstrap.
Implement only that prompt.
Do not build modules.
```

## Codex UI/Web workflow

Use the GitHub repo as the shared source of truth. Codex UI/Web should work from branches/PRs, not from assumed direct SSH filesystem access unless remote connections are explicitly configured and verified.

Safe mental model:

```txt
Codex CLI sees Ubuntu filesystem.
Codex UI/Web sees GitHub/cloud repo.
Git connects both.
```

## Skills placement

Project skills live under:

```txt
skills/<skill-name>/SKILL.md
```

Skills must not duplicate huge architecture text. They must reference this pack and load only the files required for the task.

## MCP config placement

Project MCP/config placeholder:

```txt
.codex/config.toml
```

Personal Codex defaults remain outside the repo:

```txt
~/.codex/config.toml
```

Do not commit secrets, tokens, database passwords, Tailscale auth keys, Stripe keys, Discord bot tokens, OAuth secrets, or production environment files.

## Minimum first MCP/tool stack

Start with context-heavy, low-risk tools:

```txt
GitHub
Filesystem/repo context
Docs/search
PostgreSQL read-only
Playwright
GitHub Issues/Linear/Jira
```

Add later:

```txt
Sentry/observability
Cloud provider read-only/staging-only
Redis inspection
OpenAPI/schema tooling
Stripe
```

## Forbidden access at start

Codex must not receive:

```txt
Production DB write access
Production deploy mutation
Secrets manager write access
Discord bot token access
Stripe mutation access
Mass Discord role/channel mutation tools
User DM/send-message tools
```

## First task order

Follow the [build order lock](../README.md#build-order-lock). Prompt numbers
identify files and can differ from the dependency order.

```txt
1. codex-prompts/platform-foundation/02-monorepo-bootstrap.md
2. codex-prompts/platform-foundation/03-platform-database-foundation.md
3. codex-prompts/platform-foundation/05-runtime-config-compiler.md
4. codex-prompts/platform-foundation/04-discord-gateway-foundation.md
5. codex-prompts/platform-foundation/06-discord-sync-layer.md
6. codex-prompts/platform-foundation/07-dashboard-foundation.md
7. codex-prompts/platform-foundation/08-entitlements-founder-access.md
8. codex-prompts/platform-foundation/09-webhook-alias-manager.md
```

Do not start with a user-facing module before these foundations exist.

# Implementation 28 — Codex Workspace Setup

## Purpose

This file defines how the TJARVIS pack should be placed and used with Codex CLI, Codex UI/Web, GitHub, skills, and MCPs.

## Recommended operating model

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

## GitHub source of truth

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

```txt
1. codex-prompts/platform-foundation/02-monorepo-bootstrap.md
2. codex-prompts/platform-foundation/03-platform-database-foundation.md
3. codex-prompts/platform-foundation/04-discord-gateway-foundation.md
4. codex-prompts/platform-foundation/05-runtime-config-compiler.md
5. codex-prompts/platform-foundation/06-discord-sync-layer.md
6. codex-prompts/platform-foundation/07-dashboard-foundation.md
7. codex-prompts/platform-foundation/08-entitlements-founder-access.md
8. codex-prompts/platform-foundation/09-webhook-alias-manager.md
```

Do not start with a user-facing module before these foundations exist.

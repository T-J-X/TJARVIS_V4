# AGENTS.md — TJARVIS Codex Instructions

## Project identity

TJARVIS is a premium modular Discord control plane built with:

- Rust + Twilight bot
- Rust + Axum API
- Rust worker
- PostgreSQL
- Redis
- Next.js dashboard
- shadcn/ui

## Operating rule

Do not build multiple modules in one task.

Use one bounded prompt from `codex-prompts/` and one branch per module/platform slice.

Start with [the V4 task board](TASKS.md) and the existing
[project skill index](skills/README.md). Coordinate shared contracts
before assigning disjoint module work.

## Must read

- `README.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/16-codex-agent-operating-model.md`
- `implementation/17-mcp-tool-access-policy.md`
- relevant module spec
- relevant implementation contracts

## Forbidden

- committing secrets
- touching production credentials
- deploying production automatically
- modifying unrelated modules
- bypassing the module acceptance checklist
- skipping mobile/iPad dashboard requirements
- bypassing Discord permission/capability policy
- bypassing rate-limit/idempotency rules

## Definition of done

- tests pass
- docs updated
- acceptance checklist satisfied
- security review complete
- architecture compliance review complete

## v0.4 Hard Guardrails — Do Not Invent Architecture

If the architecture pack does not define a required behaviour, stop and document the gap.

Do **not** invent new platform-wide patterns, services, schemas, auth models, billing models, deployment models, command conventions, permission models, or module contracts without an Architecture Decision Record.

Required behaviour for ambiguous work:

1. Create or update an ADR proposal under `docs/adr/` or reference `implementation/18-architecture-decision-records.md`.
2. State the gap clearly.
3. Propose options.
4. Mark the PR as blocked until TJX/platform-owner approval is recorded.

## Persistence Boundary

Only database-foundation, migration, or explicitly approved persistence tasks may create or modify migrations, crates/db schema code, or database tables.
For all other tasks, if persistence appears necessary, stop and document an architecture gap.

Codex, contractors, and agents may implement bounded tasks. They may not silently redefine the system.

## Production Approval

Only the platform owner/TJX may approve production deploys unless explicit written delegation exists in the release ticket.

Codex may not approve production deploys.
Contractors may not approve production deploys by default.
Approval must be recorded in the PR or release ticket.


## v0.6 Codex Workspace Rules

Project-level Codex configuration belongs in `.codex/config.toml`.
Reusable task guidance belongs in `skills/<skill-name>/SKILL.md`.

Do not copy large architecture sections into every prompt or skill. Reference the pack files and load only the context required for the current task.

Music is roadmap-only at launch. Codex must not implement music playback unless a future ADR explicitly changes launch scope.

High-risk modules must read their matching `implementation/high-risk-schemas/*.md` file before implementation.

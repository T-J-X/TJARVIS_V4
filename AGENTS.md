# AGENTS.md — TJARVIS Codex Instructions

## Project identity

TJARVIS V4 is an independent modular Discord bot and dashboard. Keep V3
source, accounts and data separate. The [README](README.md#development-status)
describes current behavior. The target stack includes

- Rust + Twilight bot
- Rust + Axum API
- Rust worker
- PostgreSQL
- Redis
- Next.js dashboard
- shadcn/ui

## Operating rule

Do not build multiple modules in one task.

Use one bounded prompt from `codex-prompts/`, one branch, one PR and one
acceptance checklist for a module or platform slice.

Start with [the V4 task board](TASKS.md) and the existing
[project skill index](skills/README.md). Verify the signed parent, current
branches and open reviews before editing. The coordinator owns shared
access, billing, routing and persistence contracts. Assign module owners
disjoint work and rotate independent review and QA within available slots.

Use the [flagship acceptance queue](TASKS.md#flagship-acceptance-queue) for
Events and Translations. Compare each dashboard state with its V4 source
and record phone and desktop viewport captures from the local build.
Keep display tiers, module grants, activation and Discord permissions
distinct. Follow the [component patterns](implementation/23-dashboard-component-patterns.md)
for typography, controls, keyboard focus and touch targets.

## Must read

- `README.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/16-codex-agent-operating-model.md`
- `implementation/17-mcp-tool-access-policy.md`
- [Schema index](implementation/26-high-risk-module-schema-index.md) and the matching flagship or high-risk schema
- [Workspace checks and owner signing](implementation/28-codex-workspace-setup.md)
- relevant module spec
- matching [contractor brief](contractor-prompts/00-how-to-use-these-prompts.md) and [bounded module prompt](codex-prompts/INDEX.md#modules)
- relevant implementation contracts

## Forbidden

For cloud review, use synthetic guilds and users, mocked Discord APIs and
isolated fixtures. Keep production, account sign-in, live billing, private
messages and host provisioning outside these checks.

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
- independent QA and domain review recorded, including UX review for flagship interfaces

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

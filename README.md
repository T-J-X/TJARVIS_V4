# TJARVIS Architecture Pack v0.5 — Implementation Operating Model

This pack is the source of truth for building TJARVIS as a premium, modular Discord control plane.

v0.5 includes all v0.2 architecture and implementation-hardening files, plus the operating model required for safe Codex/contractor execution:

- One module = one branch = one PR.
- No giant "build all modules" prompts.
- Separate Codex prompts by platform foundation, repo foundation, and module.
- Ubuntu 26.04 clean-server reset guide and scripts.
- MCP/tool access policy.
- Architecture compliance reviewer prompt.
- Universal module acceptance checklist.
- Test, CI/CD, secrets, release, incident, and local-dev contracts.

## Locked product bar

1. First-time setup is smoother than every competitor.
2. No ID-pasting for normal users.
3. Channels, roles, events, and webhooks sync cleanly.
4. Module cards are beautiful and not cluttered.
5. Mobile/iPad configuration is genuinely good.
6. Events feels like a specialist event product.
7. Translations Mesh feels unique and premium.
8. Tickets is not shallow.
9. Moderation is reliable, fast, and safe.
10. Free tier is competitive enough to spread.

## How to use this pack

Start with:

1. `codex-prompts/00-operating-rules/00-master-codex-operating-model.md`
2. `ops/ubuntu-26.04-clean-reset/README.md`
3. `implementation/10-local-dev-environment.md`
4. `implementation/15-module-acceptance-checklist.md`
5. One module prompt from `codex-prompts/modules/`

Do not ask Codex to build multiple modules in one task. Use the module-specific prompt and acceptance checklist.

---

## v0.2 base notes retained

# TJARVIS Architecture Pack v0.2 — Contractor-Grade Implementation Baseline

This pack upgrades v0.1 from product architecture into an implementation baseline suitable for staged builds and separate contractor/Codex tasks.

## Locked product standard

1. First-time setup is smoother than every competitor.
2. No ID-pasting for normal users.
3. Channels, roles, events, and webhooks sync cleanly.
4. Module cards are beautiful and not cluttered.
5. Mobile/iPad configuration is genuinely good.
6. Events feels like a specialist event product.
7. Translations Mesh feels unique and premium.
8. Tickets is not shallow.
9. Moderation is reliable, fast, and safe.
10. Free tier is competitive enough to spread.

## v0.2 hardening additions

- Real database schema contracts and migration rules.
- Gateway sharding strategy.
- Discord permission/capability compatibility layer.
- Rate-limit, idempotency, retry, and dead-letter architecture.
- Runtime config compiler contract.
- Module-by-module implementation separation.
- Flagship module schemas for Events, Translations, Tickets, and Moderation.
- Founder access safety limits.
- Cross-server alliance abuse controls.
- Economy module renamed away from casino framing.

## Build rule

Do **not** ask Codex or contractors to "build all modules" in one prompt.

Each module must be implemented as its own separate work item using the specs in:

- `modules/`
- `implementation/module-contracts/`
- `contractor-prompts/`

The platform core must be implemented first, then modules can be added one at a time.

## Launch rule

All modules except Music are launch-target modules. Music remains a roadmap module because it is a separate audio infrastructure problem.


## v0.5 Execution-Safety Additions

This version clarifies the launch scope and adds final contractor/Codex guardrails.

- **35 modules are documented.**
- **34 modules are launch modules.**
- **Music is roadmap-only and must not be implemented for launch unless a later ADR changes that decision.**
- Added high-risk module schema/workflow specs.
- Added ADR, feature flag, health check, permission health, audit taxonomy, dashboard component, data classification, command versioning, and enforcement-rule contracts.
- Added safer Ubuntu cleanup split: TJARVIS-only cleanup vs explicit total dev-server reset.
- Added AGENTS.md rule: do not invent architecture; document gaps and request an ADR.

## Build Order Lock

Platform foundation first:

1. Monorepo bootstrap
2. Database foundation
3. Runtime config compiler
4. Discord gateway foundation
5. Discord sync layer
6. Dashboard foundation
7. Entitlements/founder access
8. Webhook alias manager

Quality-bar modules next:

1. Activity & Audit Logging
2. Tickets & Transcripts
3. Moderation & Auto-Mod
4. Welcome/Onboarding
5. Events
6. Translations & Language Mesh
7. Verification & Anti-Raid
8. Auto-Responder & Triggers

No module is accepted without the universal module acceptance checklist.


## v0.5 frontend contract update

This version adds `implementation/27-dashboard-frontend-contract.md`, a strict dashboard implementation contract that consolidates frontend rules for stack, routes, shared components, module pages, module cards, API usage, toasts, mobile/iPad behaviour, previews, and Playwright testing.

The dashboard foundation Codex prompt now reads the frontend contract and must use the shared dashboard component system instead of inventing per-module UI patterns.


## v0.6 Codex Workspace Readiness Addendum

v0.6 adds the final Codex project/workspace preparation layer:

- `.codex/config.toml` project-scoped placeholder configuration.
- `.codex/requirements.toml` project tooling checklist.
- `skills/*/SKILL.md` reusable Codex skill definitions.
- Music prompt hardened as roadmap-only so Codex cannot accidentally implement playback.
- High-risk module prompts now explicitly read their matching high-risk schema/workflow files.
- `implementation/28-codex-workspace-setup.md` explaining where this pack belongs on the Ubuntu server, GitHub, and Codex CLI/UI workflows.

Execution rule remains:

```txt
One module.
One branch.
One PR.
One acceptance checklist.
No production secrets.
No production mutation without TJX approval.
```

# Codex Prompt — Module 08: Translations And Language Mesh

Build **only** this module. Do not implement any other module.

## Status

Launch target

## Context docs

- `modules/08-translations-and-language-mesh.md`
- `implementation/06-module-worker-contract.md`
- `implementation/04-rate-limit-idempotency-contract.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/05-runtime-config-compiler.md`
Also use `implementation/flagship-schemas/translations-schema.md`. Implement usage metering and intent fallback.

## Required deliverables

1. Module manifest with id, pricing, intents, capabilities, entitlements, events consumed, jobs, dashboard panels.
2. Module-owned database migration or explicit no-table decision.
3. Rust handlers for events/interactions/jobs relevant to this module.
4. Axum API routes for dashboard configuration.
5. Dashboard page/components with mobile/tablet behavior.
6. Health checks and permission scanner integration.
7. Test mode/preview if relevant.
8. Outbox/rate-limit/idempotency integration for Discord writes.
9. Documentation page.
10. Unit and integration tests.

## Non-goals

- Do not bypass platform webhook manager.
- Do not add raw provider billing calls.
- Do not assume Discord role names.
- Do not require users to paste Discord IDs.
- Do not implement unrelated modules.

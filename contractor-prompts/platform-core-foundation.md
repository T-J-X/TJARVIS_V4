# Codex Prompt — Platform Core Foundation

Build only the TJARVIS platform foundation. Do not implement feature modules beyond stubs/manifests.

## Context docs

- `architecture/01-platform-architecture.md`
- `implementation/01-database-schema-contract.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/05-runtime-config-compiler.md`
- `implementation/08-api-contracts-openapi.md`

## Deliverables

- Rust workspace crates for core, db, auth, billing, modules, discord, telemetry.
- Postgres migrations for users, guilds, installations, modules, entitlements, audit, jobs, outbox.
- Axum API skeleton with auth/session placeholders.
- Module registry infrastructure.
- Runtime config compiler skeleton.
- Tests for core entitlement resolution and module config publishing.

## Non-goals

- Do not build Events, Tickets, Translations, or Moderation logic.
- Do not create fake UI pages for all modules.

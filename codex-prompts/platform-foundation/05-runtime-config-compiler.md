# Codex Prompt — Runtime Config Compiler

## Goal

Implement the compiled guild runtime config pipeline.

## Read

- `implementation/05-runtime-config-compiler.md`
- `architecture/12-runtime-performance.md`
- `implementation/01-database-schema-contract.md`

## Tasks

1. Define runtime config structs.
2. Compile guild_modules + module_settings + entitlements + access rules.
3. Store versioned runtime_config_versions.
4. Publish cache invalidation event.
5. Load from memory/Redis/Postgres fallback.
6. Add tests.

## Acceptance criteria

- compile path deterministic
- version increments on publish
- disabled module excluded from event routes
- entitlement-denied features excluded/marked locked
- rollback to previous version works

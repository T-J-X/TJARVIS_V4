# Codex Prompt — Platform Database Foundation

## Goal

Implement core database migrations and repository skeletons for the TJARVIS platform.

## Read

- `implementation/01-database-schema-contract.md`
- `implementation/flagship-schemas/*.md`
- `implementation/07-retention-and-cleanup-jobs.md`
- `implementation/15-module-acceptance-checklist.md`

## Scope

Core tables only:

- users
- discord_accounts
- guilds
- guild_sync_state
- guild_modules
- module_settings
- runtime_config_versions
- entitlements
- entitlement_assignments
- webhook_aliases
- audit_logs
- jobs
- job_runs
- outbox_events
- discord_delivery_attempts
- interaction_dedupes

## Acceptance criteria

- migrations apply on fresh DB
- tenant boundary by guild_id exists where required
- indexes match query paths
- tests verify migration application
- docs updated

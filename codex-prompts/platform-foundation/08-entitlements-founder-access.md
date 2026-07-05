# Codex Prompt — Entitlements and Founder Access Foundation

## Goal

Implement internal entitlements, trials, lifetime unlocks, and founder access foundation.

## Read

- `architecture/05-billing-entitlements.md`
- `architecture/06-founder-access.md`
- `implementation/module-contracts/founder-safety-limits.md`
- `implementation/12-secrets-and-env-contract.md`

## Tasks

1. Implement entitlement models.
2. Implement founder_accounts.
3. Implement per-server lifetime unlock resolution.
4. Implement 3-day no-card trial entitlement.
5. Implement access summary API.
6. Implement top navbar access summary shape.
7. Add tests for multiple founders in one server.

## Acceptance criteria

- Founder identity by Discord user ID
- multiple founders collapse into one server state
- Founder includes translations commercially
- Founder does not bypass safety/rate/retention limits
- module cards do not repeat Founder/Lifetime chips

---
name: discord-platform
description: Implement/review Discord gateway, interactions, permissions, webhooks, commands, sharding, intents, and capability policy.
---
# Discord Platform Skill

## Purpose

Implement/review Discord gateway, interactions, permissions, webhooks, commands, sharding, intents, and capability policy.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `implementation/02-gateway-sharding-contract.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/22-permission-health-check-contract.md`
- `implementation/25-discord-command-versioning-contract.md`
- `architecture/10-webhook-alias-manager.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

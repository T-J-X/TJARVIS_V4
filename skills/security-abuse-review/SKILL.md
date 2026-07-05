---
name: security-abuse-review
description: Review permission escalation, webhook abuse, cross-server abuse, translation loops, PII, OAuth, secrets, and sensitive actions.
---
# Security Abuse Review Skill

## Purpose

Review permission escalation, webhook abuse, cross-server abuse, translation loops, PII, OAuth, secrets, and sensitive actions.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `implementation/12-secrets-and-env-contract.md`
- `implementation/17-mcp-tool-access-policy.md`
- `implementation/21-audit-event-taxonomy.md`
- `implementation/24-data-classification-policy.md`
- `implementation/module-contracts/cross-server-alliance-abuse-controls.md`
- `implementation/module-contracts/founder-safety-limits.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

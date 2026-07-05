---
name: qa-test-review
description: Generate/review tests for modules, platform services, dashboard flows, rate limits, idempotency, and rollback.
---
# Qa Test Review Skill

## Purpose

Generate/review tests for modules, platform services, dashboard flows, rate limits, idempotency, and rollback.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `implementation/09-test-strategy.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/20-module-health-check-contract.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

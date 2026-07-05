---
name: observability
description: Implement/review logs, metrics, traces, health checks, queue metrics, Discord API error metrics, and per-module/guild telemetry.
---
# Observability Skill

## Purpose

Implement/review logs, metrics, traces, health checks, queue metrics, Discord API error metrics, and per-module/guild telemetry.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `architecture/14-observability-ops.md`
- `implementation/14-incident-response-runbook.md`
- `implementation/20-module-health-check-contract.md`
- `implementation/21-audit-event-taxonomy.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

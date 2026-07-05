---
name: architecture-compliance
description: Review a TJARVIS PR against the architecture pack and return blocking issues first.
---
# Architecture Compliance Skill

## Purpose

Review a TJARVIS PR against the architecture pack and return blocking issues first.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `AGENTS.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/16-codex-agent-operating-model.md`
- `implementation/17-mcp-tool-access-policy.md`
- `implementation/18-architecture-decision-records.md`
- `implementation/21-audit-event-taxonomy.md`
- `implementation/24-data-classification-policy.md`
- `implementation/27-dashboard-frontend-contract.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

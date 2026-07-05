# Architecture Decision Records Contract

## Purpose

TJARVIS uses Architecture Decision Records (ADRs) to prevent Codex, contractors, or internal contributors from inventing new platform-wide patterns without review.

## Rule

If a task requires a behaviour not defined by the architecture pack, implementation contracts, module specs, or AGENTS.md, work must stop and an ADR must be proposed.

## ADR Location

```txt
docs/adr/
```

## ADR Naming

```txt
YYYY-MM-DD-short-decision-name.md
```

Example:

```txt
2026-07-05-runtime-config-diff-publishing.md
```

## ADR Template

```md
# ADR: <Decision Title>

## Status
Proposed | Accepted | Rejected | Superseded

## Context
What gap or conflict exists?

## Decision
What is the chosen path?

## Alternatives Considered
- Option A
- Option B
- Option C

## Consequences
Positive and negative consequences.

## Impacted Areas
- bot
- api
- worker
- dashboard
- database
- modules
- security
- billing

## Approval
Platform owner/TJX approval required for Accepted state.
```

## Blocking Policy

A PR that introduces a new platform convention without an accepted ADR is blocked.

Blocked examples:

- new billing model
- new auth model
- new module manifest convention
- new queue/job pattern
- new command versioning scheme
- new database tenancy strategy
- new permission model
- new production deployment process

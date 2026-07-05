---
name: rust-backend
description: Implement/review Rust bot, Axum API, workers, queues, shared crates, and runtime services.
---
# Rust Backend Skill

## Purpose

Implement/review Rust bot, Axum API, workers, queues, shared crates, and runtime services.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `AGENTS.md`
- `implementation/06-module-worker-contract.md`
- `implementation/05-runtime-config-compiler.md`
- `implementation/04-rate-limit-idempotency-contract.md`
- `implementation/09-test-strategy.md`

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

# Implementation 11 — CI/CD Contract

## Branch model

```txt
main        = protected, production-ready only
develop     = integration branch
feature/*   = one feature/module task
fix/*       = bug fixes
chore/*     = tooling/docs/migrations
```

## Pull request rules

Every PR must include:

- linked issue/task
- affected architecture files
- affected module files
- migration summary if applicable
- test evidence
- screenshots for dashboard changes
- mobile/iPad screenshots for dashboard changes
- security notes if applicable

## Required CI jobs

### Rust

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --workspace`
- migration compile/check

### TypeScript/dashboard

- install dependencies
- typecheck
- lint
- unit tests
- build
- Playwright smoke tests

### Database

- migration up on fresh DB
- migration up on seeded DB
- migration contract checks
- index existence checks for module-owned query paths

### Architecture compliance

Run a scripted checklist against:

- implementation/15-module-acceptance-checklist.md
- implementation/03-discord-capability-policy.md
- implementation/04-rate-limit-idempotency-contract.md
- implementation/05-runtime-config-compiler.md
- implementation/06-module-worker-contract.md

## Deployment gates

Staging deploy may be automatic after CI passes on develop.

Production deploy requires manual approval.

No Codex/agent may deploy production automatically.

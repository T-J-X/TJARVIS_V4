# 01 — Platform Architecture

## Final stack

- Bot: Rust + Twilight
- API: Rust + Axum
- Worker: Rust
- Database: PostgreSQL
- Cache/queue support: Redis
- Dashboard: Next.js + React + TypeScript
- UI: Tailwind + shadcn/ui with custom TJARVIS design system
- Billing: internal entitlement engine with Discord monetisation and Stripe adapters
- Translation backend: LibreTranslate via managed service/container pool

## Process layout

```txt
apps/bot       -> Discord gateway, interactions, module event dispatch
apps/api       -> dashboard API, auth, RBAC, module config, billing
apps/worker    -> scheduled jobs, outbox delivery, social polling, reminders
apps/dashboard -> Next.js frontend/docs shell
```

## Core services

```txt
Discord Sync Layer
Module Registry
Runtime Config Compiler
Permission Scanner
Role Hierarchy Scanner
Webhook & Alias Manager
Entitlement Engine
Job Scheduler
Outbox Delivery
Audit Service
Observability
```

## Core rule

The module engine is hardcoded. Modules are first-party, manifest-driven, configurable products.

Runtime third-party plugin loading is deliberately delayed.

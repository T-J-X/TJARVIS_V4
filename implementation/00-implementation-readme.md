# Implementation Readme

This folder turns the TJARVIS architecture into buildable contracts.

## Contractor sequencing

Build in this order:

1. Platform foundation: auth, Discord sync, Postgres, Redis, module registry, entitlement engine.
2. Runtime foundation: gateway shard manager, event router, runtime config compiler, rate-limit queues.
3. Dashboard foundation: server selector, setup wizard, module control centre, access control, mobile layout.
4. Flagship modules: Events, Translations, Tickets, Moderation.
5. Remaining modules individually, one module per branch/PR/spec.

## Do not do this

Do not generate all modules in one Codex prompt. Do not create placeholder modules with fake behavior. Do not hardcode Discord role names. Do not require users to paste channel/role IDs.

## Definition of done for any module

A module is not complete until it has:

- Database migrations or explicit no-persistence decision.
- Module manifest with permissions, intents, capabilities, entitlements, events, jobs, dashboard panels.
- Runtime handlers wired through the dispatcher.
- Dashboard page or explicit no-UI decision.
- Mobile/tablet behavior.
- Health checks.
- Test mode or explicit reason not applicable.
- Audit/retention policy.
- Rate-limit/idempotency behavior for Discord writes.
- Documentation page.

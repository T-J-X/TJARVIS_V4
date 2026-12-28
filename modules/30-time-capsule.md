# Module 30 — Time Capsule

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Future-dated reveals, server-wide/individual capsule modes, countdowns, edit windows.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Preferred**
- Alias support: **Yes**

Webhook and alias use must go through the platform Webhook & Alias Manager. Modules never store raw webhook tokens.

## Preview decision

**Discord preview:** Required

Preview should show exactly how the module output will look in Discord where useful.

## Access/RBAC

Owner and Discord Administrator have full authority. Delegated Discord roles can be granted module-specific `view`, `edit`, and `publish` access from the TJARVIS Access Control page.

## Health checks

- Missing bot permissions.
- Missing role hierarchy.
- Missing channel access.
- Broken synced channel/role/event references.
- Missing webhook capability where required.
- Entitlement/trial/lifetime state.
- Draft/live mismatch.

## Storage and retention

Use typed tables for hot operational records and JSONB for flexible config. Store minimal content where privacy or volume matters. Retention must be explicit in the module implementation.

## MVP quality bar

This module must satisfy the global product bar: no ID-pasting, clean setup, mobile/iPad usable, permission-aware, and not cluttered.

## Local acceptance · reveal eligibility

The [eligibility check](../crates/modules/src/capsule.rs) compares a due
request to one sealed version and independent access and delivery checks.
All three must identify the same guild, capsule, audience and deadline
at the current evaluation instant. No content or recipient identity is read.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Before an attempt | Run `cargo test --locked -p tjarvis-modules capsule::`. Check the due boundary, cancellation, individual and server audiences, missing decisions and stale evidence. |
| Private countdown | Call `reveal_countdown` with a trusted clock, the sealed version and fresh access checks. Require the same caller, module, destination and audience permissions as a reveal. Two servers with the same local capsule ID must have independent countdowns. |
| Scheduled work | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch capsule_reveal`. A timer setting cannot authorize a gateway trigger. Simulate a deferred retry and two guilds sharing a capsule ID. |
| Reservation | The fixture simulates sequential reservations. Repeat the checks for the authorized principal and pinned version before any [atomic claim](../implementation/04-rate-limit-idempotency-contract.md). Eligibility alone reserves nothing. |

Only a positive interval can appear in the private preview. A missing
countdown can mean the deadline has arrived, the capsule was cancelled
or the caller lost access. Never infer permission to reveal from that result.
The platform must resolve the destination, rate limits and prior claims.
Scheduling, atomic cancellation, access to sealed content, retention,
dashboard controls and Discord delivery remain open.

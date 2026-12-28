# Module 23 — Bump Reminders

## Launch status

**Launch**

## Pricing decision

**Pro or included-lite**

## Purpose

Bump service detection, cooldown timers, role pings, leaderboard, streaks.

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

**Discord preview:** Useful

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

## Local acceptance · reminder attempts

The [reminder check](../crates/modules/src/bump.rs) compares one verified
occurrence with its current guild, channel, role, deadlines and delivery
history. The role must still be able to see the destination. Bot send
and mention permissions alone cannot establish that.

Pin the due time and cooldown deadline to the same occurrence across
retries. A reset from that occurrence's HTTP 429 must be at or after
both deadlines and must have elapsed. Timing alone cannot identify the
operation. Central delivery still verifies the reset's origin, current
route and global limits, retry budget and prior outcomes.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Attempt | Run `cargo test --locked -p tjarvis-modules --lib bump::`. Require the due time and cooldown to have elapsed. Verify authorization, visibility, cancellation and central delivery clearance again on retry. |
| Timer and replay | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch reminder_attempt`. Keep timers off the gateway. Simulate a 429, cancel one server's reminder and replay the same local ID in both servers. |
| Delivery | A passed check reserves nothing. The platform must enforce current limits, atomic claims and a mention restricted to the approved role. |

Signal verification, scheduling, storage, retention, streaks and delivery
remain open. No job or notification is created.

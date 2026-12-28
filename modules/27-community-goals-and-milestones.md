# Module 27 — Community Goals & Milestones

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Goal builder, progress bars, milestone announcements, rewards, history.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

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

## Local acceptance · member progress

The [progress check](../crates/modules/src/goals.rs) calculates the new
member count and whether it crossed a positive goal. Reaching the target
counts as crossing upward. Dropping below it counts as crossing downward.
The caller must verify that both observations concern the same member and
that the change follows the exact prior read.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Calculation | Run `cargo test --locked -p tjarvis-modules --lib goals::`. Check a single transition, an unchanged membership, a missing observation and the numeric bounds. |
| Private preview | Call `preview_progress_bar` with an authorized, fresh count and a positive number of segments. Wrong guilds, wrong goals and unknown counts withhold the preview. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch goal_progress`. Move from 99 to 100 and back. Reject a known replay even after reversal. Check intent and isolation with the same local goal ID in another guild. |
| Freshness | A new gateway sequence cannot establish a new change. An independent source must confirm ordering and duplicates. Reusing verified inputs repeats the calculation. |

At 99 members the four-segment preview shows `███░ 99/100`.
At 100 the bar fills and the count continues
to show the actual total, such as `████ 101/100`. Only the change check
can establish a crossing. A full bar alone cannot justify a reward.

This check stores no identities or progress. Persistent counters, atomic
claims, rejoin rules, announcements and rewards remain open.

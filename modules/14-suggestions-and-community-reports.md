# Module 14 — Suggestions & Community Reports

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro workflow depth**

## Purpose

Suggestions with votes/status, private reports, mod review, anonymous option, rate limits.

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

## Local acceptance · public suggestion votes

The [counter](../apps/bot/src/suggestions.rs) counts distinct eligible
voters in one complete batch of reaction additions to one public, open
suggestion. A replay adds no second voter. A private report, unresolved
reaction or mixed target makes the whole result unavailable.

Pass a trusted evaluation instant to `count_voters`. Set `as_of` on
the suggestion and each reaction from fresh visibility and eligibility
checks for that instant. This is when the caller rechecks the vote,
independent of when the reaction arrived. A stale or future decision
invalidates the batch, including an empty batch with stale target data.
Recheck historical reactions on retry, even when the clock is unchanged.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Eligibility | Run `cargo test --locked -p tjarvis-bot --lib suggestions::`. Verify current public status, access and intent even for an empty batch. Independently check the voter and exact reaction on every frame. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch suggestion_votes`. Check repeated voters, conflicting grants, tenant isolation and denied removals. |
| Privacy | No content, voter list or report details leave the counter. A public vote grants no reviewer access. |

Use fresh decisions and [original frames](../docs/gateway-normalization.md).
The manifest omits `GUILD_MESSAGE_REACTIONS`. Live intake, removal handling,
net vote totals, confidential review, abuse limits, storage and dashboard
actions remain open.

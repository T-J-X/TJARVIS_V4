# Module 20 — Server Analytics & Insights

## Launch status

**Launch**

## Pricing decision

**Pro; long retention yearly/usage-aware**

## Purpose

Member growth, activity, peak hours, invites, command usage, module usage, CSV export.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Not primary**
- Alias support: **No**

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

## Local acceptance · message count

The [message counter](../crates/modules/src/analytics.rs) counts distinct
message IDs within one caller-bounded batch of creates. It needs no
content or user IDs and retains no identifiers after the call. A confirmed
empty batch yields zero. A missing feed or mixed guilds yield no total.

Construct `Coverage::Complete` with the checked guild and the exact
borrowed rows. Pass that value directly to `count_message_creates`.
There is no second slice to replace the original batch with a shorter
one. Confirm each new batch separately, including an empty one. The
caller still verifies intent, collection continuity and batch bounds.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Coverage | Run `cargo test --locked -p tjarvis-modules analytics::`. Require complete coverage for the exact guild and batch, including intent and uninterrupted collection. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch message_batch`. Check replay and shared sequence numbers. Even an explicit request in both plan views cannot subscribe this module to departures. |
| Interpretation | Never sum overlapping batches. Member joins alone cannot establish net growth. This count supplies no export or access authority. |

The [gateway](../implementation/02-gateway-sharding-contract.md) can shed
analytics work under load. The caller must mark such coverage incomplete.
Historical aggregation, retention, export permissions and dashboard
integration remain open.

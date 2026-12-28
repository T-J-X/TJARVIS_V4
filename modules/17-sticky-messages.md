# Module 17 — Sticky Messages

## Launch status

**Launch**

## Pricing decision

**Limited free, Pro multi-sticky**

## Purpose

Bot-managed stickies with repost delay, embed support, pause and logs.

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

## Local acceptance · repost window

The [repost selector](../crates/modules/src/sticky.rs) checks the original
message, sticky, current channel and due window in one guild. The caller
must establish the message origin and schedule separately. Keep the
original window across retries and recheck pause state, cooldown and
channel access each time.

Keep the first `RepostCandidate` and call `eligible_for_retry` with
fresh evidence. The delivery key groups eligible triggers for the same
guild, channel, sticky and window. A later window or replacement sticky
needs a new selection even when both would be due. The caller still
verifies the original trigger and the schedule on every attempt.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Selection | Run `cargo test --locked -p tjarvis-modules sticky::`. Reject early or stale windows, echoes and unknown origins without reading a message body. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch sticky_repost`. The same window yields one observed key per guild across gateway sequences. Check the typed send capability and current target. |
| Delivery | The [window key](../implementation/04-rate-limit-idempotency-contract.md) groups eligible triggers for one sticky. The platform must enforce limits and atomically claim the key before delivery. |

No message is stored, sent or deleted here. The scheduler, editor, logs
and preview remain open. Confirm the commercial and alias settings before
integration. Any future removal requires separate permission and proof that
the target is the tracked bot-owned sticky.

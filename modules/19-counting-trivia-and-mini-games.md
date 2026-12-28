# Module 19 — Counting, Trivia & Mini-Games

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro packs/rewards**

## Purpose

Counting, trivia, 8-ball, dice, coin flip, RPS, scramble, last-to-post.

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

## Local acceptance · counting turns

The [turn check](../apps/bot/src/counting.rs) returns positions in one
ordered batch for a single guild, channel and session. A verified turn
can advance the batch once per message ID. A masked or rejected attempt
never reserves a position. The result contains no message bodies.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Session evidence | Run `cargo test --locked -p tjarvis-bot --lib counting::`. Require one current authorized session, both message intents and confirmed ordering. |
| Channel health | Call `counting_channel_health` for a routed message with its dispatch context and a current inventory. Recheck after role or channel changes. The diagnostic needs only message metadata. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch counting_turns`. Interleave guilds and channels, redactions, unrelated reactions and retries at new sequences. |
| Intake | Use the [original frame](../docs/gateway-normalization.md#message-content). Confirm content access and game acceptance separately for the exact turn. |

Only a complete, current inventory can establish a missing channel reference.
Refresh stale or unknown access before retrying. A confirmed denial
reports a missing permission. A visible channel still requires both
Guild Messages and Message Content intents. A ready result describes
those checks alone. Keep message access and turn acceptance separate.

The caller supplies order and acceptance. Matching optional shard and
sequence fields alone cannot establish continuity. Number parsing, session storage,
cross-batch replay handling, rewards and replies remain open. No state
or content is retained by this check.

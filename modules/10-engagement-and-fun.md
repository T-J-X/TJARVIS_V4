# Module 10 — Engagement & Fun

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro engagement depth**

## Purpose

Birthdays, economy base, store items, giveaways, achievements, starboard, XP and levels.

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

## Local acceptance · giveaway entry

The [candidate check](../apps/bot/src/giveaway.rs) considers a routed
reaction on one giveaway post. It requires current eligibility, an open
giveaway, a verified non-bot participant and explicit confirmation of no
prior entry. It also rejects the bot's own ID independently.

Supply the same nonsecret `gateway_epoch` in `GiveawayScope` and
`EntrantEvidence`. Change the label when the verified gateway stream
changes, even if the shard and sequence repeat. The caller must verify
the frame's origin and order independently. Never copy a session ID,
payload field or deduplication key into this label.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Before entry | Run `cargo test --locked -p tjarvis-bot --lib giveaway::`. Verify the exact reaction, user, intent, event order and continuity within the same shard session. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch giveaway_entry`. Refresh evidence after admission. Check foreign scope, expired grants, disabled plans, replays and reused sequences after a restart. |
| Concurrency | Identical positive evidence can pass twice. An actual entry needs a separate atomic check and reservation. |

The manifest omits `GUILD_MESSAGE_REACTIONS`. Participation rules,
retention, drawing, rewards, notifications and dashboard controls remain
open. This check never selects a winner or creates an entry.

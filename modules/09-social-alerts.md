# Module 09 — Social Alerts

## Launch status

**Launch**

## Pricing decision

**Pro; high-volume yearly/usage-aware**

## Purpose

Reddit, Twitch, X, YouTube, RSS, Instagram, TikTok, Bluesky, Kick, podcasts. Source-branded aliases.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Required**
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

## Local acceptance · feed boundaries

The [alias manager](../crates/webhooks/src/alias.rs) checks a supplied
guild, alias, module and target channel against the enabled configuration.
The test fixture separately pins a subscription and public provider
reference. Matching those values cannot authenticate the provider or
prove that the subscription is current.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Destination | Run `cargo test --locked -p tjarvis-webhooks --test social_alert_alias`. Recheck disabled, retargeted, duplicated and reassigned aliases. Keep feed URLs and tokens out of public references. |
| Trigger | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch social_triggers`. Even explicit plan settings cannot make a webhook update, scheduled event, timer or feed signal start an alert. |
| Delivery | A membership callback carries no provider authority. Verify provider linkage, current grants and [safe mentions](../architecture/10-webhook-alias-manager.md#allowed-mentions) before any delivery. |

These are synthetic tests only. The current intent declaration needs review.
Feed ingestion, provider authentication, idempotent delivery and dashboard
setup remain open.

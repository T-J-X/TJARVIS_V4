# Module 29 — Member Spotlight & Server Digest

## Launch status

**Launch**

## Pricing decision

**Pro**

## Purpose

Spotlight posts, opt-outs, nominations, digest newsletter, top messages and upcoming events.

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

## Local acceptance · digest selection

The [selector](../crates/modules/src/spotlight.rs) filters metadata
before a private preview or retry. Every item needs a single verified
subject, permission to use its source and permission to show it to
the selected audience. Each decision must cover the same guild, item,
purpose and evaluation instant.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Selection | Run `cargo test --locked -p tjarvis-modules spotlight::`. Omit ambiguous items, missing decisions, withdrawn consent and inaccessible sources. |
| Projection | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch digest_preview`. Verify that only eligible positions reach the synthetic projector. A join supplies no consent. A retry needs fresh checks. |
| Privacy | Keep positions private to this exact batch. Supply no names, links, mentions or content. Exclude unknown or multiple subjects until policy covers them. |

Give every preview and retry a distinct opaque `Evaluation.attempt_id`,
even when two attempts share a timestamp. Verify subject consent, source
visibility and audience visibility again for that attempt. Mixing a single
decision from another attempt excludes the item. The caller supplies the
ID and must prevent reuse. The selector keeps no replay history.

Consent scope, retention, summaries, dashboard integration and publication
remain open.

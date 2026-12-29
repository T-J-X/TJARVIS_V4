# Module 11 — Bot Personalizer & Leaderboard

## Launch status

**Launch**

## Pricing decision

**Pro/yearly; sensitive**

## Purpose

Custom prefix, bot personalizer token workflow, leaderboard vanity URL, join button. Tokens encrypted and never exposed.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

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

## Local acceptance · leaderboard link

The [binding check](../crates/modules/src/personalizer.rs) keeps the
original guild and leaderboard slug together across retries. The caller
must establish the guild independently. Supply only current metadata
matched by either unique key in the [schema](../implementation/high-risk-schemas/bot-personalizer-leaderboard-schema.md).
Include disabled records and count a row matching both keys once.

Set `VanityMatches.queried_guild_id` and `queried_slug` from the actual
lookup. A query for a different guild can return the same row through
the slug alone. A query for a different slug can match by guild alone.
Copying keys from that row hides the mismatch. Check the original pair
and the evaluation time independently on every retry.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Uniqueness | Run `cargo test --locked -p tjarvis-modules personalizer::`. Only a single enabled, exact pair qualifies. Reject incomplete or conflicting results, including a disabled duplicate. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch vanity_route`. A prior link must stop matching after reassignment. Command listings alone cannot register an interaction. |
| Privacy | No ranks, member profiles or credentials enter this check. The result describes only the current binding and grants no access. |

URL syntax, visibility, consent, aliases, credential isolation and HTTP
routing remain open. The specification and catalogue disagree on aliases
and pricing. This slice stores nothing, performs no lookup and publishes
no page.

## Local acceptance · Bot Identity preview

Run `cargo test --locked --offline -p tjarvis-bot --test bot_identity_preview`.
In this private simulation the guild owner previews **Acorn Scout** or
**Pebble Post**. Each sample displays **Bot · Preview**. The exercise
accepts only the two fixed fictional names and an exact synthetic alias
and channel match. A switch, stale read or conflicting decision clears
the old result before any replacement appears.

Confirm that the compiled module can be enabled while the separate paid
check withholds personalization. Verify that an owner loses the sample
after a hard denial. Keep the vanity lookup independent. No new customer
grant, delivery route, configuration, media or stored account is created.
See the [identity proposal](../docs/adr/2026-12-29-bot-identity.md) for
the decisions required before runtime work.

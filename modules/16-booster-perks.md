# Module 16 — Booster Perks

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Boost start/end automation, perk roles, exclusive access, thank-you DM, milestone rewards.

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

## Local acceptance · boost transitions

The [transition check](../crates/modules/src/boosters.rs) compares two
verified observations of one member in one guild. It reports a start or
end only when the state changes and member intent is confirmed. A badge,
role change, missing field or guild count cannot establish that transition.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Evidence | Run `cargo test --locked -p tjarvis-modules boosters::`. Reject mismatched guilds and members, conflicting evidence and stale snapshots. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch boost_transition`. A repeated pair returns the same evidence. After the caller advances the prior state, replay yields no second transition. |
| Role safety | Check current [capability and hierarchy](../implementation/22-permission-health-check-contract.md) before any future change. Removing a perk also requires proof that this module granted that role to this member in this guild. Preserve manual grants. |

### Check a perk role after a boost ends

`check_perk_removal` needs a verified end, one current role check and
one current grant. Resolve each for the exact guild, member and configured
role. The role must be assignable, below the bot and distinct from the
default role. The bot needs current permission to manage it.

Only the current assignment by Booster Perks qualifies. A historical
grant followed by a manual reassignment leaves the role alone. Withhold
the check if either source is incomplete. Duplicate, foreign, manual or
unknown grants stop the check. Refresh both sources after any change
and on every retry.

The fixture supplies direct observations and synthetic grant records.
The caller must verify ordering, freshness, source and entitlement. The
[catalogue](../crates/modules/src/lib.rs) and this brief disagree on
pricing and alias support. Neither label can grant access. Resolving those
decisions, durable ownership records, duplicate suppression, retention
and alerts remains open. This check stores nothing and changes no role.

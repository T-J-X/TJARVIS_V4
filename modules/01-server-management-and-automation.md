# Module 01 — Server Management & Automation

## Launch status

**Launch**

## Pricing decision

**Free core + Pro automation depth**

## Purpose

Automations, custom commands, reaction roles, invite tracker, counters, temporary channel references. Merge duplicated counters/temp voice ownership into Analytics/Voice where appropriate.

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

## Local acceptance · reaction role references

The [reference check](../crates/modules/src/management.rs) reports affected
positions in a list of channel and role pairs. It uses one complete,
current server snapshot. An ambiguous or foreign snapshot cannot produce
a clean result. Discard the positions after any configuration change.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Reference health | Run `cargo test --locked -p tjarvis-modules --lib management::`. Check missing channels, access, assignment restrictions, manage-roles capability and hierarchy. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch reaction_role_health`. Distinguish guild updates from message IDs. Check conflicting rows in either order and refresh after channel or role drift. |
| Freshness | The platform must bind the current sync to the exact configuration and recheck access before publishing or acting. A clean diagnostic grants no permission. |

No configuration is stored. The check does not register a reaction route,
read a message, process a reaction or assign a role.

### Refresh after a configuration change

An old check can point to the wrong choice after a list is reordered.
Before requesting a refresh, capture the guild, active runtime version
and complete ordered list of pairs. Use a fresh, opaque attempt ID for
every request, including a retry at the same version.

Keep that original context with the returned snapshot. Call
`recheck_reaction_roles` with the independently selected current review
and all responses for the attempt. Exactly one matching, complete read
can yield diagnostics. A missing, competing or mismatched response
returns `Unverified`. Never relabel an old response or reuse its indices.

The caller must verify access, freshness and the active version before
using a result. Run the two commands above to check changed references,
overlapping requests, role hierarchy and matching version numbers in
different guilds.

### Check one member choice

Compare a confirmed selection with the current panel, message, opaque
emoji key and role. The platform resolves the authenticated member,
permission to select, module entitlement and active version independently.
The member cannot name a different role. Refresh the whole ordered
reference check, including channel access and role hierarchy.

1. Run `cargo test --locked --offline -p tjarvis-modules --test reaction_choice`
   for [matching choices](../crates/modules/tests/reaction_choice.rs).
   Change the post, user, role or review attempt. Missing or conflicting
   confirmations must also fail.
2. Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch reaction_member_choice::`
   for the [compiled check](../apps/bot/tests/fixtures/reaction_member_choice.rs).
   Remove the grant, use a stale review or substitute an untyped role
   permission. Each must withhold the match.

This private comparison consumes supplied evidence. It cannot receive
reactions, choose a mode, prevent replay or authorize a role change.
The gateway subscriptions stay unchanged.

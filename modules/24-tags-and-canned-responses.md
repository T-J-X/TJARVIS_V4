# Module 24 — Tags & Canned Responses

## Launch status

**Launch**

## Pricing decision

**Limited free, Pro tags**

## Purpose

Tags, aliases, embeds, role restrictions, usage stats, variables, categories.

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

## Local acceptance · tag resolution

The [metadata check](../crates/modules/src/tags.rs) compares a pre-parsed
key against one current binding for the authenticated user, guild, channel
and message. The lookup runs only after authorization, role and content
checks pass. A result lets the caller compare one pinned reference.

Use `TagMatch::recheck` on retry. Keep the original invocation and
reauthenticate its user. The match retains only the guild, tag and revision.
If a refreshed grant now points to another tag or an edited revision,
stop before looking up the binding. A new invocation needs its own
access check and lookup.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Access | Run `cargo test --locked -p tjarvis-modules --lib tags::`. Check time, identity and invocation before lookup. Refuse conflicting, deleted or stale metadata. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch tag_resolution`. Remove one server's tag while the same key remains live elsewhere. Check reassignment, edits, revoked roles and missing content separately. |
| Delivery | Resolve the trigger, content intent, alias rules and fallback before intake. Test mention suppression in substituted variables before sending. |

The check never retrieves templates, follows aliases, counts usage or
renders a response. Storage, retention and delivery remain open.

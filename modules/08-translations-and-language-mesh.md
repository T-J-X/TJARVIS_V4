# Module 08 — Translations & Language Mesh

## Launch status

**Launch flagship**

## Pricing decision

**Yearly/usage-aware Pro; founder included**

## Purpose

Single routes, mesh graph, LibreTranslate, webhook-native mode, reply/reaction/edit/delete mirroring, loop guard, pagination, previews.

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

## Local acceptance · automatic mesh destinations

The [mesh planner](../crates/modules/src/translations.rs) selects destination
channels and languages for a new message using metadata alone. The source
and every node must belong to one selected guild and mesh. A disabled
source, duplicate channel or unconfirmed message content intent stops the
plan. No body is requested or retained.

Build one mapping snapshot from the guild's complete, current rows. A
confirmed empty snapshot is different from an unavailable one. Replace
the snapshot after changes and withhold it if incomplete or stale. Each
lookup checks the incoming message, its destinations and the mesh nodes.
Mapped copies from any route or mesh cannot become new originals.
Already mapped destinations in the selected mesh drop out of a retry.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | What to verify |
| --- | --- |
| Planning | Run `cargo test --locked -p tjarvis-modules translations::` for snapshot reuse, language and node checks, contradictory mappings and echo suppression. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch mesh_create`. The mock callback checks separate module grants, origin, guild, partial replay, reverse traffic and update/delete exclusion. |
| Limits | The caller must verify source identity, available languages, fresh data, current entitlements and exact webhook scope. A candidate grants no access, reserves no quota and makes no provider call. |

When no destination is selected, check the intent, source node, current
mapping snapshot and prior copies. Never treat missing mappings as empty.
[Loop reservation, metering and throttles](../implementation/flagship-schemas/translations-schema.md)
still precede real delivery. A mesh-only delivery needs an agreed route ID
for the retry key. Manual translation, editing, deletion, reactions,
retention jobs, the visual builder and full module acceptance remain open.

### Recorded copy selection

For an automatic edit or deletion, select only existing copies of the
exact original in the chosen guild and mesh. Use the full, current
[message mappings](../implementation/flagship-schemas/translations-schema.md)
across all meshes and routes. A copy can never become an original.
Discard the whole selection if a selected destination also acts as an
original. A new destination cannot receive a historical edit by default.

| Check | Evidence |
| --- | --- |
| Copy addresses | Run `cargo test --locked -p tjarvis-modules --lib translations::mapped_changes::`. Verify exact source and target message IDs, channel bindings, per-mesh selection, intent and conflicting chains. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch copy_selection`. Exercise creation alongside edits and deletions, echoes, missing grants, foreign guilds, removed routes and unrelated events. |

Only an address and change kind are selected. The caller must establish
origin, current access, retention, node eligibility, webhook ownership and
snapshot completeness before use. No message body is used, no quota is
reserved and no copy is created, edited or deleted.

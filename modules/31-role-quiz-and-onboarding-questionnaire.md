# Module 31 — Role Quiz & Onboarding Questionnaire

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Branching quiz tree, role/channel routing, progress tracking, retake/lock controls.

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

## Local acceptance · quiz completion

The [completion check](../crates/modules/src/quiz.rs) requires a current
verdict for the authenticated participant's exact quiz version, attempt,
question, interaction and role. The caller verifies the signed interaction
and branch before providing evidence. A zero version represents missing
evidence in this check.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Final answer | Run `cargo test --locked -p tjarvis-modules --lib quiz::`. Require matching evidence at one instant, an open final step and an assignable role strictly below the bot. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch quiz_completion`. Check the role capability, a different participant and an already claimed interaction at a new sequence. |
| Replay | Recheck authorization and atomically claim the interaction with the matching progress transition before any role change. The sequential fixture supplies claim history. |

No answer text is retained and no role is assigned. Retake policy, answer
visibility, durable progress, role delivery and audit retention remain open.

# Module 34 — Collaborative Story

## Launch status

**Launch**

## Pricing decision

**Pro/lifetime eligible**

## Purpose

Community story, chapters, validation, voting gates, export, narrator alias.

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

## Local acceptance · story participation

The [participation check](../crates/modules/src/story.rs) returns a count
for one complete batch of reaction additions on a visible, approved
contribution with voting open. A participant counts once. One ambiguous
or unverified row makes the entire result unavailable.

For a private chapter preview, verify inspection access first. Give
`preview_chapter_participation` the independently confirmed set of
current contributions in one chapter and channel, plus complete voting
snapshots for the same observation window. Count a person who reacted to
several posts once. Withhold the result on a missing post, a competing
revision or a stale decision, even on replay. A complete, nonempty set
of posts with no additions can report zero.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Chapter | Run `cargo test --locked -p tjarvis-modules --lib story::`. Bind each current decision to the guild, story, chapter, channel, message, revision, participant and reaction. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch story_vote`. Check creation and reaction routes independently. Cover replay, overlapping voters, missing intent, a changed revision and a foreign chapter. |
| Validation | Independently verify the reaction reference, eligibility and complete input. Change the pinned revision after edits. Gateway routing alone establishes none of these. |

No text, notes, choices or voter list leave this calculation. Removals,
scoring, chapter advancement, retention, narration and export remain open.

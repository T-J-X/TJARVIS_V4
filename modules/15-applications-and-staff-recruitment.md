# Module 15 — Applications & Staff Recruitment

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Form builder, review workflow, accept/deny/waitlist/request info, DM decisions, role grant.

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

## Local acceptance · private review

The [destination check](../crates/modules/src/applications.rs) handles the
first review post for a pending submission to a live form. It compares the
trusted guild, form, submission and applicant with the original interaction.
It accepts only the original review channel with current evidence of privacy
and posting capability. It never takes answers or reviewer notes as input.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Destination | Run `cargo test --locked -p tjarvis-modules applications::`. Lost privacy, a channel change or an ineligible state must block selection. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch application_review`. Changing the gateway sequence cannot reopen a claimed interaction. A new interaction cannot create a second initial post for the same submission. |
| Confidentiality | Withhold the post if the original binding or a current check is missing. A private channel alone cannot establish reviewer authority. Keep record identifiers and keys out of logs. |

The [schema](../implementation/high-risk-schemas/applications-staff-recruitment-schema.md)
keeps the review channel on the mutable form. A retry cannot recover the
original binding by rereading that form. The platform must authenticate
intake and preserve the binding. The key makes no reservation and two
different interactions for one submission have different keys.

After rechecking the destination, call `initial_review_unclaimed` with
one current observation. Check the [global interaction key](../implementation/25-discord-command-versioning-contract.md)
and the first post for this guild and submission independently. A changed
interaction or review channel cannot clear a prior submission claim.
Withhold the post if either check is missing, stale or uncertain.
The local fixture records outcomes in memory. A real sender would need
to protect both claims atomically.

This slice stores and sends nothing. Reviewer access, retention, durable
duplicate suppression, role checks, decisions, notifications and the form
editor remain open. The specification and catalogue disagree on pricing.
Neither grants access.

### Check a draft layout

Before intake, a private editor can check the structure of one current
[draft form](../implementation/high-risk-schemas/applications-staff-recruitment-schema.md).
The [layout check](../crates/modules/src/applications/draft.rs) returns
each stored position, question type and required flag in position order.
It never reads labels, choices, answers or reviewer notes.

The caller must first authorize access and supply a complete snapshot
for the selected guild and form. Resolve each field through its own
parent form. Reject conflicting IDs or positions, unknown types and
mixed, missing or stale evidence. A complete draft without questions
has an empty layout. An unavailable read has no layout.

Run both checks from the root.

```sh
cargo test --locked --offline -p tjarvis-modules --lib applications::draft::
cargo test --locked --offline -p tjarvis-modules --test application_draft
```

The [guild switch test](../crates/modules/tests/application_draft.rs)
uses equal local identifiers in separate synthetic fixtures. It cannot
establish actor identity, data freshness or access to a real form.
The dashboard editor, [Discord preview](../implementation/27-dashboard-frontend-contract.md#preview-rules)
and publication remain pending.

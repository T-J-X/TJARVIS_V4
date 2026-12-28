# Module 18 — Confession & Anonymous Inbox

## Launch status

**Launch**

## Pricing decision

**Pro; sensitive**

## Purpose

Anonymous submissions, optional mod review, report flow, reveal identity with strict audit.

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

## Local acceptance · private report match

The [report check](../crates/modules/src/inbox.rs) confirms a single
report for an independently authorized reviewer. It compares opaque
references to the selected guild, submission and report. Neither message
content nor submitter identity is an input. Keep the match private and
discard it after this evaluation. It cannot authorize later access.

Pass the trusted evaluation instant to `ReportMatch::matches` along
with the original target. A different instant fails even when the same
report still exists. Equal clock readings cannot distinguish attempts.
Always recheck the reviewer and fetch fresh metadata on retry, in that
order. A rejected decision makes no private lookup.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Before lookup | Run `cargo test --locked -p tjarvis-modules inbox::`. Check a unique, current decision for the authenticated reviewer and exact report before querying any metadata. |
| Isolation | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch inbox_review`. Check cross-guild replay, reviewer substitution and zero lookups on denial. Module view and message routing alone grant no review access. |
| Disclosure | Keep [identity reveal](../architecture/13-security-audit-privacy.md#confession-identity-reveal) unavailable. It requires separate high permission, confirmation and an audit entry. |

The platform must supply authenticated identity, a current module grant,
trusted evaluation time and complete evidence. Review policy, retention,
submission storage and dashboard integration remain open.

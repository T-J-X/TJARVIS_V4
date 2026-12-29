# Module 28 — Trust & Watchlist System

## Launch status

**Launch**

## Pricing decision

**Pro+/yearly; sensitive**

## Purpose

Trust score, soft watchlist, passive alerts, scam link detection. Strong privacy guardrails.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Optional**
- Alias support: **No**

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

## Local acceptance · restricted watchlist check

The [passive check](../crates/modules/src/watchlist.rs) evaluates a member
update for one authenticated viewer. The platform must independently confirm
an authorised watchlist role for that viewer in the same guild. An active
subscription, founder label or ordinary module access cannot supply this
evidence. Missing or stale authority stops the lookup. The test caller
also withholds evaluation unless the [central flag](../implementation/19-feature-flag-contract.md)
`trust_watchlist.enabled` is confirmed on.

On retry, verify both the member update and the viewer's role for the
independently chosen evaluation instant. `MemberUpdate.as_of` records the
time covered by this validation. Keep the original event time separate.
Two observations that agree with each other can still be stale. Refreshing
only one side cannot authorize a private lookup.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Private evaluation | Run `cargo test --locked -p tjarvis-modules watchlist::`. The current role and entry must be valid for the same evaluation time. Require a unique active record with a known future expiry. |
| Retry | Run `cargo test --locked --offline -p tjarvis-modules --test watchlist_retry`. A counted lookup returns no records. Only the initial and fully refreshed attempts reach it. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch private_watchlist`. Replay a member update after revocation and use the same subject in two guilds. The callback must acknowledge a match and a miss identically. |
| Confidentiality | A match is sensitive. Keep it out of public responses, logs and metrics. No reasons, trust signals or scores enter this check. It stores and sends nothing. |

### Ambiguous private lookups

The [schema](../implementation/high-risk-schemas/trust-watchlist-schema.md)
allows multiple entries per guild and member. The check asks for candidates
only after verifying the update and reviewer evidence. A second candidate
stops evaluation, even if both entries agree or only one appears active.
The check chooses no winner by order or status. An unknown expiry still
withholds the match.

The caller must supply complete evidence for the exact lookup. An `Option`
works when the source has already established uniqueness. Return no candidates
if the lookup failed or completeness is uncertain. The check cannot detect
omitted entries. Role resolution, retention, audit routing and human review
remain open. This check cannot authorise enforcement or score a member.

Run `cargo test --locked --offline -p tjarvis-modules --test watchlist_candidates`.
The [retry test](../crates/modules/tests/watchlist_candidates.rs)
checks that a stale reviewer causes no lookup. After an authority refresh,
the second candidate still stops the read, in either order.

# Module 06 — Utilities

## Launch status

**Launch**

## Pricing decision

**Free core, Pro limits**

## Purpose

Polls, embeds, search command, general-purpose utilities. Avoid duplicate counters/temp channel ownership.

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

## Local acceptance · poll preview

The [poll preview](../crates/modules/src/utilities.rs) matches aggregate
counts to one independently selected guild, channel, poll message and
instant. It preserves answer order and reports tied leaders by position.
The total counts selections. It cannot establish how many people voted.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Counts | Run `cargo test --locked -p tjarvis-modules --lib utilities::`. Check ties, zeros, arbitrary row order, duplicate or missing rows and overflow. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch poll_preview`. Keep replayed help interactions and poll votes outside the message subscription. Check foreign, stale and reordered snapshots. |
| Visibility | The caller must verify current access and source completeness before supplying aggregates. A matching timestamp cannot establish authority. |

No voter identities, question text or ballots enter the calculation.
Commands, live ingestion, persistence and publication remain open.

### Share of selections

`PollPreview::summary_for` returns one entry per answer in the original
order. Recheck the exact guild, channel, message, answer list and read
time before displaying it. Discard the summary after a refresh. The
caller must independently confirm current access and a complete read.

Use the exact counts to identify a sole leader or tied leaders. Percentages
show each answer’s share of all selections. A poll with no selections has
no shares or leaders. The display marks rounded values with `≈` and uses
`<0.01%` or `>99.99%` near the limits. Shares can round to the same
percentage without tying, and the displayed total can differ from 100%.

The two commands above exercise zero counts, ties, rounding, large totals
and reordered or stale answer lists. These private summaries cannot
identify voters, determine a final winner or authorize publication.

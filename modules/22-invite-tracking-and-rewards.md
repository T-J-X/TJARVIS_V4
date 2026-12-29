# Module 22 — Invite Tracking & Rewards

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Invite tracking, fake invite detection, retention windows, role/economy rewards, leaderboard.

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

## Local acceptance · invite usage

The [snapshot comparison](../crates/modules/src/invites.rs) identifies
one code whose usage increased by one while all other counts held steady.
The caller must confirm one join between complete reads in the same guild.
Supply the trusted `MemberJoin.joined_at` separately from each
`InviteSnapshot.as_of`. Use when the snapshot was observed, even when
reading from a cache. The first observation must precede the join and
the second must follow it. Ties, reversed observations and a join outside
the interval yield no candidate. Withhold evidence if the clocks cannot
be compared or another join could have occurred.
Both reads must contain the same unique codes with unchanged, known inviters.
A missing or contradictory row leaves the join unmatched.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Comparison | Run `cargo test --locked -p tjarvis-modules invites::`. Check row order, simultaneous changes, duplicate codes, invalid counts and foreign guilds. |
| Adjacent intervals | Run `cargo test --locked --offline -p tjarvis-modules --test invite_windows`. Two intervals share one observation. A join exactly at that observation cannot select either invite. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch invite_delta`. The test callback requires confirmed member intent and skips removals. Replaying a join must yield the same evidence. |
| Privacy | No joining member ID is needed. Keep the candidate, including code and inviter, out of logs and public responses. The comparison stores nothing. |

This slice cannot establish attribution confidence, issue credit or grant
rewards. The [reward workflow](../implementation/high-risk-schemas/invite-tracking-rewards-schema.md)
still requires retention, early departure handling, fraud checks,
verification where enabled and role hierarchy checks. Sync, duplicate
suppression, previews and delivery remain open. Resolve the conflicting
commercial and alias declarations before integration.

### Compare a departure with the recorded deadline

The [timing check](../crates/modules/src/invites/retention.rs) answers
one question for a confirmed membership. Did that member leave before
the retention deadline on the selected attribution? A departure exactly
at the deadline returns false. The comparison uses the original departure
time even when reviewed later.

Require a single current record and one independently confirmed departure
for the same guild, member and join instant. Missing or conflicting records,
an absent deadline, a stale read or a different membership yield no result.
The caller must verify the link to the original join. The proposed schema
has no join or departure timestamps on the attribution, and an invite usage
change cannot prove this link.

```sh
cargo test --locked --offline -p tjarvis-modules --lib invites::retention::
cargo test --locked --offline -p tjarvis-modules --test invite_departure
```

The [external tests](../crates/modules/tests/invite_departure.rs)
cover guild and repeat-join isolation as well as the exact deadline.
Keep all inputs private. The comparison records nothing and does not
choose a duration, issue or reverse credit, or process a live departure.

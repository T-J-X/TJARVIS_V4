# Module 32 — Cross-Server Alliance Tools

## Launch status

**Launch**

## Pricing decision

**Pro+/yearly; sensitive**

## Purpose

Ban sync, announcement relay, cross-server leaderboards, partner embeds, alliance graph.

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

## Local acceptance · relay consent

The [consent check](../crates/modules/src/alliance.rs) evaluates a pinned
alliance and two different guilds. Each must have a current active
membership, verified admission, owner or administrator activation,
consent for this peer and explicit relay opt-in. An emergency stop or an
unknown switch at either guild or the alliance blocks both directions.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Consent | Run `cargo test --locked -p tjarvis-modules alliance::`. Substituted peers, missing evidence and stale snapshots must fail. Recheck each attempt. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch relay_consent`. The test checks both worker plans and the [feature flag](../implementation/19-feature-flag-contract.md) for each guild. Only the source receives the fixture event. |
| Confidentiality | No message body, join code, admission hash or cross-guild disclosure enters this check. A positive result cannot authorise delivery. |

### Recheck the global emergency stop

The platform must separately confirm that the [global stop](../implementation/14-incident-response-runbook.md#emergency-disable-switches)
`cross_server_alliance.disable_global` is clear for this attempt. A missing,
unknown, active or out-of-date switch result withholds consent in both
directions, even with two eligible guilds. A current clear result leaves
every alliance and membership check in place.

Callers of `relay_consent` must now pass the resolved global stop as
the third argument, immediately after the evaluation time. Pass `None`
when it cannot be verified. No default clearance is supplied.

The compiled routing test keeps both plans active across a retry. Only
the source gets the event. The fixture also checks the target against the
[worker version range](../docs/compiled-gateway.md#worker-version-range)
before considering consent. This cannot prove plan authenticity or freshness.

The caller must supply current switch evidence and a trusted evaluation
time on every attempt. The check cannot resolve the switch, detect reuse
of a trusted timestamp or authorise a relay.

Run `cargo test --locked --offline -p tjarvis-modules --test relay_stops`.
The [two-direction checks](../crates/modules/tests/relay_stops.rs)
hold the global result clear and withdraw other prerequisites. Every
local stop and each party's consent still apply independently.

Actual admission and permission checks, relay provenance, audit, limits
and idempotent delivery remain open under the [abuse controls](../implementation/module-contracts/cross-server-alliance-abuse-controls.md).
The [schema](../implementation/high-risk-schemas/cross-server-alliance-schema.md)
and abuse controls describe ban defaults differently. Clarify those defaults
and the catalogue's commercial and alias declarations before integration.
This slice stores nothing and implements no relay or ban action.

# Module 21 — Voice Features

## Launch status

**Launch**

## Pricing decision

**Pro**

## Purpose

Temporary voice, owner controls, voice XP, voice logs, sessions, leaderboard.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Not primary**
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

## Local acceptance · voice observations

The [observer](../apps/bot/src/voice.rs) compares a routed
`VOICE_STATE_UPDATE` with independently verified state for one member.
It returns only a join, move or leave. Unknown prior state, stale sync or
an absent channel cannot establish a change. Only an explicit null channel
can end a known connection. Decode [original frames](../docs/gateway-normalization.md)
before inspecting the channel or session.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Observations | Run `cargo test --locked -p tjarvis-bot --lib voice::`. Supply current intent, matching guild, member, shard and voice session, plus verified ordering within the gateway session. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch voice_observation`. Replay a departure after a rejoin. Verify that a second guild needs its own evidence. |
| Cleanup | A departure proves neither room ownership nor vacancy. Require both checks, current channel permissions and idempotent delivery before any cleanup. |

### Recheck a temporary room

After an explicit departure, `temporary_room_health` checks one current
observation of the previous room. The caller must confirm ownership by
this module and an empty room. Match the guild, member, voice session,
shard, gateway epoch and departure sequence. Use a new nonsecret epoch
label whenever continuity is lost. Matching sequence numbers alone
cannot identify a stream.

An unverified, occupied or ambiguous room yields no report. A mismatched
observation time requires a fresh sync. Check access to this room and
its effective `discord.channels.manage` capability, including overrides.
`Ready` only describes the room at evaluation time. Recheck vacancy and
authority before any future cleanup and claim the operation atomically.
This diagnostic takes no action.

The caller must refresh evidence after each accepted change and withhold
it across unknown gaps. Live session tracking, retention, XP, dashboard
controls and all Discord operations remain open.

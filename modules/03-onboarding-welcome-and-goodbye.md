# Module 03 — Onboarding, Welcome & Goodbye

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro Welcome Studio**

## Purpose

Welcome cards, goodbye messages, role assignment, onboarding orientation, welcome previews.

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

## Local acceptance · welcome role health

The [welcome role diagnostic](../apps/bot/src/onboarding.rs) checks one
configured role against the current guild's dispatch context and synced
role list. It returns a [health state](../implementation/20-module-health-check-contract.md).
It never assigns a role or sends a message.

| Result | What to check |
| --- | --- |
| `broken_reference` | Check the guild and selected role. The default role and missing or duplicate matches cannot be used. |
| `sync_required` | Refresh the role list and both positions. Supply only current roles eligible for manual assignment. |
| `intent_required` | Confirm the member intent is available for this bot. |
| `missing_permission` | Verify that the platform resolved the typed role management capability for this guild. |
| `role_hierarchy_failed` | Select a role strictly below the bot's highest role. Recheck after role changes. |
| `ready` | The role diagnostic passed. Caller authority, safe role eligibility and module access still require independent checks. |

For [acceptance](../implementation/15-module-acceptance-checklist.md), run
`cargo test --locked -p tjarvis-bot --lib onboarding::` and
`cargo test --locked -p tjarvis-bot --test catalogue_dispatch welcome_role`.
The synthetic join test reuses member and role IDs across two guilds and
checks that evidence stays with its own guild. Removal and role feedback
cannot trigger a welcome through that callback.

The first check and the delayed retry both require a concrete guild and
role. Select one synced role. A mention, wildcard, comma-separated list
or the default role yields `broken_reference` at the initial check and
fails retry qualification even when a matching role row looks safe.
Refresh the selection and confirm the role is still eligible before retrying.

No state is stored. The platform still needs to exclude managed and unsafe
roles, verify fresh permissions and membership at execution time, and
coordinate delayed retries. Delivery, role assignment, the visual editor,
Studio access decisions and full module acceptance remain open.

### Welcome and goodbye channels

The [destination check](../apps/bot/src/onboarding/messages.rs) selects
welcome channels on a member join and goodbye channels on departure.
It returns the original setting positions and
[health states](../implementation/20-module-health-check-contract.md).
No matching targets yields an empty list. Foreign scope or unrelated
frames withhold the whole report. Discard positions when settings change.

Each channel needs one current, accessible reference in the selected
guild and the typed send capability after channel overwrites. A global
grant alone is insufficient. The same channel can serve both events.
Repeated targets for one event or duplicate observations cannot prove
which destination is current.

| Acceptance check | Command |
| --- | --- |
| Channel, intent and delayed role checks | `cargo test --locked -p tjarvis-bot --lib onboarding::` |
| Compiled routes and synthetic tenant isolation | `cargo test --locked -p tjarvis-bot --test catalogue_dispatch message_destinations::` |

The caller still supplies complete synced data, current authority and
trusted evaluation time. A healthy channel grants no delivery rights.
Message drafts, webhook resolution, rate limiting and audit remain open.
The diagnostic never queues a message, stores a member or assigns a role.

### Recheck a goodbye after a departure

After routing and independent access checks, [verify the departure](../apps/bot/src/onboarding/departure.rs)
against the original guild, member, membership interval and exact
removal frame. The trusted stream identifier must change whenever
gateway continuity is lost. A removal event alone cannot establish
when the member joined or whether they have returned.

Check for a ready goodbye channel before looking up membership. Refresh
the latest departure for this member in this guild. A rejoin, later
departure, uncertain history or competing observation withholds the
report. The caller must independently establish continuous absence.

- Run `cargo test --locked --offline -p tjarvis-bot --lib onboarding::departure::`
  for frame identity, membership refresh and unavailable channels.
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch goodbye_departure::`
  for [raw removal through the compiled dispatcher](../apps/bot/tests/fixtures/goodbye_departure.rs).

The result describes channel health only. The check cannot store a
member, reserve a retry or send a goodbye.

### Check a member join

After routing a [decoded member event](../docs/gateway-normalization.md#nested-user-and-author-ids),
use the [join diagnostic](../apps/bot/src/onboarding/join.rs) to check
that exactly one verified, current join matches the event, guild and
member. Verify the join instant independently. Do not infer it from a
gateway sequence or member ID. A later join by the same member is a
different occasion.

Verify the exact join and current role selection on every call. A
single stale record can still contain the same member ID and a role
that appears in the synced list. The check compares the nested user
ID, event type, operation and guild with the supplied evidence. Shard
and sequence must match the dispatch context. Either field can be
absent when both the event and the context omit it.
Missing, ambiguous, foreign or future join evidence yields no report.
An exact match returns the existing role health result, including any
role or permission failure.

| Check | Command |
| --- | --- |
| Member and frame identity | `cargo test --locked --offline -p tjarvis-bot --lib onboarding::join::` |
| Compiled routes and reused IDs across guilds | `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch welcome_join::` |

These checks cannot establish membership, authenticate the caller,
reserve an assignment or grant a role. Recheck the current join and
all permissions independently before acting.

### Delayed welcome roles

A delayed welcome role belongs to one verified join. Pin the original
guild, member, join instant and role. A gateway sequence or a member ID
alone cannot distinguish two joins. Supply no observation after a
departure, a gap in membership evidence or an incomplete read.

| Check | Evidence |
| --- | --- |
| Retry eligibility | Run `cargo test --locked -p tjarvis-bot --lib onboarding::retry::`. A rejoin, changed role, uncertain prior result, held role or stale observation stops the old attempt. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch welcome_check`. Verify the original join against an independent identity, then recheck the current plan, assignment approval, role health and guild. |

The caller supplies one fresh observation and verifies continuous
membership. A positive result only identifies a candidate. Scheduling,
cancellation, [atomic replay protection and rate limits](../implementation/04-rate-limit-idempotency-contract.md)
remain separate requirements. No retry is queued or executed here.

### Preview a welcome or goodbye

In the [local dashboard](../README.md#run-locally), choose **Acme Operations**
and inspect **Onboarding, Welcome, and Goodbye**. Toggle **Include a first step**
to see the greeting with or without an invitation to introduce yourself.
Choose **Goodbye** to see the departure message. The optional first step
and the example role appear only with **Welcome**.

The module remains disabled. Nothing is sent to the sample channel and
no role is assigned. The [preview](../apps/dashboard/app/components/welcome-preview.tsx)
receives only two display labels. A missing or ambiguous sample target
withholds both messages. Switching to **Creator Hub** clears the choices
and shows no example.

From `apps/dashboard`, run `node --test tests/welcome-example.test.cjs`
for fixture and target checks. The [browser suite](../implementation/28-codex-workspace-setup.md#reproduce-checks)
checks keyboard and touch controls, state reset and isolation of initial
and streamed responses. A saved template, delivery controls and live
member or role lookups remain outside the preview.

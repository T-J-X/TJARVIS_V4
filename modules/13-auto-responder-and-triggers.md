# Module 13 — Auto-Responder & Triggers

## Launch status

**Launch**

## Pricing decision

**Limited free, Pro advanced**

## Purpose

Keyword/pattern triggers, response types, cooldowns, variables, groups, regex as advanced.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Optional**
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

## When automatic replies are unavailable

Open `/server/guild-1111/modules/auto-responder-and-triggers` in the
local dashboard. The disabled example shows how a missing Message
Content Intent blocks automatic keyword and pattern checks in
`#general`. Ask the operator to check the intent first. The example
cannot inspect a server, enable triggers or confirm slash command support.

This [health example](../apps/dashboard/app/lib/responder-example.ts)
uses a fixed synthetic response and the same response checks as
`getHealth`. Its timestamp identifies the fixture. It cannot establish
freshness. A real health entry, ambiguous target, foreign guild or
conflicting result hides the example. No message text is used.

From `apps/dashboard`, run `node --test tests/responder-example.test.cjs`
for the mocked client. With Playwright Chromium and a local production
build running, use `pnpm run test:guild-scope http://127.0.0.1:3000`
to check the disabled card, server switch, HTML and component stream.
Live health checks and configuration still require the
[intent fallback](../implementation/high-risk-schemas/auto-responder-triggers-schema.md#intent-fallback)
and the [health contract](../implementation/20-module-health-check-contract.md).

## Local acceptance · grouped literal triggers

The [literal matcher](../crates/modules/src/auto_responder.rs) compares an
eligible message with a single enabled rule in a resolved group. It supports
exact, contains, starts-with and ends-with comparisons on the supplied
strings, preserving capitalization and whitespace. It reads at most once,
stores nothing and returns only an outcome.

For an automatic trigger, verify the guild, module, group and rule. Confirm
the event is a complete create or edit from a verified human source.
Unconfirmed message content intent produces `intent_required` for eligible
rules. Never substitute a prior body for a partial edit.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Matching | Run `cargo test --locked -p tjarvis-modules auto_responder::`. Invalid bindings, empty patterns, regex and unsupported response types must skip the body reader. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch auto_responder`. Check both message events, excluded routes, disabled groups, unknown origin, partial edits and missing intent. |
| Safety | `match_literal` accepts text, embed, reaction and tag responses with nonnegative durations. It rejects DM and delete rules before reading any content. |

The caller must resolve access, conditions and origin independently. This
slice excludes ungrouped rules, bot and webhook responses, regex execution,
slash fallback, storage and delivery. [Timeout protection and atomic cooldown reservation](../implementation/high-risk-schemas/auto-responder-triggers-schema.md),
idempotency, the editor and full module acceptance remain open.

### DM and delete cooldowns

For a grouped literal rule that would send a direct message or delete
a message, use `match_with_cooldown` before reading content. Supply one
trusted summary of applicable fires at the evaluation instant. An explicit
absence of prior fires differs from missing evidence. If a prior fire
exists, the entire positive configured duration must have elapsed.

| Check | Evidence |
| --- | --- |
| Cooldown evidence | Run `cargo test --locked -p tjarvis-modules --lib auto_responder::cooldown::`. A conflicting or stale observation, wildcard identity, changed action, future timestamp or unelapsed interval stops before content access. |
| Public entry points | Run `cargo test --locked --offline -p tjarvis-modules --test responder_paths`. A plain retry cannot read the same edit for a DM or deletion, even after the interval expires. A permitted tag still uses the plain matcher. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch trigger_check`. Check guild and grant isolation, intent, one eligible body read and an incomplete edit. A delete response does not subscribe to message deletions. |

Every DM or delete check must pass through `match_with_cooldown`.
The caller determines which prior fires apply and must enforce current
authorization, conditions, atomic cooldown reservation, rate limits and
deduplication before delivery. These checks never send or delete a message.

### Restrict a literal rule to one channel

The [channel matcher](../crates/modules/src/auto_responder/channel.rs)
checks an explicit channel condition before reading content. Supply
one independently resolved current scope for this guild, group and
rule with its complete list of ignored channels. Pass no scope on an
incomplete read. A missing, foreign, malformed or ambiguous binding
stops the check. An ignored channel cannot match even when it is
the configured target.

An eligible create or update still needs confirmed Message Content
Intent, a supported response and the existing literal checks.
`match_in_channel` rejects DM and delete rules. For those actions,
use `match_in_channel_with_cooldown`. It checks the source channel first,
then passes the same rule and event to `match_with_cooldown`. Resolve
both the scope and applicable fire history again on each retry. Supply
an empty slice for either incomplete lookup. A missing or duplicate
result stops the check before any content is read.

The channel condition alone cannot determine whether the cooldown
applies per user or per channel. The caller must resolve that history.
Direct calls to `match_literal` and `match_with_cooldown` still require
independent checks of all channel conditions.

| Check | Command |
| --- | --- |
| Exact scope and ignored channels | `cargo test --locked --offline -p tjarvis-modules --lib auto_responder::channel::` |
| Channel exclusions, exact cooldown expiry and stale retries for both actions | `cargo test --locked --offline -p tjarvis-modules --test responder_channel_cooldown` |
| Grant removal, reused IDs and deferred content access | `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch responder_channel::` |

The caller verifies the rule, current channel configuration, member
conditions and permission to read. No message body is retained and
no response is sent. The matcher grants no access or cooldown exemption.

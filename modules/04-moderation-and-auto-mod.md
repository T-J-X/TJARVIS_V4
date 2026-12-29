# Module 04 — Moderation & Auto-Mod

## Launch status

**Launch flagship**

## Pricing decision

**Basic free, Pro advanced automod**

## Purpose

Manual mod actions, automated rules, filters, infractions, escalation windows. Reliability and safety over flash.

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

## Local acceptance · ban case checks

The [offline check](../crates/modules/src/moderation.rs) takes an existing
case, a trusted guild and the platform's current ban decision for the same
target. It rejects a mismatched guild or user, ambiguous identifiers,
missing permission and unknown, equal or higher roles. A general moderation
capability cannot satisfy the ban check.

For a matching decision and a lower role, the result identifies the
[case retry key](../implementation/04-rate-limit-idempotency-contract.md)
and the required [audit event](../implementation/21-audit-event-taxonomy.md#moderation).
Reuse the case ID on retries. Keep the resulting key private because it
contains a user identifier.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Permission and scope | Run `cargo test --locked -p tjarvis-modules moderation::` for the permission and hierarchy matrix, foreign scopes, malformed identifiers and debug output. |
| Repeated action | Run `cargo test --locked -p tjarvis-modules --test moderation_ban`. The synthetic ledger records a case, optional infraction and audit name together. Retries cannot replace a fresh permission check. |
| Operational limits | No records are stored or actions executed. The scanner, caller authorization, durable replay protection, audit emission and rate limits must precede enforcement. Command routing, a live dashboard and full module acceptance remain open. |

A successful check cannot ban anyone. The existing command list and
gateway subscriptions remain unchanged.

### Try the ban check example

In the [local dashboard](../README.md#run-locally), select **Acme Operations**
and inspect **Moderation and Auto-Mod**. The card stays disabled. Choose
**Granted** and **Equal to bot** to see why the bot needs a higher role.
Change the member’s highest role to **Below bot**. Both example checks
now pass. Removing ban permission stops the check before role comparison.

This [illustration](../apps/dashboard/app/components/moderation-preview.tsx)
uses synthetic choices. It never loads a case, looks up a member, checks a
real permission or offers a ban action. Switching servers clears both
choices. **Creator Hub** has no example.

From `apps/dashboard`, run `node --test tests/moderation-example.test.cjs`
for the server and card checks. The [browser suite](../implementation/28-codex-workspace-setup.md#reproduce-checks)
checks every combination against the same expected outcomes as the Rust
permission matrix. It also checks keyboard and touch interaction, local
state and isolation of the initial page and subsequent server responses.

### Custom Auto-Mod content readiness

The [offline check](../crates/modules/src/moderation/content_check.rs) covers
the [fallback without Message Content Intent](../implementation/flagship-schemas/moderation-schema.md#fallback-without-message-content-intent).
Only a matching enabled rule can inspect the direct content field of a
complete `MESSAGE_CREATE` in the selected guild. The caller supplies
current read authority and intent independently of the frame. Missing or
revoked evidence leaves the content callback untouched.

The [bot check](../apps/bot/src/moderation.rs) takes one current read
decision for the exact guild, rule, channel and message after routing.
Compare the direct identifiers on the original frame. A decision for
another channel or message cannot be reused in the same guild. Supply
fresh evidence on retry. A duplicate or conflicting decision prevents
the deferred read. The caller still verifies origin and completeness.

| Check | Local evidence |
| --- | --- |
| Event binding | Run `cargo test --locked --offline -p tjarvis-bot --lib moderation::`. Missing direct identifiers, conflicting decisions, stale observations and foreign scope must prevent content access. |
| Selection and privacy | `cargo test --locked -p tjarvis-modules --lib moderation::content_check::` checks exact scope, intent changes, empty text and unavailable fields. The result contains no body. |
| Worker and dispatch | `cargo test --locked -p tjarvis-bot --test catalogue_dispatch automod_dispatch::` checks excluded routes, conflicting grants, foreign rules and simulated frame claims. A member update may reach Moderation without reading content. |
| Manual controls | Ban preflight still requires its own current capability and hierarchy decision. The optional intent supplies no action permissions. |

The [test dispatcher](../apps/bot/tests/fixtures/automod_dispatch.rs) counts
deferred module reads after gateway parsing. It exercises a separate
literal preview with no enforcement.

### Preview a literal filter

The [private comparison](../apps/bot/src/moderation/literal.rs) uses one
current, enabled condition and one independently authorized decision.
The condition must match the one approved for this message. Resolve
exemptions before inspection. An exempt message, unknown exemption,
missing grant or conflicting decision prevents a deferred content lookup.

Run `cargo test --locked --offline -p tjarvis-bot --test moderation_literal`
and `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch automod_dispatch::`.
Check that `Blue kite` matches within `A Blue kite flies` and misses
`A blue kite flies`. Spaces and punctuation are literal. Empty or
unavailable content yields `Denied`. The preview returns no text.

The caller authenticates the current plan, permission to inspect this
message, the rule configuration and any member or channel exemptions.
A match cannot enable a rule, change settings or trigger a sanction.
Actions still require separate authorization, hierarchy checks,
auditing and retry protection.

### Check a mention window

Compare verified counts for one author and channel with a configured
[`excessive_mentions` condition](../implementation/flagship-schemas/moderation-schema.md).
Use a fresh worker plan, confirmed intent, and independent permission to
preview this rule and read these counts. Check the direct author, guild,
channel, message, module grant and exemptions before the private lookup.
An edited or referenced message cannot substitute for the triggering create.

Use [a complete count snapshot](../crates/modules/src/moderation/mentions.rs)
at the review time. Check that it includes the triggering message once.
Keep counts at each time boundary separate from those strictly inside.
For example, three inside and two at review equal a threshold of five
when both boundaries are included. Missing evidence withholds the result.
The preview ignores message text, recipient lists and payload totals.

- Run `cargo test --locked --offline -p tjarvis-modules --test moderation_mentions`
  for [boundary counts, invalid observations and retries](../crates/modules/tests/moderation_mentions.rs).
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch automod_mentions::`
  for [routing, revoked access and frame identity](../apps/bot/tests/fixtures/automod_mentions.rs).

The caller must authenticate the requester and count source, bound the
read and refresh all decisions. Counting policy, enforcement boundaries
and any moderation action remain separate decisions.

### Private case links

An authorized reviewer can check how many cases for one target have
linked infractions. Supply a single complete, current read for the
selected guild and target. The [case schema](../implementation/flagship-schemas/moderation-schema.md)
uses the case ID for links. A case number or an action retry key cannot
substitute for that ID. Only an explicit null counts as unlinked.

| Check | Evidence |
| --- | --- |
| Consistency | Run `cargo test --locked -p tjarvis-modules --lib moderation::case_links::`. Repeated identities count once. Conflicting numbers, missing cases, cross-guild rows and partial reads withhold the entire summary. |
| Private access | Run `cargo test --locked -p tjarvis-modules --test case_review`. The synthetic caller checks reviewer, guild, target and current authority before lookup. A ban preflight supplies no review rights. |

Keep counts private. This calculation cannot authenticate a reviewer,
prove snapshot freshness or detect conflicts outside the supplied read.
It does not assign points, decide escalation, modify history or expose a
command. The caller still owns authorization, bounded reads and refresh.

### Compare a recorded ban on retry

The [offline comparison](../crates/modules/src/moderation/ban_retry.rs)
requires the original ban identity and one independently authorized,
complete and current case observation. Confirm the exact guild, target,
case ID and action. Compare the [guild's case number](../implementation/flagship-schemas/moderation-schema.md)
separately. The [idempotency key](../implementation/04-rate-limit-idempotency-contract.md)
does not contain it. Preserve the recorded signed integer without
renumbering. Keep both the case and the key private.

Run the ban preflight again with fresh platform evidence for this guild
and target. Require a current ban-specific grant and evidence that the
target ranks strictly below the bot. A missing, stale, conflicting or
duplicate observation also withholds confirmation. Neither outcome
authorizes another attempt.

| Check | Command |
| --- | --- |
| Identity and fresh preflight | `cargo test --locked --offline -p tjarvis-modules --lib moderation::ban_retry::` |
| Guild separation, ambiguous reads and unchanged ledger counts | `cargo test --locked --offline -p tjarvis-modules --test ban_retry --test moderation_ban` |

The comparison reads no reason or message content. It cannot confirm
delivery or reserve a case number. Atomic duplicate protection,
authorization, current case status, audit and execution remain separate.

### Review infractions in a time window

The [offline review](../crates/modules/src/moderation/infraction_window.rs)
counts records and sums recorded points for one member in one guild.
Supply the current [window in minutes](../implementation/flagship-schemas/moderation-schema.md)
and a trusted review time. Before reading private history, require one
current grant for enabled Moderation and separate permission for this
reviewer, member and window. Refresh both decisions on every attempt.

Use a single complete read covering both ends of the window. Include
one row per infraction and one identity per referenced case. Two
infractions can share a case. Only a confirmed null leaves a case
unlinked. Omit reasons, staff details and message content.

| Observation | How to read it |
| --- | --- |
| All records | A complete empty read reports zero. Missing evidence returns no summary. Signed points are added with checked arithmetic. |
| Expiry | Counts and point sums distinguish expiry before, exactly at and after review. A confirmed null expiry has its own total. |
| Creation time | Records created exactly at the start or review time also appear in separate subtotals. Adding those subtotals again would double count them. |

Nonpositive or unrepresentable windows, missing points, duplicate IDs,
unresolved links, mixed scopes, stale observations and creation times
outside the window withhold all totals. An expiry before creation also
withholds the read.

Run `cargo test --locked --offline -p tjarvis-modules --test infraction_window`
for synthetic access, timing, privacy and refresh checks. Run
`cargo test --locked --offline -p tjarvis-modules --lib moderation::infraction_window::`
for signed overflow checks.

Keep the counts and point sums private. The caller must authenticate
the reviewer, verify the evidence and bound the read. The schema leaves
escalation at exact boundaries open. This review applies no thresholds,
changes no records and initiates no action.

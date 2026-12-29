# Module 08 — Translations & Language Mesh

## Launch status

**Launch flagship**

## Pricing decision

**Yearly/usage-aware Pro; founder included**

## Purpose

Single routes, mesh graph, LibreTranslate, webhook-native mode, reply/reaction/edit/delete mirroring, loop guard, pagination, previews.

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

## Follow a message through the mesh

Open **Translations & Language Mesh** on the Acme Operations example.
Under **Language mesh**, choose **#announcements · French**. On a
phone, tap **Change** first. The arrow paths and destination cards
describe the same example. Open a card to see why that route was
selected or skipped.

| Example | Expected result |
| --- | --- |
| New message | English and German are candidates. Spanish has no matching channel. |
| Retry after one copy | German has a recorded copy. Only English remains a candidate. |
| Translated copy | The loop guard stops the message. |
| No message access | Message Content Intent is unconfirmed. No routes appear. |

The [Rust comparison](../apps/bot/tests/translation_mesh_preview.rs)
checks all four outcomes from each of three source channels. Run
`cargo test --locked --offline -p tjarvis-bot --test translation_mesh_preview`.
The [dashboard resolver](../apps/dashboard/app/lib/translation-mesh-example.ts)
checks the synthetic server, its channel inventory and the included,
disabled module before showing any path. No Discord message, provider
request, grant or usage record is involved.

**Reset example** returns to English. Changing the example leaves the
webhook destination alone. Switching servers clears both controls.

## Inspect a candidate message

In **Mesh network**, start with a new English message and open the
German card. The written example starts in Embedded. Choose
Webhook-native and select `translations-forward`. The author line
changes to **Example member**. The result is untested even if a single
route for these channels has a successful sample test.

- Closing the sheet discards its format and alias choice. Reopen it to
  verify that the source channel and mesh example still match.
- The French card has no eligible native alias. German to English has
  no listed direction. Neither case silently switches formats.
- Retry skips recorded copies. Missing destinations and recorded copies
  have explanations only. A blocked message has no candidate sheets.

The [Rust preview](../apps/bot/tests/translation_mesh_preview.rs) and
[dashboard cases](../apps/dashboard/tests/translation-mesh-display.test.cjs)
cover nine candidates across the original and retry examples, including
the unlisted direction. The [shared synthetic facts](../apps/bot/tests/fixtures/translation_examples.rs)
exercise the alias manager for both tabs. Run these checks from the
repository root. The examples cannot send or save anything.

```sh
cargo test --locked --offline -p tjarvis-bot --test translation_mesh_preview --test translation_route_preview
node --test apps/dashboard/tests/translation-mesh-display.test.cjs
```

## Preview a single route

Choose **Single route** under **Language mesh** on Acme Operations.
The three handwritten sentences illustrate the message formats.
They come from the example itself. No translation service runs.

| Try this | What to check |
| --- | --- |
| Start with English to German | Embedded shows TJARVIS, the example author and the source channel. Only this original sample has a recorded test. |
| Reverse direction | German to English is absent from the sample language list. No target text appears. Reversing again restores the message without restoring the test. |
| Choose Webhook-native | Choose `translations-forward` for `#alerts` to see a message attributed to the example member. No alias is selected automatically. |
| Change the destination to French | The Events alias cannot be used. The native preview stops. Choose Embedded explicitly to see the example. |
| Reset route | Return to the original embedded example and its recorded test. The mesh and destination picker keep their own selections. |

Choose **Compare return route** to keep the first direction visible
while you check the other one. For English to German, the return is
unlisted. For English to French, both embedded messages appear. Try
**Webhook-native** on the return and select `global-fallback` for
`#general`. The French destination still has no matching alias.

Opening the comparison clears the original test result. Each direction
then has its own display choice. Hiding the return discards its choices.
Changing an endpoint closes the comparison and clears both aliases.
These are [two independent previews](#compare-a-return-route). Nothing
is saved, tested against a provider or sent.

The [server projection](../apps/dashboard/app/lib/translation-route-example.ts)
requires the same included, disabled example as the mesh. The
[Rust comparison](../apps/bot/tests/translation_route_preview.rs)
checks all six directions and each alias against the selected channel.
Run `cargo test --locked --offline -p tjarvis-bot --test translation_route_preview`
and `node --test tests/translation-route.test.cjs` from the repository
root and dashboard directory respectively. Listing a direction and
previewing a message confer no delivery or provider access.

## Inspect a webhook destination

Open **Translations & Language Mesh** in the synthetic Acme Operations
dashboard. Under **Routing and targets**, choose a target channel. The
example checks the module scope, channel scope and exact destination
before offering an alias. You always choose the alias yourself.

| Target channel | Expected choice |
| --- | --- |
| `#alerts` | `translations-forward` |
| `#general` | `global-fallback` |
| `#announcements` | None. The Events alias stays out of this list. |

Changing channels clears the alias. **Reset selection** clears both
choices. Switch to Creator Hub to check that no sample destination
appears, then return to a fresh selection. Missing or ambiguous server
data must never expose an unfiltered list.

The example uses only display names from a synthetic setup snapshot.
It creates no draft, saves no route, grants no access and sends nothing.
The module stays at **Attention**. Automatic mirroring requires confirmed
Message Content Intent. Delivery still requires a current entitlement,
permission checks, the webhook manager and usage limits.

Run `pnpm --dir apps/dashboard run test` for the [resolver checks](../apps/dashboard/tests/translation-destinations.test.cjs).
Use the [loopback browser checks](../implementation/28-codex-workspace-setup.md#reproduce-checks)
to exercise the selector and server switch on desktop, tablet and mobile.
Language selection, the mesh editor and a Discord message preview remain
separate work.

## Local acceptance · automatic mesh destinations

The [mesh planner](../crates/modules/src/translations.rs) selects destination
channels and languages for a new message using metadata alone. The source
and every node must belong to one selected guild and mesh. A disabled
source, duplicate channel or unconfirmed message content intent stops the
plan. No body is requested or retained.

Build one mapping snapshot from the guild's complete, current rows. A
confirmed empty snapshot is different from an unavailable one. Replace
the snapshot after changes and withhold it if incomplete or stale. Each
lookup checks the incoming message, its destinations and the mesh nodes.
Mapped copies from any route or mesh cannot become new originals.
Already mapped destinations in the selected mesh drop out of a retry.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | What to verify |
| --- | --- |
| Planning | Run `cargo test --locked -p tjarvis-modules translations::` for snapshot reuse, language and node checks, contradictory mappings and echo suppression. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch mesh_create`. The mock callback checks separate module grants, origin, guild, partial replay, reverse traffic and update/delete exclusion. |
| Limits | The caller must verify source identity, available languages, fresh data, current entitlements and exact webhook scope. A candidate grants no access, reserves no quota and makes no provider call. |

When no destination is selected, check the intent, source node, current
mapping snapshot and prior copies. Never treat missing mappings as empty.
[Loop reservation, metering and throttles](../implementation/flagship-schemas/translations-schema.md)
still precede real delivery. A mesh-only delivery needs an agreed route ID
for the retry key. Manual translation, editing, deletion, reactions,
retention jobs, the full visual builder and module acceptance remain open.

### Compare mesh channels

The [channel preview](../crates/modules/src/translations/channel_preview.rs)
compares the route-aware plan with a complete channel inventory. Supply
the same trusted guild and instant for the mesh, current copy index and
inventory. A stale, duplicate or foreign sync row invalidates the whole
report. An unavailable inventory requires a refresh.

Read the result in the original node order. The source must be visible
and enabled. A missing destination stays missing even if another channel
has a similar name. Unknown visibility, denied visibility, disabled nodes
and recorded copies stay distinct. A candidate still needs separate send,
alias, provider, usage and rate checks.

Run `cargo test --locked --offline -p tjarvis-modules --test mesh_channels`
for [the comparison cases](../crates/modules/tests/mesh_channels.rs).
Reverse the inventory, remove a copied destination and try an echo from a
one-way route. No status authorizes delivery or includes message content.

### Check mesh opt-outs

Before reading text for an automatic destination, confirm the author and
the original message independently. Use [one current selection](../crates/modules/src/translations/exclusions.rs)
for the guild, source message, mesh, channel pair and languages. The
caller must resolve opt-outs and supply a complete set of current roles.

- Check the user, every role, the source channel and the destination.
  A clear result for one direction or destination cannot clear another.
- A single applicable opt-out stops the read. A missing role list, an
  unresolved decision or a duplicate observation withholds the result,
  including the reason. An empty role list needs independent confirmation.
- Refresh on each attempt. Withhold the check when message content access,
  source identity, channel visibility or the current copy index is uncertain.

Run `cargo test --locked --offline -p tjarvis-modules --test translation_exclusions`
for [deferred read counts](../crates/modules/tests/translation_exclusions.rs).
These checks consume resolved decisions. Storage, inheritance, provider
calls and live delivery remain separate.

### Preserve event and reminder times

Use the [compiled comparison](../apps/bot/src/translations.rs) on the
[two reset slots](07-events.md#check-two-teams-around-reset). The current
worker plan must enable both modules. Resolve audience, origin, message
content and translation rights independently for the current destination.
Only after [opt-outs](#check-mesh-opt-outs) clear can the lookup supply
either preview. Keep participant data out of both.

The [comparison](../crates/modules/src/translations/timestamps.rs) checks
one full Discord date in each plain field. A translated label may change,
but the event instant and the separate stored reminder must match their
originals exactly. Extra, escaped, swapped or malformed tokens fail.
Refresh both fields on an edit and withhold cancelled events upstream.

Run `cargo test --locked --offline -p tjarvis-modules --test translation_timestamps`
and `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_reminder_retry::reset_slots`.
Replace Team B's 01:00 start with 01:30 UTC. Its old reminder must fail
while A still shows 23:00 and 22:45 UTC. The check covers a pre-event
reminder only. Verify that an excluded author, role or channel prevents
both text reads. Markdown, mentions and actual delivery remain open.

### Check a mirrored mesh reply

Use the [reply preview](../crates/modules/src/translations/replies.rs) for
one selected mesh destination. For example, when an English reply refers
to an English original, the French destination must refer to the exact
French copy of that original in this mesh. A German copy or a French
copy from a separate route cannot stand in for it.

1. Confirm the reply relationship and both originals independently.
   Check access, activation, permissions and reply mirroring for the exact
   selection. Withhold the observation if any check is uncertain.
2. Supply the current nodes, complete guild mappings across all routes and
   meshes, and channel inventory from the same trusted instant. Replace
   these inputs after any change. The caller verifies retention and copy
   provenance. The mapping projection contains no expiry or language history.
3. Use [`compare_mesh_reply`](../crates/modules/src/translations/language_check.rs)
   on the unformatted candidate from the same read. A different reply,
   destination or instant stops before alias lookup. Check the provider
   direction on the current draft and, for native display, one enabled
   alias scoped to the exact destination. Embedded display skips aliases.
4. Compare the expected address only after those checks pass. A changed
   copy returns `Some(false)`. Missing authority or display evidence
   withholds the comparison entirely. If the French copy is replaced,
   refresh the reply observation too. Never send an unthreaded fallback.

Run `cargo test --locked --offline -p tjarvis-modules --test translation_replies --test mesh_channels`
for the [synthetic reply cases](../crates/modules/tests/translation_replies.rs)
and channel checks. This comparison handles no text, grants no rights and
sends nothing. Single-route replies remain separate work.

Run `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch sku_mesh`
with the [compiled fixture](../apps/bot/tests/fixtures/sku_mesh.rs).
Remove the grant or subscription on a fresh plan and check that the
callback stays idle. With routing restored, try an alias from a sibling
channel and a parent recorded only on a direct route. Both must withhold
the comparison. Authenticating the observations and invalidating cached
plans remain separate work.

### Check a language direction

Compare one current route or mesh destination with the
[reported language directions](../crates/modules/src/translations/language_check.rs).
Use this check only after verifying guild access, current configuration
and message origin. It accepts no message body, endpoint or credentials.

1. Supply the current guild, opaque provider and draft references and
   one snapshot instant. Replace the provider reference when configuration
   changes. Give each edit, undo, new test input and retry a fresh draft
   reference. These references are local to the caller.
2. Build the inventory from a complete read. Missing, empty, malformed,
   duplicate, mixed or stale results require a refresh. Never substitute
   a language picker. English to French says nothing about the reverse
   direction or a path through another language.
3. Rebuild the selection from the current route preview or the checked
   mesh. A route awaiting detection has no confirmed source. Only a
   visible candidate can receive a mesh diagnostic.
4. Compare exactly one synthetic test result for that selection. An
   explicitly empty list means untested. Missing, conflicting or changed
   evidence requires a refresh. A listed direction and a successful
   test are separate facts. Neither authorizes translation.

| Local check | Command |
| --- | --- |
| Pair direction, draft, provider, alias and result isolation | `cargo test --locked --offline -p tjarvis-modules --test language_check` |
| Visibility, missing channels, recorded copies and intent | `cargo test --locked --offline -p tjarvis-modules --test mesh_channels` |
| Compiled access before a diagnostic | `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch sku_mesh` |

These checks exercise [language discovery and route pairing](../source/discord-bot-modules-requirements.md)
with caller-supplied observations. Live provider configuration, detection,
customer identity, durable results and metering remain separate work.

### Check a reported source language

When the single-route source is absent or marked `auto`, the original
check still reports `SourceUnconfirmed`. If an independent detection
has already identified the source, bind its one confirmed label to
the exact check with
[`with_detected_source`](../crates/modules/src/translations/language_check.rs).
Use a fresh draft for each attempt. Pass no report for an incomplete,
uncertain or failed detection. Never pass message text.

Compare the resulting check with the current language inventory. A
detected English source and a listed English to French direction say
nothing about German to French, even on the same route. Test results
must match both the original selection and detected label. Rebuild
both on any edit. A missing source, an `auto` marker and a configured
English source remain distinct.

This diagnostic cannot override an explicit language, select a mesh
node or supply a return route. It does not call a provider, interpret
confidence scores or decide how a stored null maps to a wire format.
Run the [language](../crates/modules/tests/language_check.rs) and
[mesh](../crates/modules/tests/mesh_display.rs) tests listed below.

### Compare a return route

Use [`LanguageCheck::compare_return`](../crates/modules/src/translations/language_check.rs)
to inspect two single routes for the same draft, provider, server and
observation time. First validate each route with its own original message
and the same complete channel, route, mapping and alias data. Check each
destination's permission and exact alias scope separately.

The channels and explicit language labels must be reversed. A reused
original, route ID, two-channel alias, mesh selection or stale draft
gives no comparison. A match returns two separate diagnostics in the
order supplied. An English to German sample can pass while German to
English remains unlisted. A passed test never transfers to the return.

Run the [language cases](../crates/modules/tests/language_check.rs)
and [alias checks](../crates/modules/tests/mesh_display.rs) with
`cargo test --locked --offline -p tjarvis-modules --test language_check --test mesh_display`.
Run `cargo test --locked --offline -p tjarvis-bot --test translation_route_preview`
for the [sample channel pairs](../apps/bot/tests/translation_route_preview.rs).
This comparison creates no reverse route. The
[stored bidirectional mode](../implementation/flagship-schemas/translations-schema.md#tables)
has one alias field. How to bind two native destinations in storage
remains a separate decision.

### Check a mesh display choice

For each visible candidate, pass the current language inventory and an
explicit display choice to
[`with_mesh_display`](../crates/modules/src/translations/language_check.rs).
An unknown direction stops before alias lookup. A single route, a
previous display choice or a recorded copy cannot supply the candidate.

- Embedded needs no alias. Native needs one enabled alias matching the
  exact guild, module and target through the
  [alias manager](../crates/webhooks/src/alias.rs). Count the results of
  the exact lookup before filtering disabled rows. An absent or ambiguous
  result stops the preview. Never fall back to another format or channel.
- Compare test evidence with the formatted selection. A result for a
  different alias, a sibling destination, an unformatted node or a
  single route cannot qualify it. Build a new selection on every edit.
- This is a local comparison of supplied metadata. It grants no rights
  to read messages, impersonate a member, spend quota or send a webhook.

Run `cargo test --locked --offline -p tjarvis-modules --test mesh_display`
for the [scope and evidence cases](../crates/modules/tests/mesh_display.rs).
The compiled `selective_dispatch sku_mesh` check above also verifies that
the sole remaining candidate can be blocked by the manager.

### Single-direction route preview

A server can route one source channel to another in more than one
language. In the [local preview](../crates/modules/src/translations/single_route.rs),
Spanish and German routes between the same channels have distinct
[delivery keys](../implementation/04-rate-limit-idempotency-contract.md#idempotency-key-patterns).
After the Spanish copy is recorded, only German remains eligible.
A new message at the destination creates no reverse route.

Supply only current `single` settings and a complete guild snapshot,
including mesh and other route copies. Route identity stays explicit
even when channel IDs match. Missing or conflicting mapping identities
invalidate the snapshot. A recorded copy cannot start another translation.
Keep the selected route and its retry key private.

For webhook-native display, resolve exactly one current alias and check
the [manager's delivery scope](../crates/webhooks/src/alias.rs) against
the guild, alias, module and target channel. An unavailable or denied
alias excludes that route. It never selects an embedded fallback. The
embedded preview requires no alias lookup.

For a guild using both modes, keep the route ID on every single-route
copy. Use the same complete `RouteSnapshot` with `preview_single_routes`
and `RouteSnapshot::plan_mesh_create`. The [mapping schema](../implementation/flagship-schemas/translations-schema.md#loop-prevention)
uses the mesh or route ID in the loop key, then enforces uniqueness per
destination. For the same guild, channel and original message, a recorded
copy under the same ID and destination blocks a conflicting preview in
either direction. The whole selection stops before an alias lookup.
Distinct IDs or destinations remain independent.

The mesh-only projection omits route IDs. It cannot check this overlap.
Two previews against an empty snapshot cannot detect each other's
pending selections. A preview never reserves the delivery.

| Check | Command |
| --- | --- |
| Route selection, replay, language labels and mesh regressions | `cargo test --locked -p tjarvis-modules --lib translations::` |
| Exact webhook scope and missing or ambiguous aliases | `cargo test --locked -p tjarvis-modules --test single_route_alias` |
| Compiled dispatch, confirmed intent, grants and cross-guild isolation | `cargo test --locked -p tjarvis-bot --test catalogue_dispatch single_route_dispatch::` |
| Active receipt, mixed snapshots and exact overlap in both directions | `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch` |

The caller verifies origin, current route mode, supported languages,
access and channel capabilities independently. No message body, provider
or billing data enters this preview. Atomic loop protection, metering,
retention, throttling, delivery and the route editor remain open.

### Recorded copy selection

For an automatic edit or deletion, select only existing copies of the
exact original in the chosen guild and mesh. Use the full, current
[message mappings](../implementation/flagship-schemas/translations-schema.md)
across all meshes and routes. A copy can never become an original.
Discard the whole selection if a selected destination also acts as an
original. A new destination cannot receive a historical edit by default.

| Check | Evidence |
| --- | --- |
| Copy addresses | Run `cargo test --locked -p tjarvis-modules --lib translations::mapped_changes::`. Verify exact source and target message IDs, channel bindings, per-mesh selection, intent and conflicting chains. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch copy_selection`. Exercise creation alongside edits and deletions, echoes, missing grants, foreign guilds, removed routes and unrelated events. |

Only an address and change kind are selected. The caller must establish
origin, current access, retention, node eligibility, webhook ownership and
snapshot completeness before use. No message body is used, no quota is
reserved and no copy is created, edited or deleted.

### Find a recorded one-way copy

For an edit or deletion, use the [one-way selector](../crates/modules/src/translations/single_route/changes.rs)
with a complete, current `RouteSnapshot`. Rebuild the snapshot after
creating a copy or changing any mapping.
Confirm the original message and Message Content Intent separately.
Match the guild, original channel and message, route ID and recorded
destination. Two languages may share a channel and still have distinct
copy IDs. A new route has no historical copy to update.

Reject conflicting bindings before looking up aliases. Skip disabled
or removed routes and mesh copies. A native route needs one exact
[alias match](../docs/webhook-projection.md) for this guild, alias,
module and target channel. Missing or ambiguous evidence excludes
that route without switching its delivery mode.

| Check | Command |
| --- | --- |
| Creates, edits, deletions and loop evidence | `cargo test --locked --offline -p tjarvis-modules --lib translations::` |
| Exact copy and alias scope | `cargo test --locked --offline -p tjarvis-modules --test route_changes --test single_route_alias` |
| Compiled routing and grant removal | `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch route_change_dispatch::` |

The selector returns private addresses only. The mapping does not
identify the original sender or webhook. Verify historical ownership,
the original language and delivery mode, current permissions, retention
and module eligibility independently.
No content is read, operation reserved, provider contacted or copy changed.

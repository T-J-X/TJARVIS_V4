# Module 02 — Tickets & Transcripts

## Launch status

**Launch flagship**

## Pricing decision

**Basic free, Pro for full workflows**

## Purpose

Panel builder, forms, claim/assign, private staff controls, transcripts, search, category routing, ticket analytics, Discord preview.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Preferred/Required**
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

## Synthetic ticket panel preview

Open **Tickets & Transcripts** in the Acme Operations fixture. Choose a
topic and follow the panel, optional form, introduction and transcript
summary. The preview shows labels only. It accepts no answers and reads
no tickets, messages, staff notes or transcript files. The module stays
disabled and configuration stays unavailable.

The [sample draft](../apps/dashboard/app/lib/ticket-example.ts) belongs to
one placeholder workspace. A unique disabled launch card and one matching
sample channel are required. Nothing is synced or saved. The server label,
query string and example grant no access.

| Check | Run from `apps/dashboard` |
| --- | --- |
| Draft scope and missing evidence | `node --test tests/ticket-example.test.cjs` |
| Keyboard, touch, eight combinations and server switching | Run `pnpm run build` and `pnpm run start --hostname 127.0.0.1 --port 3000`. In a second shell run `pnpm run test:guild-scope http://127.0.0.1:3000` with Playwright Chromium available. |

Real drafts still require authenticated customer and server access,
synced targets, a validated builder and the platform publish checks.
The [intake checks below](#local-acceptance--panel-intake) run separately.

## Local acceptance · panel intake

The [intake check](../crates/modules/src/tickets.rs) compares an enabled
panel and a resolved interaction with an independently supplied guild.
It rejects missing, ambiguous or mismatched identifiers before preparing
two keys. A disabled or foreign panel produces no keys.

- The [interaction key](../implementation/25-discord-command-versioning-contract.md#duplicate-interaction-handling)
  follows the Discord interaction across gateway deliveries.
- The [ticket creation key](../implementation/flagship-schemas/tickets-schema.md#idempotency)
  includes the guild, panel and opener. Its final segment uses the same
  interaction ID, even when the gateway sequence changes.

Keep both keys out of logs. A successful check supplies neither proof of
identity nor a reservation. The production caller must authenticate the
opener, verify the signed component and its source, resolve permissions
and entitlements, and enforce [duplicate handling and rate limits](../implementation/04-rate-limit-idempotency-contract.md).

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Keys and scope | Run `cargo test --locked -p tjarvis-modules tickets::` for exact bindings, invalid segments, retry identity and debug redaction. |
| Compiled dispatch | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch ticket_intake`. The fixture rejects foreign, disabled, unentitled, incapable and malformed inputs. Replaying a synthetic interaction reserves one entry in a test-only ledger. |
| Privacy and storage | Nothing is stored. Keep transcripts and staff notes inaccessible until tenant binding, export authority and retention are resolved. |
| Remaining work | This slice cannot open a real ticket. Signed commands, durable reservations, the panel and form builder, staff workflow, audit emission, delivery and device checks remain open. |

### Reject clicks on a replaced panel

After staff repost or move a panel, use the button on the current post.
The [button check](../apps/bot/src/tickets/button.rs) compares the routed
interaction with an independently authenticated opener, a verified open
action and one enabled panel observed at the same instant. The guild,
panel, interaction, member, channel and posted message must agree. A
missing [nested message ID](../docs/gateway-normalization.md#interaction-message-source)
stops intake even when a separate message ID is present.

Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch ticket_intake`.
Try the previous post with an unused interaction. It must stop before
form selection. The current post can pass once. Replaying the interaction
at another gateway sequence leaves the mock ledger unchanged.

The [gateway decoder](../docs/gateway-normalization.md#interaction-button-fields)
rejects ambiguous button fields on the original frame before the callback.
The clean frame can still use the same interaction ID. The caller must
verify the signed action separately. Refresh the panel and verification
on each attempt. The read instant is independent of the panel's last edit.
Only a confirmed absence of a form skips the form check. Modal submissions
keep their own source verification. This check reads no message content,
grants no permissions and makes no reservation.

### Required fields on a selected form

After verifying the panel and signed form selection, use the
[completeness check](../crates/modules/src/tickets/forms.rs) before
reserving either key. It compares field IDs against one current form
definition and one submission for the exact panel, opener and interaction.
It needs no answer text. An optional field may be omitted.

| Result | Meaning |
| --- | --- |
| Missing positions | Use the original display order to point out required fields. |
| Empty list | All required fields are present. Other intake checks still apply. |
| Unavailable | Stop. Repeat the lookup if references, scope or evidence are uncertain. |

Supply complete observations at the same trusted instant. Missing evidence
cannot turn a selected form into a panel without a form. The caller still
has to validate answers for each [field type](../implementation/flagship-schemas/tickets-schema.md).
No field values, tickets or transcripts are stored.

Run `cargo test --locked --offline -p tjarvis-modules --lib tickets::forms::`
for missing fields, stale definitions and conflicting bindings. The
`ticket_intake` command above also checks that incomplete submissions
reserve nothing and that a complete interaction reserves once across
replays. A panel with no selected form keeps its existing checks.

### Staff claim preview

The [claim check](../crates/modules/src/tickets/claim.rs) requires current
authority for the authenticated staff member to claim the exact ticket.
It checks the global interaction key before a private metadata lookup.
One current, open, unassigned ticket must match the guild, ticket and
channel. The proposed change names the staff member as claimant and
identifies the [required audit event](../implementation/21-audit-event-taxonomy.md)
as `ticket.claimed`.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Access and state | Run `cargo test --locked -p tjarvis-modules --lib tickets::claim::`. Check a denied lookup, ambiguous evidence, stale state and an existing claimant. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch ticket_claim`. Change the actor, source or guild. Replay the interaction at a new sequence. |
| Concurrent claims | The preview reserves nothing. Verify the signed component and any history restrictions upstream. Recheck authorization and guard the interaction key and ticket state atomically before mutation. |

The preview cannot establish prior claim history. It stores no content,
changes no assignment, emits no audit record and provides no transcript
or staff-note access.

### Staff close preview

The [close check](../crates/modules/src/tickets/close.rs) handles an open,
unassigned ticket. Authenticate the staff member, signed close action
and original post upstream. Confirm that a reason was supplied without
passing its text. Check the current guild, channel, operator, ticket and
interaction against a separate close decision and an unused global key
before reading private state. Claim authority cannot substitute.

Run `cargo test --locked --offline -p tjarvis-modules --test ticket_close`
and `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch ticket_claim::`.
Change the source post, actor, grant, claim decision and replay state in
the [worker fixture](../apps/bot/tests/fixtures/ticket_claim.rs).
Require one current ticket with no claimant or prior closure timestamp.

The proposal identifies `closed` and `ticket.closed`. It reserves
nothing and grants no transcript access. Check lifecycle history
separately, including whether a ticket was reopened. Claimed tickets,
atomic closure, audit writes, retention and deletion remain open.

### Recheck ticket destinations

After a channel sync, check the [recorded channel and optional category](../apps/bot/src/tickets.rs)
for each authorized ticket. Use a complete inventory for one guild and
one read instant. Include ticket threads and effective bot visibility
after channel overrides. Only a confirmed null category omits that check.
Tickets may share a category. Each result follows the original ticket
order and expires on any edit or refresh.

| Result | Interpretation |
| --- | --- |
| No report | Check the guild, ticket bindings and uniqueness of the supplied records. |
| `sync_required` | Refresh stale or incomplete inventory, unknown type or unknown visibility. |
| `broken_reference` | A complete inventory lacks the destination or its category type disagrees. |
| `missing_permission` | The bot cannot see this destination. |
| `ready` | The reference exists, its category type matches and visibility is confirmed. |

A parent channel cannot stand in for a ticket thread. In a complete,
current inventory, a known type mismatch breaks the reference even
when visibility is unknown.

Run `cargo test --locked --offline -p tjarvis-bot --lib tickets::` and
`cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch ticket_reference_sync`.
Change a shared category in one synthetic guild and check both guilds
again. A refresh cannot start a ticket interaction.

These diagnostics establish neither parentage nor channel suitability
for messages. They never read content, grant access, move tickets, open
transcripts or authorize delivery. Recheck caller access and current
permissions independently.

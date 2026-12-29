# Module 07 — Events

## Launch status

**Launch flagship**

## Pricing decision

**Pro flagship; lifetime eligible; founder included**

## Purpose

Calendar studio, Discord preview, recurring events, waitlists, attendee roles, reminders, digests, one-liners, Google Calendar sync.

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

## Local acceptance · reminder selection

The [reminder selector](../crates/modules/src/events.rs) uses the current
[event instance and reminder](../implementation/flagship-schemas/events-schema.md)
from a trusted guild. Both must be scheduled. A candidate must be due,
unsent and bound to the exact instance and stored
[retry key](../implementation/04-rate-limit-idempotency-contract.md).
The stored timestamp determines when a reminder becomes due. The offset
identifies it within that occurrence.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Selection | Run `cargo test --locked -p tjarvis-modules events::` for exact time boundaries, malformed and stale keys, unknown states, cancellation and guild isolation. |
| Retry | Run `cargo test --locked -p tjarvis-modules --test event_reminders`. The mock consumer rereads changed rows after interruption and distinguishes repeat attempts, offsets and occurrences. |
| Data | No messages, calendar credentials or attendee records enter the selector. It stores nothing. The caller must establish tenant ownership through a trusted instance lookup. |
| Delivery | Recheck current state, permission, access, throttles and target before an atomic claim. Only a confirmed delivery can emit `event.reminder_sent`. |

If a reminder disappears, check the current instance, cancellation status,
new due time and prior delivery before retrying. A sync refresh for a
deleted Discord event does not establish cancellation on its own.
The scheduler, late-delivery policy, recurrence, calendar sync and actual
sends remain outside this review.

### Recheck a channel reminder

Keep the [original check](../crates/modules/src/events/reminder_retry.rs)
when retrying an explicit channel reminder. A schedule edit can change
the due instant without changing the key. A matching key alone cannot identify
the original due instant, reminder row, guild or destination.

1. Require fresh module activation, entitlement, permission to send in the
   exact channel and clearance from the central rate limiter before lookup.
2. Read one current reminder and its occurrence together for the trusted
   guild and original reminder ID. Reject missing, duplicate, cancelled,
   already sent or foreign rows. Never substitute an occurrence channel.
3. Compare the exact key, target and due instant with the original check.
   A changed job needs a separate evaluation.

Run the [row checks](../crates/modules/tests/event_retry.rs) with
`cargo test --locked --offline -p tjarvis-modules --test event_retry`.
Run the [worker plan example](../apps/bot/tests/fixtures/event_reminder_retry.rs)
with `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_reminder_retry`.
It removes just the Events grant and separately checks disabled, expired,
revoked, wrong-guild and missing-capability cases.

This in-memory comparison cannot reserve delivery or detect an edited
message. The central delivery layer still needs to compare the payload,
recheck access and limits, claim atomically and reject a late completion
from an earlier attempt. A successful check emits no receipt.

### Preview a recurring series

The [local calendar](../crates/modules/src/events/recurrence.rs) uses the
first occurrence as its anchor. Supply one trusted guild, a matching
draft, the UTC start and optional end, the rule and an explicit clock.
No service or stored event is needed.

For example, start on Wednesday 16 February 2028 at 18:00 UTC. The rule
`FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=6` gives 16, 18 and 28
February, then 1, 3 and 13 March. The Monday before the start is skipped.
Changing the visible window never restarts the count.

- The preview accepts UTC daily and weekly rules with optional positive
  `INTERVAL` and `COUNT`. Weekly rules support plain weekday lists and
  use Monday as the start of a week. The first date must match.
- Only starts in the [rolling window](../implementation/flagship-schemas/events-schema.md#recurrence-expansion)
  are shown. For display, include the instant 30 days ago and stop before
  the same UTC time 12 months ahead. February 29 clips to February 28.
  A supplied end moves by the same amount as its start.
- An invalid or unsupported rule, non-UTC series or mismatched guild
  gives no Rust preview. A valid series outside the window yields an
  empty list. The [browser workshop](#try-a-series-in-the-workshop)
  can illustrate local zones independently.

Run `cargo test --locked --offline -p tjarvis-modules --lib recurrence`
and `cargo test --locked --offline -p tjarvis-modules --test event_recurrence`.
The [integration cases](../crates/modules/tests/event_recurrence.rs)
check every nonempty weekday set and each matching initial weekday.
Local-zone series in Rust, other rule forms, detached edits, persistent
instances and scheduler boundaries remain separate work.

### Review a calendar example

The [proposed iCalendar profile](../docs/adr/2026-12-29-events-icalendar.md)
has a [synthetic round trip](../crates/modules/tests/event_calendar_preview.rs)
for a single UTC occurrence. Run
`cargo test --locked --offline -p tjarvis-modules --test event_calendar_preview`.
Check the two reset slots, then change the UID or revision. The review
must reject a stale file even when its date still matches. This fixture
cannot apply a file, publish a feed or connect a calendar account.

### Move or cancel one occurrence

Use the [compiled preview](../apps/bot/src/events.rs) for an attached,
scheduled instance of an active UTC series. Supply an authenticated
editor, the current worker version and one fresh decision for the exact
action. A move approval cannot authorize cancellation. A missing grant,
duplicate decision or wrong guild stops before the schedule lookup.

The [occurrence check](../crates/modules/src/events/occurrence_edit.rs)
requires one complete series and instance pair. Confirm the original
start and end, series link and both observation times. Withhold a partial
read or an expansion that omits earlier exceptions.

- Move the second date beyond the third. It keeps its original index
  in the preview. A move onto another start is ambiguous. An ordinary
  overlap needs a [separate check](#compare-two-schedules-privately).
- Cancel the second date. The third keeps its time and no extra date
  appears. Cancelling the last visible date yields an empty list.

Run `cargo test --locked --offline -p tjarvis-modules --test event_occurrence_edit`
and `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_edit_access::`.
Neither check changes a roster, writes an exception or cancels a job.

### Compare two schedules privately

The [offline comparison](../crates/modules/src/events/conflicts.rs) reports
the first overlap between two UTC drafts for one viewer. For example, add
a one-hour end to the Wednesday series above. Compare it with a weekly
Monday event starting on 21 February 2028 at 18:30 UTC for one hour.
Their first overlap is 28 February from 18:30 to 19:00 UTC. Starting the
Monday event at 19:00 instead leaves the intervals adjacent.

The platform must verify module access and provide an independent view
decision for each distinct schedule before either lookup. Use the same
authenticated viewer, trusted guild and read instant throughout. Supply
one complete, current draft per lookup. Use `FREQ=DAILY;COUNT=1` only to
project a confirmed one-off into the [UTC planner](#preview-a-recurring-series).
Repeat both checks and reads after an edit or retry.

| Result | Meaning |
| --- | --- |
| `None` | Withhold the comparison. Check access, scope, freshness, missing ends and unsupported rules. |
| `NoVisiblePair` | At least one valid schedule has no visible starts. |
| `Disjoint` | Both schedules have visible starts and their intervals share no time. |
| `Overlap` | The first intersecting pair shares time from the reported start up to the exclusive end. |

Only starts inside the rolling window participate. An earlier start stays
outside even when its end falls inside. A visible start keeps its full end.
The comparison cannot establish general availability or reserve a venue.
It reads no titles or rosters, stores nothing and never blocks or changes
an event. Keep the result private.

Run `cargo test --locked --offline -p tjarvis-modules --lib events::conflicts::`
and `cargo test --locked --offline -p tjarvis-modules --test event_conflicts`
for the interval comparison and [synthetic cases](../crates/modules/tests/event_conflicts.rs).

### Explore an event

In **Acme Operations → Events**, open **Event studio**. Pick a day on
the calendar or enter a date and time. Changing the time zone keeps the
local time you entered. The UTC summary and preview update together.
Use **Reset schedule** to return to the example below.

| Schedule check | Expected result |
| --- | --- |
| New York, 14 March 2027 at 02:30 | The clock skips this time. No preview remains. |
| New York, 7 November 2027 at 01:30 | The clock repeats this time. Choose a different time or specify the instant in UTC. |
| Kathmandu, 1 March 2028 at 05:50 | Start at 00:05 UTC. The example reminder falls on 29 February at 23:50 UTC. |
| Add end time | Enter a date and time after the start. Clear the checkbox to omit the end. |

Use the arrow keys or tap a label to compare five views. On a phone
use **View preview** and **Edit schedule** to move between panels.
The synthetic workshop always uses `#announcements`.

| View | What to check |
| --- | --- |
| Event card | The workshop starts at 18:00 UTC on Saturday 13 February 2027. |
| Channel line | The same title and time fit in one message, with wrapping on small screens. |
| Signups | The example shows 8 going, 3 maybe, 1 declined and 2 waitlisted. |
| Waitlist | The count agrees with Signups. No people, seats or queue positions appear. |
| Reminder | The sample reminder shows 17:45 UTC. The start time stays at 18:00 UTC. |

Leave **Reminder** selected and use **Routing and targets** to try a
different destination.
The workshop stays put. Switch to **Creator Hub** and the entire example
should disappear. On returning to **Acme Operations**, expect **Event card**.

The [server check](../apps/dashboard/app/lib/event-studio-example.ts)
requires a unique synthetic channel and the matching `primary-events`
alias. Only the channel label and five sample views reach the component.
The [local editor](../apps/dashboard/app/lib/event-schedule.ts) uses
the browser's time zones. Reminder time starts at 15 minutes before
the event. Switching servers discards the draft.
Run `pnpm --dir apps/dashboard run test` for the
[fixture checks](../apps/dashboard/tests/event-studio-example.test.cjs)
and [69 calendar cases](../apps/dashboard/tests/event-schedule.test.cjs).
Run [the guild suite](../implementation/28-codex-workspace-setup.md#reproduce-checks)
separately for response contents, controls and server switching.

No signup, reminder or message is created. A real
[Discord preview](../implementation/27-dashboard-frontend-contract.md#preview-rules)
still needs a verified server draft and synced Discord data.

### Compare reminder times

Select **Reminder** and choose **24 hours before**, **1 hour before**,
**15 minutes before** or **At event start** under **Reminder time**.
The last option uses the event's start instant, independent of the
current clock. The workshop compares one choice at a time.

For a series, the editor shows the first reminder in UTC. The preview
follows the selected occurrence. Try 1 March 2028 at 00:05 UTC. A
one-hour reminder falls on 29 February at 23:05 UTC. Switching to the
event start keeps the date selected and shows 1 March at 00:05 UTC.
Resetting the schedule restores the 15-minute example.

These [four choices](../source/discord-bot-modules-requirements.md)
measure elapsed minutes. A 24-hour lead stays 86,400 seconds across a
clock change. This local calculation never updates a stored reminder.
[Delivery checks](#recheck-a-channel-reminder) use the stored due time.

### Try a series in the workshop

1. Set **Start date** to 16 February 2028. Keep the default time and UTC.
   Choose **Weekly**, enter an interval of 2 weeks and keep 6 events.
   Add Monday and Friday. Wednesday stays selected as the first day.
2. In **Preview date**, choose 1 March. The **Event card** shows
   18:00 UTC and **Reminder** shows 17:45 UTC. Change the start to 00:05,
   select 1 March again and verify the reminder moves to 29 February.
3. Check **Signups** and **Waitlist**. They show no data for a new date,
   even when only one occurrence fits. The workshop's original counts
   belong only to **Once**.
4. Choose **No end date for this series**. The event total is disabled.
   An ongoing rule omits `COUNT` and previews only the first 12 months.
   It can have just one visible date. Clear the checkbox to restore the
   previous total. An empty or invalid total removes the preview.
5. Try **Daily**. The preview starts its 12-month window at the first
   event and reports how many dates fit. Invalid inputs clear the dates.
   Editing the schedule returns to the first date. **Reset schedule**
   restores **Once** and UTC.

For a local example, choose **Europe/London** and start on Monday
22 March 2027 at 00:05. Choose **Weekly** and select 29 March. The
picker still shows Monday at 00:05. The **Event card** shows Sunday
28 March at 23:05 UTC because the clocks changed. Weeks begin on Monday
in the event's time zone. Each occurrence keeps the first event's
elapsed duration and the selected reminder lead.

Try Sunday 21 March at 01:30 with two weekly events. The browser
identifies 28 March as a missing start and clears the whole preview.
Repeated start times also need a new choice. The workshop checks only
dates selected by the rule, using the browser's time zone data. It stops
before the first local anniversary or the UTC planner's 12-month cutoff,
whichever comes first. It never schedules these dates.

Run `cargo test --locked --offline -p tjarvis-bot --test event_series_preview`
and `pnpm --dir apps/dashboard run test`. The [shared cases](../apps/dashboard/tests/fixtures/workshop-series.json)
compare 12 finite and 3 ongoing UTC drafts with the Rust planner, including
overnight ends and a leap day. The [browser checks](../apps/dashboard/tests/event-series.cjs)
also cover editing, wrong-server isolation and stale dates. All changes
remain local to the synthetic workshop.

### Check two teams around reset

Use **Weekly** in UTC with 44 dates. [Copy the schedule](#copy-a-schedule)
to compare both starts in the same workshop. **Event
card** shows the start and **Reminder** shows the time 15 minutes earlier.
Both include the time on this device and the Discord timestamp for that
instant. Only the original keeps the sample title and channel.

| Relative to 3 January 2027 at 00:00 UTC | Start in UTC | Reminder in UTC | Start in Discord |
| --- | --- | --- | --- |
| Team A, one hour before | 2 Jan 23:00 | 2 Jan 22:45 | `<t:1798930800:F>` |
| Team B, one hour after | 3 Jan 01:00 | 3 Jan 00:45 | `<t:1798938000:F>` |

In New York both starts fall on 2 January, at 18:00 and 20:00. Check
Team B in London on 28 March. The reminder is at 00:45 GMT and the
start is at 02:00 BST. On 31 October the reminder is at 01:45 BST and
the start is at 01:00 GMT. The elapsed time stays 15 minutes.

The [one shared fixture](../apps/dashboard/tests/fixtures/reset-slots.json)
drives the [calendar checks](../apps/dashboard/tests/event-reset.test.cjs)
and [worker example](../apps/bot/tests/fixtures/event_reset_slots.rs).
Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_reminder_retry::reset_slots`.
The worker example keeps rosters and reminder identities separate. It
moves B to 01:30 UTC, rejects the old retry, then cancels B and rechecks
A. It checks the [translated card and reminder](08-translations-and-language-mesh.md#preserve-event-and-reminder-times)
against the exact destination. The route planner never sees signup data.
These are in-memory checks. They create no events or deliveries.

### Copy a schedule

1. Set Team A's start and choose **Duplicate schedule**. The copy opens
   on its first date, even when the original shows a later occurrence.
   Only dates, time zone, repeat settings and reminder lead carry over.
2. Enter Team B's start. Inspect **Event card**, **Reminder**, **Signups**
   and **Waitlist**. The copy has no destination or roster. Picking a
   channel below the workshop cannot attach it to either schedule.
3. Switch **Editing schedule** back to **Original**. Check that Team A
   still has its selected occurrence. Return to **Copy**, edit Team B
   and choose **Discard copy**. A missing time in the original still
   needs fixing before another copy can be made.

Run `pnpm --dir apps/dashboard run test` for the [copy rules](../apps/dashboard/tests/event-copy.test.cjs).
The [guild smoke test](../apps/dashboard/tests/events-preview.cjs) also
checks [keyboard and touch controls](../apps/dashboard/tests/event-copy.cjs)
and discards the draft when switching servers. This is a browser preview.
It cannot create a preset, copy an event record, save or send.

### Inspect an event destination

Open **Acme Operations** in the [local dashboard](../README.md#run-locally)
and inspect **Events**. Choose a target channel before selecting a webhook
alias. The example uses only synthetic display names.

| Target | Available alias |
| --- | --- |
| `#announcements` | `primary-events` |
| `#general` | `global-fallback` |
| `#alerts` | None. The translation alias belongs to another module. |

A global alias still points to one channel. Changing channels clears the
chosen alias. **Reset selection** clears both fields. Switching to
**Creator Hub** removes the example. If a fixture is incomplete or
ambiguous, the selector withholds its choices.

Run `pnpm --dir apps/dashboard run test` to compare the
[Events cases](../apps/dashboard/tests/events-example.test.cjs)
with the Translations cases. The [browser suite](../implementation/28-codex-workspace-setup.md#reproduce-checks)
checks initial pages, server responses, keyboard and touch controls,
long labels and server changes.

The **Active** badge is a sample status. This exercise cannot establish
access, verify permissions, save a destination or send an announcement.
Real delivery needs the [alias manager](../docs/webhook-projection.md#checking-a-selected-destination),
safe mentions and an independent check of the
[required capabilities](../implementation/flagship-schemas/events-schema.md#permissioncapability-requirements).

### Scheduled event links after sync

An occurrence can exist without a Discord scheduled event. For a linked
occurrence, a deletion signal requests a [refresh](../docs/gateway-dispatch-scope.md).
It does not cancel the occurrence or dispatch a new Events action.

After an authorized, complete read, compare the selected guild's
[occurrence links](../implementation/flagship-schemas/events-schema.md)
with its [synced inventory](../crates/modules/src/events/references.rs).
Only positions with a missing Discord reference are returned. Discard
the result when the occurrence list changes. Missing, stale, partial,
ambiguous or cross-guild evidence withholds the entire report.

| Local check | Command |
| --- | --- |
| Optional links, exact identity, duplicates and freshness | `cargo test --locked -p tjarvis-modules --lib events::references::` |
| Compiled update and deletion routes, refresh plan and restored link | `cargo test --locked -p tjarvis-bot --test catalogue_dispatch event_reference_sync::` |

The caller supplies fresh configuration and sync evidence separately.
Live sync, status changes, persistence and customer-facing diagnostics
remain outside this check. Reminder delivery still needs its own checks.

### Channels for scheduled occurrences

After a scheduled event is created or updated, the
[channel check](../apps/bot/src/events.rs) looks up the changed event
in the current occurrence list. Each occurrence keeps its configured
channel. The gateway payload cannot redirect the check. An occurrence
without a configured channel is skipped.

- A complete, current inventory can distinguish a missing channel
  from a channel the bot cannot see.
- A partial or stale channel inventory requires a refresh. Unknown
  visibility requires a refresh for the affected channel.
- Stale occurrence configuration or a foreign or ambiguous binding
  withholds the whole result.
- The report uses positions in the original occurrence list. Discard it
  when the list changes. A visible channel grants no posting authority.

Run `cargo test --locked --offline -p tjarvis-bot --lib events::` and
`cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_channel_dispatch`.
The worker and gateway fixtures cover both supported events, permissions,
reused IDs in two guilds and missing grants. Deletion still requests sync
only. No occurrence is modified or message sent.

### Private signup counts

Preview the current going, maybe, declined and waitlisted totals for
one event occurrence. Follow the [RSVP schema](../implementation/flagship-schemas/events-schema.md)
and join each response to its own instance to establish the guild.
The caller must verify private access first, then supply a bounded,
complete read at one trusted instant. Only a confirmed empty read for
this occurrence produces zeroes. Withhold a missing or partial read.

| Check | Evidence |
| --- | --- |
| Current responses | Run `cargo test --locked -p tjarvis-modules --lib events::rsvps::`. Duplicate users, mixed occurrences or read times, unknown statuses and unsupported sources invalidate the entire result. |
| Private lookup | Run `cargo test --locked -p tjarvis-modules --test rsvp_check`. A due reminder grants no review access. A cancelled occurrence can retain responses without authorizing a reminder. Debug output hides totals. |

These counts cannot establish attendance, open seats or waitlist order.
No response is written, no member is promoted and no notification is sent.

### Preview your first RSVP

The [first response check](../crates/modules/src/events/first_signup.rs)
requires a current Events plan and two independent decisions for the
authenticated member, occurrence, time, answer and source. The first
authorizes this member's own signup. The second confirms open signups,
role restrictions, eligibility and approval for this response. The
caller must resolve capacity and queue policy before approving it.

Ask only for that member's current row. One complete, verified read for
the correct member must confirm **no existing response**. A missing read,
an ambiguous response or an existing answer stops the preview, even on
retry. A first signup cannot silently edit an earlier answer.

- Run `cargo test --locked --offline -p tjarvis-modules --test event_first_signup`
  for [scope, eligibility and absent-row checks](../crates/modules/tests/event_first_signup.rs).
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_first_access::`
  for the [worker plan and retry cases](../apps/bot/tests/fixtures/event_first_access.rs).

Source authentication, component routing, atomic signup and seat or
waitlist reservation still require integration. No response is written.

### Preview a change to your RSVP

The [offline change preview](../crates/modules/src/events/rsvp_change.rs)
compares one member's existing answer with a proposed answer for a single
scheduled occurrence. For example, changing **Maybe** to **Going** replaces
one response. Selecting **Going** again preserves its recorded source.
The preview cannot create a first signup or save a change.

Before lookup the platform must supply the authenticated member, guild,
occurrence and current read instant. Check Events activation, entitlement
and authority to change this member's own answer. Separately confirm that
signups are open, the member is eligible and this exact change and source
are allowed, including any capacity or queue restrictions. Never accept
these decisions from a submitted form.

- The default lookup requests only the member's row. It returns their
  previous and proposed answers without totals.
- A separate private review decision for the same member and snapshot
  allows a complete, bounded roster read. The [signup counter](#private-signup-counts)
  validates both sets. At most one response changes in memory. No roster
  leaves the check. A mismatched read scope withholds the result.
- Refresh change access, eligibility, any review access and the read on
  every retry. Reject a mismatch
  in the prior status, source or [stored update time](../implementation/flagship-schemas/events-schema.md)
  even when the requested answer already appears. Repeating a current
  answer leaves both counts unchanged.

The caller must withhold incomplete or ambiguous reads. A preview cannot
reserve a seat, change a waitlist, assign roles, close signups or emit a
receipt. Any future write still needs fresh checks and an atomic guard
against concurrent edits.

Run `cargo test --locked --offline -p tjarvis-modules --lib events::rsvp_change::`
and `cargo test --locked --offline -p tjarvis-modules --test event_rsvp_change`
for the [synthetic access, retry and privacy cases](../crates/modules/tests/event_rsvp_change.rs).

### Check RSVP access against the worker plan

The [bot entry point](../apps/bot/src/events.rs) previews an existing
member's own answer only. Supply a freshly compiled plan and the
independently verified current version for the trusted guild. Check that
the single unlocked Events entry agrees with all activation lists. A
newer version, a different guild or a contradictory list stops the read
before the callback. A positive plan cannot override a negative member
decision or supply missing eligibility.

Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_rsvp_access::`.
An active or trial fixture may request one member's row with **no** route
settings. Removing just its Events grant leaves other modules enabled
and still blocks the lookup. The compiled check shares the gateway's
[activation checks](../docs/compiled-gateway.md#routing-checks).
It registers no new Discord wire and assumes a trusted plan source.
Authentication, invalidation, actual interaction handling and atomic
writes remain open.

### Preview upcoming starts

Use [the worker preview](../apps/bot/src/events.rs) for a private list
of selected occurrences. Supply a bounded list of unique IDs, a UTC
interval starting no earlier than the observation time, and fresh
approval for the viewer on **every** occurrence. Check the guild,
current worker plan, paid Events access and all visibility restrictions
before the first detail read. A missing or ambiguous row withholds the
entire result. Repeat the checks after edits or a change of access.

Include only scheduled starts at or after the lower bound and before
both the upper bound and the rolling UTC anniversary. Use the stored
start after any edit. Return the original selection positions and times
in chronological order, keeping input order for ties. A valid list can
be empty. This preview cannot discover other events or publish a digest.

- Run `cargo test --locked --offline -p tjarvis-modules --test event_upcoming`
  for [time bounds, status and incomplete reads](../crates/modules/tests/event_upcoming.rs).
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_upcoming_access::`
  for [both team slots, revocation and restricted access](../apps/bot/tests/fixtures/event_upcoming_access.rs).

### Compare responses with capacity

Use the [organizer check](../apps/bot/src/events.rs) on a scheduled
occurrence. Check the current guild and worker version before reading.
Granting Events alone cannot open a roster. The editor also needs a
current paid entitlement, organizer authority and private totals access
for that occurrence. Recheck all three on every request.

Compare **Going** responses with the occurrence's recorded capacity.
For a limit of one, a Going and a Maybe yield **Equal**. A second
Going yields **Above**. A confirmed null limit yields **Unset**.
If the limit is unknown, the roster is incomplete or a row belongs to
another occurrence, withhold the comparison. This does not allocate
places, decide eligibility, predict attendance or promote a waitlist.

- Run `cargo test --locked --offline -p tjarvis-modules --test event_capacity`
  for [response and limit checks](../crates/modules/tests/event_capacity.rs).
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_capacity_access::`
  for [revocation, private permissions and the two team slots](../apps/bot/tests/fixtures/event_capacity_access.rs).

### Check an attendee role

Use the [worker plan check](../apps/bot/src/events.rs) before looking up
private attendance. Confirm the reviewer, guild, occurrence, attendee and
configured role independently. Require current Events access, the enabled
attendee-role setting, private review rights and the bot's typed
`discord.roles.manage` capability in this guild.

An RSVP, a promoted waitlist entry or permission to manage events cannot
establish attendance. Supply [verified attendance and role eligibility](../crates/modules/src/events/attendee_role.rs)
for that occurrence and recheck current membership, existing roles and
hierarchy. The bot must outrank the role. A ready result is private and
cannot assign or remove a role.

- Run `cargo test --locked --offline -p tjarvis-modules --test event_attendee_role`
  for [membership, eligibility and role checks](../crates/modules/tests/event_attendee_role.rs).
- Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch event_attendee_access::`
  for the [current grant and typed capability](../apps/bot/tests/fixtures/event_attendee_access.rs).

Attendance verification, assignment and removal policy, audit and safe
retry still need a separate integration review.

### Compare waitlist records

The [private waitlist comparison](../crates/modules/src/events/waitlist.rs)
checks the two [signup records](../implementation/flagship-schemas/events-schema.md)
for one occurrence. Before reading either set, verify access to both.
Supply complete, bounded responses and waitlist entries for the same
guild, occurrence and read instant. Confirm that an empty set really
belongs to this read. Withhold an incomplete set. A promotion recorded
after the read instant invalidates the entire comparison, even for an
entry with no matching response.

Each person with a waitlisted response or a recorded entry counts once.
The result distinguishes matches with and without a recorded promotion,
waitlisted responses with no entry and entries with no waitlisted
response. A change to another response can leave a historical entry.
These totals cannot establish priority, current membership in the queue,
open seats or eligibility for promotion.

| Check | Command |
| --- | --- |
| Paired records and invalid input | `cargo test --locked --offline -p tjarvis-modules --lib events::waitlist::` |
| Tenant isolation, refresh and historical promotions | `cargo test --locked --offline -p tjarvis-modules --test event_waitlist` |

Keep the counts private. The comparison never repairs records, sends
messages or changes a signup. Refresh both sets together on a retry.

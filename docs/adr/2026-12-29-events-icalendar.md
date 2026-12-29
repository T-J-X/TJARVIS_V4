# Events iCalendar file preview

## Status

Proposed. **Blocked pending TJX approval.** The [decision process](../../implementation/18-architecture-decision-records.md)
applies before any file support becomes a product contract. This proposal
and its isolated test confer no permission to ship an importer or exporter.

## Context

TJX requested [iCalendar import and export](../../research/02-competitor-gap-analysis.md#calendars).
The [Events schema](../../implementation/flagship-schemas/events-schema.md)
defines guild instances, reminders and Google integrations. It leaves
external calendar identity, field release and review authority unresolved.
An exported file can be copied beyond the original audience.

## Decision proposed for review

Start with one scheduled UTC occurrence. Require current Events activation,
paid coverage and a separate decision for the actor, guild, occurrence,
revision, approved fields and operation. Verify a unique, independently
known external UID binding before reading the selected record or file.
An incoming UID cannot select a tenant, authorize a read or prove authorship.

The [test-only prototype](../../crates/modules/tests/event_calendar_preview.rs)
uses the two [reset examples](../../modules/07-events.md#check-two-teams-around-reset).
It projects only an opaque synthetic UID, UTC revision stamp, UTC start,
optional exclusive end and approved sample summary. The preview accepts
a matching event for private review. It cannot create, update or cancel
an event. A changed or ambiguous selection withholds the result.

The fixture exercises a narrow RFC 5545 subset (§§3.1, 3.3.5, 3.3.11,
3.6.1 and 3.8). Its limits apply only to these tests.

- One UTF-8 calendar, one event, fixed envelope, 2,048 bytes maximum,
  11 logical lines maximum and CRLF physical lines up to 75 octets.
  Folds preserve UTF-8 boundaries. Text escapes punctuation and newlines.
- UTC whole seconds in 1970–9999. No floating dates, leap seconds,
  recurrence rules, exceptions or time zone components.
- Two synthetic summaries only. Unknown or duplicate fields, parameters,
  participants, links, attachments, alarms and additional components fail
  closed. Neither operation resolves an external reference.

## Alternatives considered

- Keep the existing private workshop while choosing a maintained parser
  and reviewing interoperability with independent calendar clients.
- Consider a wider import format separately. New occurrences, changed
  dates and series exceptions need explicit review and conflict handling.
  Subscription feeds and Google authorization require separate decisions.

## Consequences and approval

The fixture tests an exchange without exposing a public route or changing
Events, billing, storage, workers or Discord. Its fixed producer and field
set exclude many valid calendars. No client compatibility is established.

Before implementation, TJX and the platform owner must decide who may
export which fields, which paid grant covers each action, how external
identities and revisions survive edits, and how to handle new or stale
files. Review API and dashboard confirmation, audience privacy, audit,
retention, parser limits and UID ownership before any persistence or job.

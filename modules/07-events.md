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
The scheduler, late-delivery policy, recurrence, editor, calendar sync and
actual sends remain outside this review.

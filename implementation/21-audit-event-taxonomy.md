# Audit Event Taxonomy

## Purpose

With 34 launch modules, audit events must be consistent. Modules may not invent arbitrary event names.

## Event Name Format

```txt
category.action
```

Examples:

```txt
module.enabled
config.published
ticket.closed
translation.loop_blocked
```

## Core Categories

```txt
module
config
permission
entitlement
discord
webhook
auth
access
billing
job
security
moderation
ticket
event
translation
application
invite
verification
analytics
cross_server
economy
dynamic_channel
```

## Required Common Events

```txt
module.enabled
module.disabled
module.feature_enabled
module.feature_disabled
module.kill_switch_activated
module.kill_switch_lifted

config.draft_saved
config.validation_failed
config.published
config.rollback
config.broken_reference_detected

permission.missing
permission.restored
permission.role_hierarchy_failed
permission.intent_required

entitlement.denied
entitlement.trial_started
entitlement.expired
entitlement.founder_applied
entitlement.lifetime_active

discord.delivery_queued
discord.delivery_succeeded
discord.delivery_failed
discord.rate_limited

webhook.alias_created
webhook.alias_updated
webhook.alias_deleted
webhook.alias_used
webhook.alias_failed

job.enqueued
job.started
job.completed
job.failed
job.dead_lettered
```

## Module-Specific Events

### Tickets

```txt
ticket.panel_created
ticket.created
ticket.claimed
ticket.assigned
ticket.note_added
ticket.closed
ticket.reopened
ticket.transcript_generated
ticket.transcript_deleted
```

### Events

```txt
event.created
event.updated
event.deleted
event.series_created
event.instance_generated
event.rsvp_created
event.rsvp_cancelled
event.waitlist_joined
event.waitlist_promoted
event.reminder_sent
event.digest_sent
```

### Translations

```txt
translation.route_created
translation.route_updated
translation.route_disabled
translation.delivered
translation.failed
translation.retry_scheduled
translation.loop_blocked
translation.quota_exceeded
translation.throttled
```

### Moderation

```txt
moderation.action_created
moderation.action_reversed
moderation.infraction_added
moderation.infraction_cleared
moderation.rule_triggered
moderation.escalation_applied
```

### Cross-Server Alliance

```txt
cross_server.alliance_created
cross_server.server_join_requested
cross_server.server_join_approved
cross_server.relay_sent
cross_server.ban_sync_recommended
cross_server.ban_sync_applied
cross_server.emergency_disabled
```

## Audit Event Shape

```json
{
  "event_name": "ticket.closed",
  "guild_id": "123",
  "module_id": "tickets",
  "actor_user_id": "456",
  "target_type": "ticket",
  "target_id": "ticket_abc",
  "severity": "info",
  "sensitive": false,
  "metadata": {},
  "created_at": "2026-07-05T00:00:00Z"
}
```

## Storage Rules

- Sensitive audit events must be role-gated in the dashboard.
- Do not store full message content unless the module's retention policy explicitly allows it.
- Audit events must include `guild_id` unless the event is truly platform-global.

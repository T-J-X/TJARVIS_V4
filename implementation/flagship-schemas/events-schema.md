# Events Studio Implementation Schema

Events is flagship. It must compete with specialist event bots.

## Tables

```sql
CREATE TABLE event_series (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  title TEXT NOT NULL,
  description TEXT,
  timezone TEXT NOT NULL DEFAULT 'UTC',
  recurrence_rule TEXT,
  created_by_user_id TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'active',
  config JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE event_instances (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  series_id UUID REFERENCES event_series(id) ON DELETE SET NULL,
  discord_scheduled_event_id TEXT,
  title TEXT NOT NULL,
  description TEXT,
  start_at TIMESTAMPTZ NOT NULL,
  end_at TIMESTAMPTZ,
  timezone TEXT NOT NULL,
  channel_id TEXT,
  capacity INTEGER,
  status TEXT NOT NULL DEFAULT 'draft', -- draft | scheduled | live | cancelled | completed
  preview_payload JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_event_instances_guild_start ON event_instances(guild_id, start_at);

CREATE TABLE event_rsvps (
  event_instance_id UUID NOT NULL REFERENCES event_instances(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL,
  status TEXT NOT NULL, -- going | maybe | declined | waitlisted
  source TEXT NOT NULL, -- dashboard | discord_button | slash_command
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (event_instance_id, user_id)
);

CREATE TABLE event_waitlist_entries (
  event_instance_id UUID NOT NULL REFERENCES event_instances(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL,
  position INTEGER NOT NULL,
  promoted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (event_instance_id, user_id)
);

CREATE TABLE event_reminders (
  id UUID PRIMARY KEY,
  event_instance_id UUID NOT NULL REFERENCES event_instances(id) ON DELETE CASCADE,
  offset_minutes INTEGER NOT NULL,
  target_channel_id TEXT,
  message_template TEXT,
  status TEXT NOT NULL DEFAULT 'scheduled',
  scheduled_at TIMESTAMPTZ NOT NULL,
  sent_at TIMESTAMPTZ,
  idempotency_key TEXT UNIQUE NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE calendar_integrations (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  provider TEXT NOT NULL, -- google
  connected_by_user_id TEXT NOT NULL,
  encrypted_token_ref TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'active',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Recurrence expansion

- Store recurrence as RFC5545 RRULE string.
- Expand only a rolling window: now - 30 days to now + 12 months.
- Never pre-generate unbounded infinite events.
- Instance edits can detach from series.

## Discord preview

Preview renderer must output:

- scheduled event card preview
- event-channel one-liner preview
- signup panel preview
- reminder preview
- waitlist state preview

## Permission/capability requirements

- `discord.events.create`
- `discord.events.manage`
- `discord.messages.send`
- `discord.roles.manage` only when attendee roles enabled
- `discord.webhooks.manage` only when using webhook alias posting

## Jobs

- reminder delivery
- event start/end state updates
- recurring expansion
- digest creation
- waitlist promotion
- calendar sync

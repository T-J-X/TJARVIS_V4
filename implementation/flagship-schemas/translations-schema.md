# Translations & Language Mesh Implementation Schema

Translations is flagship and cost-sensitive. Meter from day one.

## Tables

```sql
CREATE TABLE translation_routes (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  mode TEXT NOT NULL, -- single | bidirectional | mesh
  source_channel_id TEXT NOT NULL,
  target_channel_id TEXT NOT NULL,
  source_language TEXT,
  target_language TEXT NOT NULL,
  display_mode TEXT NOT NULL DEFAULT 'embedded', -- embedded | webhook_native
  webhook_alias_id UUID,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE(guild_id, source_channel_id, target_channel_id, target_language)
);

CREATE INDEX idx_translation_routes_source ON translation_routes(guild_id, source_channel_id) WHERE enabled = true;

CREATE TABLE translation_mesh_nodes (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  mesh_id UUID NOT NULL,
  channel_id TEXT NOT NULL,
  language TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  UNIQUE(mesh_id, channel_id)
);

CREATE TABLE translation_message_map (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  route_id UUID,
  mesh_id UUID,
  source_message_id TEXT NOT NULL,
  source_channel_id TEXT NOT NULL,
  target_message_id TEXT NOT NULL,
  target_channel_id TEXT NOT NULL,
  source_language TEXT,
  target_language TEXT NOT NULL,
  loop_key TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  expires_at TIMESTAMPTZ NOT NULL DEFAULT now() + interval '30 days',
  UNIQUE(loop_key, target_channel_id)
);

CREATE INDEX idx_translation_map_source ON translation_message_map(source_message_id, source_channel_id);

CREATE TABLE translation_delivery_attempts (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  route_id UUID,
  source_message_id TEXT NOT NULL,
  target_channel_id TEXT NOT NULL,
  character_count INTEGER NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  attempts INTEGER NOT NULL DEFAULT 0,
  last_error TEXT,
  idempotency_key TEXT UNIQUE NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE translation_usage_meter (
  guild_id TEXT NOT NULL,
  period_start DATE NOT NULL,
  route_id UUID,
  characters_translated BIGINT NOT NULL DEFAULT 0,
  messages_translated BIGINT NOT NULL DEFAULT 0,
  fanout_deliveries BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (guild_id, period_start, route_id)
);
```

## Loop prevention

Loop key:

```txt
sha256(guild_id + source_message_id + source_channel_id + mesh_or_route_id)
```

Translated messages must be marked in `translation_message_map` before dispatching downstream events where possible.

## Metering

Track:

- characters translated
- messages translated
- fanout deliveries
- route count
- mesh node count
- monthly quota
- burst limits
- per-guild throttle
- per-route throttle

Founder translations are commercially free but still subject to safety, queue, and infrastructure limits.

## Retention

- Do not store message content by default.
- Store message mappings for edit/delete/reaction sync with 30-day default retention.
- Store delivery errors for 30-90 days.

## Fallback without Message Content Intent

- Automatic channel mirroring disabled.
- Slash/modal translation still available.
- Manual translation command still available.
- Dashboard shows required-intent warning for mesh/native automatic mode.

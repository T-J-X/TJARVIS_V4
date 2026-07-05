# Gateway Sharding Contract

TJARVIS uses Twilight for Discord Gateway connections, but sharding behavior must still be explicitly owned by platform code.

## Goals

- Stable gateway sessions.
- Controlled identify/resume behavior.
- Guild-to-shard routing known by API, worker, and bot.
- Cross-shard cache invalidation.
- Backpressure instead of memory blowups.

## Shard calculation

- Use Discord Get Gateway Bot recommended shard count as baseline.
- Allow manual override for staging/dev.
- Store active shard plan in DB.

```sql
CREATE TABLE gateway_shard_plans (
  id UUID PRIMARY KEY,
  shard_count INTEGER NOT NULL,
  source TEXT NOT NULL, -- discord_recommended | manual | autoscale
  active BOOLEAN NOT NULL DEFAULT false,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE gateway_shard_state (
  shard_id INTEGER PRIMARY KEY,
  shard_count INTEGER NOT NULL,
  owner_instance_id TEXT,
  status TEXT NOT NULL, -- starting | ready | resuming | reconnecting | dead
  session_id TEXT,
  resume_gateway_url TEXT,
  last_sequence BIGINT,
  last_heartbeat_ack_at TIMESTAMPTZ,
  last_event_at TIMESTAMPTZ,
  guild_count INTEGER NOT NULL DEFAULT 0,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Guild-to-shard routing

Use Discord shard formula:

```txt
guild_shard_id = (guild_id >> 22) % shard_count
```

Store compiled runtime config by guild and route events only to modules enabled for that guild.

## Reconnect/resume policy

- Cache `session_id`, `resume_gateway_url`, and latest sequence per shard.
- On disconnect, attempt Resume when Discord close code/opcode allows it.
- On invalid session, re-identify with jitter.
- Respect identify concurrency limits from Discord gateway session start limit.
- If heartbeat ACK missing, close and reconnect shard.

## Backpressure

Every shard has bounded queues:

```txt
Gateway receive queue
Normalized event queue
Module dispatch queue
Discord write/outbox queue
```

If backpressure threshold is exceeded:

1. Stop non-critical module dispatch first.
2. Degrade analytics/log fanout next.
3. Never drop moderation safety actions without explicit dead-letter/audit.

## Cross-shard cache invalidation

Redis pub/sub channels:

```txt
runtime_config.invalidate.guild.{guild_id}
webhook_alias.invalidate.guild.{guild_id}
dashboard_access.invalidate.guild.{guild_id}
```

All shard workers subscribe and evict local cache for affected guilds.

## Module fallback by intent

Each module must declare:

```txt
required_intents
optional_intents
fallback_without_intent
```

Example: Translations without Message Content Intent disables automatic channel mirroring but can still support slash/modal translation.

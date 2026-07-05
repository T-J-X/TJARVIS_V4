# Rate Limit and Idempotency Contract

Discord writes must go through a central delivery layer. Modules do not call Discord REST directly except through approved platform clients.

## Required mechanics

- Per-route REST bucket tracking.
- Global rate-limit lock.
- Webhook delivery queue.
- Idempotency keys on every external side effect.
- Retry with exponential backoff + jitter.
- Dead-letter queue for poison jobs.
- Duplicate interaction handling.
- Exactly-once-ish moderation actions.

## Tables

```sql
CREATE TABLE discord_rest_buckets (
  bucket_key TEXT PRIMARY KEY,
  route_template TEXT NOT NULL,
  remaining INTEGER,
  reset_at TIMESTAMPTZ,
  global_limited_until TIMESTAMPTZ,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE discord_delivery_attempts (
  id UUID PRIMARY KEY,
  guild_id TEXT,
  module_id TEXT NOT NULL,
  delivery_type TEXT NOT NULL, -- rest | webhook | interaction_response
  route_key TEXT,
  target_id TEXT,
  payload_hash TEXT NOT NULL,
  idempotency_key TEXT UNIQUE NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  attempts INTEGER NOT NULL DEFAULT 0,
  last_error TEXT,
  next_attempt_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE interaction_dedupes (
  interaction_id TEXT PRIMARY KEY,
  guild_id TEXT,
  user_id TEXT,
  command_name TEXT,
  status TEXT NOT NULL,
  first_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  completed_at TIMESTAMPTZ
);
```

## Idempotency key patterns

```txt
moderation:{guild_id}:{action}:{target_user_id}:{case_id}
ticket:create:{guild_id}:{panel_id}:{user_id}:{nonce}
event:reminder:{event_instance_id}:{offset_minutes}
translation:deliver:{source_message_id}:{target_channel_id}:{route_id}
sticky:repost:{guild_id}:{channel_id}:{sticky_id}:{window_start}
dynamic_channel:update:{guild_id}:{channel_id}:{template_hash}:{bucket_time}
```

## Retry policy

- 429: respect Discord reset headers; do not guess.
- 5xx: retry with exponential backoff and jitter.
- 4xx permission errors: mark failed and surface health issue; do not retry indefinitely.
- Unknown network failure: retry up to configured max, then dead-letter.

## Moderation action safety

Moderation actions must be idempotent and auditable. A duplicated `/ban` retry must not create duplicate infractions or duplicate case numbers.

## Webhook delivery

Webhook sends must include:

- alias/webhook identity id
- target channel id
- payload hash
- source module id
- idempotency key
- delivery attempts

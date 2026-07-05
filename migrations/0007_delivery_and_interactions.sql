CREATE TABLE discord_delivery_attempts (
    delivery_attempt_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    outbox_event_id TEXT REFERENCES outbox_events(outbox_event_id) ON DELETE CASCADE,
    webhook_alias_id TEXT REFERENCES webhook_aliases(webhook_alias_id) ON DELETE SET NULL,
    delivery_type TEXT NOT NULL,
    route_key TEXT,
    target_id TEXT,
    payload_hash TEXT NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    delivery_status TEXT NOT NULL CHECK (delivery_status IN ('pending', 'sending', 'success', 'failed', 'retry')),
    attempt_count INTEGER NOT NULL DEFAULT 1 CHECK (attempt_count > 0),
    last_attempt_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE interaction_dedupes (
    interaction_dedup_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    interaction_id TEXT NOT NULL,
    dedupe_key TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (guild_id, dedupe_key),
    UNIQUE (guild_id, interaction_id)
);

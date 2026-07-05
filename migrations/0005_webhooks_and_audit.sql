CREATE TABLE webhook_aliases (
    webhook_alias_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    alias_name TEXT NOT NULL,
    target_channel_id TEXT NOT NULL,
    provider TEXT NOT NULL DEFAULT 'discord_webhook',
    provider_ref_id TEXT NOT NULL,
    secret_ref TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (guild_id, alias_name),
    UNIQUE (guild_id, provider, provider_ref_id)
);

CREATE TABLE audit_logs (
    audit_log_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    actor_user_id TEXT REFERENCES users(user_id) ON DELETE SET NULL,
    event_type TEXT NOT NULL,
    event_name TEXT NOT NULL,
    event_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

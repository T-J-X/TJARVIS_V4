CREATE TABLE runtime_config_versions (
    runtime_config_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    version BIGINT NOT NULL CHECK (version > 0),
    compiled_config JSONB NOT NULL,
    config_hash TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT FALSE,
    published_by_user_id TEXT,
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (guild_id, version)
);

CREATE UNIQUE INDEX uq_runtime_config_one_active_per_guild
    ON runtime_config_versions (guild_id)
    WHERE active = TRUE;

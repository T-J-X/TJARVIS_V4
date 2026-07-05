CREATE TABLE setup_states (
    guild_id TEXT PRIMARY KEY REFERENCES guilds(guild_id) ON DELETE CASCADE,
    first_run BOOLEAN NOT NULL,
    state TEXT NOT NULL,
    last_ready_step TEXT,
    observed_at TIMESTAMPTZ
);

CREATE TABLE entitlements (
    entitlement_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    module_id TEXT NOT NULL,
    entitlement_type TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('active', 'trial', 'expired', 'revoked')) DEFAULT 'active',
    starts_at TIMESTAMPTZ,
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX uq_active_entitlements_module_type
    ON entitlements (guild_id, module_id, entitlement_type)
    WHERE state IN ('active', 'trial');

CREATE TABLE entitlement_assignments (
    entitlement_assignment_id TEXT PRIMARY KEY,
    entitlement_id TEXT NOT NULL REFERENCES entitlements(entitlement_id) ON DELETE CASCADE,
    guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
    subject_id TEXT NOT NULL,
    subject_type TEXT NOT NULL DEFAULT 'user' CHECK (subject_type IN ('user', 'role')),
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (guild_id, entitlement_id, subject_id)
);

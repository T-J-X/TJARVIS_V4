# Cross-Server Alliance Tools — Deep Schema and Workflow

## Data Classification

- alliance config: internal_config
- cross-server moderation actions: moderation_sensitive
- relay messages: operational_metadata / user_generated_content depending retention

## Tables

```sql
CREATE TABLE alliances (
  id UUID PRIMARY KEY,
  name TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('active','disabled','archived')),
  created_by_guild_id TEXT NOT NULL,
  created_by_user_id TEXT NOT NULL,
  join_code_hash TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE alliance_memberships (
  alliance_id UUID NOT NULL REFERENCES alliances(id) ON DELETE CASCADE,
  guild_id TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('pending','active','suspended','left','removed')),
  approved_by_user_id TEXT,
  feature_policy JSONB NOT NULL DEFAULT '{}'::jsonb,
  joined_at TIMESTAMPTZ,
  PRIMARY KEY (alliance_id, guild_id)
);

CREATE TABLE alliance_actions (
  id UUID PRIMARY KEY,
  alliance_id UUID NOT NULL REFERENCES alliances(id),
  source_guild_id TEXT NOT NULL,
  target_guild_id TEXT,
  action_type TEXT NOT NULL CHECK (action_type IN ('relay','ban_sync_recommendation','ban_sync_applied','registry_update','emergency_disable')),
  status TEXT NOT NULL CHECK (status IN ('pending','approved','rejected','applied','failed')),
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by_user_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Abuse Controls

- mutual consent required
- join code required
- per-server opt-in per feature
- ban sync defaults to review/recommendation mode
- all relays include provenance metadata
- emergency disable per server and per alliance
- per-alliance rate limits
- full audit trail

## Ban Sync Modes

```txt
observe_only
recommend_action
require_approval
auto_enforce
```

Default: `recommend_action`.

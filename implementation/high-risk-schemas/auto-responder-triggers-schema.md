# Auto-Responder & Triggers — Deep Schema and Workflow

## Data Classification

- trigger config: internal_config
- trigger logs: operational_metadata
- regex patterns: internal_config with abuse review

## Tables

```sql
CREATE TABLE trigger_groups (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  name TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE triggers (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  group_id UUID REFERENCES trigger_groups(id) ON DELETE SET NULL,
  trigger_type TEXT NOT NULL CHECK (trigger_type IN ('exact','contains','starts_with','ends_with','regex')),
  pattern TEXT NOT NULL,
  response_type TEXT NOT NULL CHECK (response_type IN ('text','embed','reaction','dm','delete','tag')),
  response_payload JSONB NOT NULL,
  conditions JSONB NOT NULL DEFAULT '{}'::jsonb,
  cooldown_seconds INTEGER NOT NULL DEFAULT 0,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_triggers_guild_enabled ON triggers (guild_id, enabled);

CREATE TABLE trigger_fires (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  trigger_id UUID NOT NULL REFERENCES triggers(id),
  user_id TEXT,
  channel_id TEXT,
  action_taken TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Safety Rules

- regex marked advanced
- regex must be timeout-protected
- cooldowns required for DM/delete actions
- ignore bots/webhooks unless explicitly enabled
- disabled module path must short-circuit before content evaluation

## Intent Fallback

Without Message Content Intent:

- slash-triggered responses still work
- keyword/pattern automatic triggers disabled
- dashboard shows `intent_required`

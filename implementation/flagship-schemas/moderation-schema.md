# Moderation & Auto-Mod Implementation Schema

Moderation must be reliable, fast, and safe. It must prefer correctness over flash.

## Tables

```sql
CREATE TABLE moderation_cases (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  case_number BIGINT NOT NULL,
  target_user_id TEXT NOT NULL,
  actor_user_id TEXT,
  action TEXT NOT NULL, -- warn | mute | kick | ban | tempban | timeout | delete
  reason TEXT,
  status TEXT NOT NULL DEFAULT 'active',
  expires_at TIMESTAMPTZ,
  idempotency_key TEXT UNIQUE NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE(guild_id, case_number)
);

CREATE TABLE moderation_rules (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  name TEXT NOT NULL,
  rule_type TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  conditions JSONB NOT NULL,
  actions JSONB NOT NULL,
  escalation_policy_id UUID,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE moderation_infractions (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  case_id UUID REFERENCES moderation_cases(id) ON DELETE SET NULL,
  points INTEGER NOT NULL DEFAULT 1,
  reason TEXT,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_infractions_user_time ON moderation_infractions(guild_id, user_id, created_at DESC);

CREATE TABLE moderation_escalation_policies (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  name TEXT NOT NULL,
  window_minutes INTEGER NOT NULL,
  steps JSONB NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Rule builder shape

```json
{
  "conditions": [
    { "type": "excessive_mentions", "threshold": 5, "window_seconds": 10 }
  ],
  "actions": [
    { "type": "delete_message" },
    { "type": "warn", "points": 1 },
    { "type": "timeout", "duration_minutes": 10 }
  ]
}
```

## Safety rules

- Do not let AI make final moderation decisions in launch core.
- Every irreversible action requires audit entry.
- Repeated delivery must not duplicate cases.
- Permission/role hierarchy scanner must run before enabling role/mute/ban workflows.

## Fallback without Message Content Intent

- Manual commands still work.
- Discord native AutoMod integration can still be configured where available.
- Custom word/regex/link content scanning is disabled or degraded.

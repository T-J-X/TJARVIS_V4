# Invite Tracking & Rewards — Deep Schema and Workflow

## Data Classification

- invite metadata: operational_metadata
- inviter/member relations: personal_data
- fraud signals: moderation_sensitive

## Tables

```sql
CREATE TABLE invite_snapshots (
  guild_id TEXT NOT NULL,
  invite_code TEXT NOT NULL,
  inviter_user_id TEXT,
  uses INTEGER NOT NULL DEFAULT 0,
  max_uses INTEGER,
  expires_at TIMESTAMPTZ,
  last_synced_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (guild_id, invite_code)
);

CREATE TABLE invite_attributions (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  joined_user_id TEXT NOT NULL,
  inviter_user_id TEXT,
  invite_code TEXT,
  attribution_confidence TEXT NOT NULL CHECK (attribution_confidence IN ('exact','inferred','unknown')),
  status TEXT NOT NULL CHECK (status IN ('pending_retention','credited','reversed','expired','fake_suspected')),
  retention_until TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (guild_id, joined_user_id)
);

CREATE TABLE invite_reward_rules (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  threshold INTEGER NOT NULL,
  reward_type TEXT NOT NULL CHECK (reward_type IN ('role','xp','economy','announcement')),
  reward_payload JSONB NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Workflow

- Sync invites before and after join where possible.
- Attribute join to invite by usage delta.
- Do not credit immediately.
- Wait retention window.
- Reverse credit if user leaves early.
- Apply reward only after verification pass if verification module enabled.

## Abuse Controls

- retention window required for rewards
- fake invite detection
- leaderboard reset audit
- reward role hierarchy check

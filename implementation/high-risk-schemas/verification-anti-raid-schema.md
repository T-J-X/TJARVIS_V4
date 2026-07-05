# Verification & Anti-Raid — Deep Schema and Workflow

## Data Classification

- verification config: internal_config
- join events/risk score: moderation_sensitive
- captcha/Q&A attempts: personal_data / moderation_sensitive
- lockdown actions: security_sensitive

## Tables

```sql
CREATE TABLE verification_configs (
  guild_id TEXT PRIMARY KEY,
  enabled BOOLEAN NOT NULL DEFAULT false,
  gate_mode TEXT NOT NULL CHECK (gate_mode IN ('button','reaction','captcha','question','multi_step')),
  holding_role_id TEXT,
  verified_role_id TEXT,
  welcome_channel_id TEXT,
  mod_alert_channel_id TEXT,
  require_account_age_days INTEGER NOT NULL DEFAULT 0,
  require_avatar BOOLEAN NOT NULL DEFAULT false,
  join_rate_window_seconds INTEGER NOT NULL DEFAULT 60,
  join_rate_threshold INTEGER NOT NULL DEFAULT 10,
  lockdown_enabled BOOLEAN NOT NULL DEFAULT false,
  config JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE verification_attempts (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('pending','passed','failed','expired','quarantined')),
  method TEXT NOT NULL,
  risk_score INTEGER NOT NULL DEFAULT 0,
  failure_reason TEXT,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_verification_attempts_guild_user ON verification_attempts (guild_id, user_id, created_at DESC);

CREATE TABLE anti_raid_events (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT,
  event_type TEXT NOT NULL CHECK (event_type IN ('join','threshold_exceeded','lockdown_started','lockdown_lifted','quarantine','reject')),
  risk_score INTEGER,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_anti_raid_events_guild_time ON anti_raid_events (guild_id, created_at DESC);
```

## Workflow

1. Guild member joins.
2. Runtime config evaluates anti-raid thresholds.
3. If threshold exceeded, apply configured lockdown/quarantine mode.
4. Verification attempt created.
5. User completes gate.
6. Bot grants verified role only if role hierarchy check passes.
7. Audit events emitted.

## Fallbacks

Without privileged member intent:

- join automation disabled
- dashboard shows `intent_required`
- manual verification panels may still work for users who click/interact

## Abuse Controls

- per-user attempt throttle
- per-guild join-rate throttle
- emergency lockdown lift button for owner/admin
- all rejects/quarantines must be auditable

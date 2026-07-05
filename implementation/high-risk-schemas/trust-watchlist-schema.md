# Trust & Watchlist System — Deep Schema and Workflow

## Data Classification

- trust scores: moderation_sensitive
- watchlist reasons: moderation_sensitive
- scam detections: security_sensitive

## Tables

```sql
CREATE TABLE member_trust_profiles (
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  trust_score INTEGER NOT NULL DEFAULT 0,
  trust_band TEXT NOT NULL CHECK (trust_band IN ('new','low','normal','trusted','restricted')),
  last_recalculated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  signals JSONB NOT NULL DEFAULT '{}'::jsonb,
  PRIMARY KEY (guild_id, user_id)
);

CREATE TABLE watchlist_entries (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  reason TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('active','expired','removed')),
  expires_at TIMESTAMPTZ,
  created_by_user_id TEXT NOT NULL,
  removed_by_user_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE scam_link_detections (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  message_id TEXT NOT NULL,
  url_hash TEXT NOT NULL,
  source TEXT NOT NULL,
  action_taken TEXT NOT NULL CHECK (action_taken IN ('none','flagged','deleted','warned','muted')),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Safety Rules

- Watchlist visibility is restricted to authorised roles only.
- Trust score must not be visible to normal members.
- Trust score must not be trivially farmable through spam volume.
- Automated actions from trust score require explicit admin opt-in.
- Founder access does not bypass abuse controls.

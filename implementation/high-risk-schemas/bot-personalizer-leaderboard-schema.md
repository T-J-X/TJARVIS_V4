# Bot Personalizer & Leaderboard — Deep Schema and Workflow

## Data Classification

- alias config: internal_config
- custom bot tokens: secret_material
- leaderboard vanity URL: public_config

## Tables

```sql
CREATE TABLE bot_personalizer_configs (
  guild_id TEXT PRIMARY KEY,
  enabled BOOLEAN NOT NULL DEFAULT false,
  display_name TEXT,
  avatar_asset_id UUID,
  custom_prefix TEXT,
  custom_bot_token_encrypted TEXT,
  token_last_rotated_at TIMESTAMPTZ,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE leaderboard_vanity_urls (
  guild_id TEXT PRIMARY KEY,
  slug TEXT NOT NULL UNIQUE,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Security Rules

- never show stored token again after submission
- encrypt token at rest
- redact in logs/errors
- token workflow requires Owner/Admin + sensitive permission
- custom bot runtime must be isolated from core bot token

## Alias Integration

Prefer platform Webhook Alias Manager for presentation where possible instead of custom bot token complexity.

# Dynamic Channel Names — Deep Schema and Workflow

## Data Classification

- templates/config: internal_config
- external API responses: operational_metadata, avoid storing raw payloads long term

## Tables

```sql
CREATE TABLE dynamic_channel_templates (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  template TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  min_refresh_seconds INTEGER NOT NULL DEFAULT 600 CHECK (min_refresh_seconds >= 600),
  data_sources JSONB NOT NULL DEFAULT '[]'::jsonb,
  fallback_value TEXT,
  last_rendered_name TEXT,
  last_updated_at TIMESTAMPTZ,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (guild_id, channel_id)
);

CREATE TABLE dynamic_channel_update_attempts (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  template_id UUID NOT NULL REFERENCES dynamic_channel_templates(id) ON DELETE CASCADE,
  status TEXT NOT NULL CHECK (status IN ('queued','skipped','succeeded','failed','rate_limited')),
  rendered_name TEXT,
  error_code TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Rate Limit Rules

- minimum refresh interval: 10 minutes
- never update channel name if rendered value is unchanged
- use queue/idempotency key per channel/template/time window
- show realistic cadence in dashboard

## Preview

Dashboard must render template preview before publish.

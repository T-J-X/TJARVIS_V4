# Activity & Audit Logging — Deep Schema and Workflow

## Purpose

Provide consistent, searchable staff logs without storing unnecessary message content forever.

## Data Classification

- log config: internal_config
- log event metadata: operational_metadata
- deleted/edited message content: sensitive_user_content if retained
- moderation logs: moderation_sensitive

## Tables

```sql
CREATE TABLE audit_log_configs (
  guild_id TEXT PRIMARY KEY,
  enabled BOOLEAN NOT NULL DEFAULT false,
  default_log_channel_id TEXT,
  retention_days INTEGER NOT NULL DEFAULT 90,
  retain_message_content BOOLEAN NOT NULL DEFAULT false,
  categories JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audit_events (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  module_id TEXT,
  event_name TEXT NOT NULL,
  actor_user_id TEXT,
  target_type TEXT,
  target_id TEXT,
  severity TEXT NOT NULL CHECK (severity IN ('debug','info','warning','error','critical')),
  sensitive BOOLEAN NOT NULL DEFAULT false,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_audit_events_guild_time ON audit_events (guild_id, created_at DESC);
CREATE INDEX idx_audit_events_guild_event ON audit_events (guild_id, event_name, created_at DESC);
```

## Workflow

- Platform emits structured audit events.
- Logging module decides whether to post staff embeds to Discord.
- Content retention follows guild config and global data policy.
- Retention job deletes old events or strips sensitive metadata as configured.

## Required Taxonomy

All event names must come from `implementation/21-audit-event-taxonomy.md`.

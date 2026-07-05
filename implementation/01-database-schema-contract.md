# Database Schema Contract

PostgreSQL is the source of truth. Redis is cache/coordination only.

## Migration rules

- Use forward-only SQL migrations with timestamped names: `YYYYMMDDHHMM__description.sql`.
- Every table must include `created_at` and `updated_at` unless append-only.
- Every tenant-scoped table must include `guild_id` where relevant.
- Every Discord object reference must be stored as text/snowflake string, not integer.
- Use JSONB only for flexible config; hot query fields must be typed columns.
- Every JSONB column must have a documented shape.
- No table should store raw webhook tokens or bot tokens in plaintext.
- Use partial indexes for active rows.
- Use idempotency keys for side-effect tables.

## Core tables

```sql
CREATE TABLE users (
  user_id TEXT PRIMARY KEY,
  discord_user_id TEXT UNIQUE NOT NULL,
  username TEXT,
  global_name TEXT,
  avatar_hash TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE guilds (
  guild_id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  icon_hash TEXT,
  owner_id TEXT,
  preferred_locale TEXT,
  raw JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE bot_installations (
  guild_id TEXT PRIMARY KEY REFERENCES guilds(guild_id) ON DELETE CASCADE,
  installed_by_user_id TEXT,
  setup_status TEXT NOT NULL DEFAULT 'pending',
  setup_completed_at TIMESTAMPTZ,
  first_configured_by_user_id TEXT,
  bot_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Module state

```sql
CREATE TABLE guild_modules (
  guild_id TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE,
  module_id TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT false,
  live_mode BOOLEAN NOT NULL DEFAULT false,
  status TEXT NOT NULL DEFAULT 'disabled', -- disabled | draft | live | needs_setup | error
  config_version BIGINT NOT NULL DEFAULT 0,
  enabled_by_user_id TEXT,
  updated_by_user_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (guild_id, module_id)
);

CREATE INDEX idx_guild_modules_live ON guild_modules(guild_id, module_id) WHERE enabled = true AND live_mode = true;

CREATE TABLE module_settings (
  guild_id TEXT NOT NULL,
  module_id TEXT NOT NULL,
  config_json JSONB NOT NULL DEFAULT '{}'::jsonb,
  schema_version INTEGER NOT NULL DEFAULT 1,
  draft BOOLEAN NOT NULL DEFAULT true,
  updated_by_user_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (guild_id, module_id, draft)
);
```

## Runtime config versions

```sql
CREATE TABLE runtime_config_versions (
  guild_id TEXT NOT NULL,
  version BIGINT NOT NULL,
  compiled_config JSONB NOT NULL,
  config_hash TEXT NOT NULL,
  published_by_user_id TEXT NOT NULL,
  published_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  active BOOLEAN NOT NULL DEFAULT false,
  PRIMARY KEY (guild_id, version)
);

CREATE UNIQUE INDEX idx_runtime_config_active ON runtime_config_versions(guild_id) WHERE active = true;
```

## Outbox/jobs

```sql
CREATE TABLE outbox_events (
  id UUID PRIMARY KEY,
  guild_id TEXT,
  event_type TEXT NOT NULL,
  aggregate_type TEXT NOT NULL,
  aggregate_id TEXT NOT NULL,
  payload JSONB NOT NULL,
  idempotency_key TEXT UNIQUE NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending', -- pending | processing | delivered | failed | dead
  attempts INTEGER NOT NULL DEFAULT 0,
  next_attempt_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_outbox_pending ON outbox_events(status, next_attempt_at) WHERE status IN ('pending','failed');

CREATE TABLE jobs (
  id UUID PRIMARY KEY,
  guild_id TEXT,
  module_id TEXT NOT NULL,
  job_type TEXT NOT NULL,
  schedule_at TIMESTAMPTZ NOT NULL,
  payload JSONB NOT NULL,
  idempotency_key TEXT UNIQUE NOT NULL,
  status TEXT NOT NULL DEFAULT 'scheduled',
  attempts INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_jobs_due ON jobs(status, schedule_at) WHERE status = 'scheduled';
```

## Audit logs

```sql
CREATE TABLE audit_logs (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  module_id TEXT,
  actor_user_id TEXT,
  target_user_id TEXT,
  action TEXT NOT NULL,
  source TEXT NOT NULL, -- dashboard | bot_command | job | system | webhook
  before_json JSONB,
  after_json JSONB,
  sensitive BOOLEAN NOT NULL DEFAULT false,
  retention_until TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_audit_guild_time ON audit_logs(guild_id, created_at DESC);
CREATE INDEX idx_audit_module_time ON audit_logs(guild_id, module_id, created_at DESC);
```

## Retention jobs

- Audit logs: default 90 days, sensitive logs configurable but never silently deleted before retention window.
- Translation content: not stored by default; mapping metadata default 30 days.
- Ticket transcripts: retained according to guild config; default indefinite until deletion/export policy is configured.
- Analytics raw events: default 30-90 days, rollups retained longer.

## v0.4 Enforcement Rules

### Status Constraints

Status fields must use check constraints or PostgreSQL enum types. Do not allow arbitrary status strings.

Example:

```sql
ALTER TABLE ticket_threads
ADD CONSTRAINT ticket_threads_status_check
CHECK (status IN ('open', 'claimed', 'pending', 'closed', 'archived'));
```

Required constrained statuses:

```txt
module enabled/live/draft states
entitlement states
job states
outbox delivery states
Discord delivery states
ticket states
event states
translation route states
application states
invite reward states
cross-server alliance states
```

### updated_at Strategy

Every mutable table must include:

```sql
created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
```

Use a standard trigger/function for `updated_at`. Contractors must not hand-roll inconsistent update behaviour.

### created_by / updated_by

Configuration and admin-action tables must include actor fields:

```txt
created_by_user_id
updated_by_user_id
```

If the action is automated, use a documented system actor value.

### Soft Delete Policy

Use `deleted_at` when:

- user-facing config may need restore
- audit history must preserve reference
- module state may be restored after trial/access changes

Hard delete is allowed for:

- short-lived cache rows
- expired queue rows after retention
- non-sensitive derived rollups

### Tenant Isolation

Every guild-scoped table must include `guild_id` and at least one tenant isolation test.

Forbidden:

```sql
SELECT * FROM ticket_threads WHERE id = $1;
```

Required:

```sql
SELECT * FROM ticket_threads WHERE guild_id = $1 AND id = $2;
```

### Migration Naming

Migration files must use:

```txt
YYYYMMDDHHMMSS_descriptive_name.sql
```

Examples:

```txt
20260705143000_create_ticket_threads.sql
20260705143500_add_translation_usage_meter.sql
```

CI must reject duplicate timestamps and non-descriptive migration names.

### PII/Data Classification

Every new table must document:

```txt
Data classification
Retention
Exportability
Deletion behaviour
Dashboard visibility
```

See `implementation/24-data-classification-policy.md`.

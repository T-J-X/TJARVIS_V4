# Feature Flag Contract

## Purpose

Feature flags allow staged rollout, beta access, founder/internal testing, kill switches, and risky module control without schema drift or ad-hoc booleans.

## Core Rules

- All flags must be defined in a central registry.
- Flags must have an owner, reason, scope, and expiry/review date.
- Temporary flags must not live forever.
- Kill switches must fail safe.
- Founder access does not bypass safety flags.

## Scopes

```txt
global
guild
module
feature
user
founder
internal
```

## Suggested Table

```sql
CREATE TABLE feature_flags (
  flag_key TEXT PRIMARY KEY,
  description TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('global','guild','module','feature','user','founder','internal')),
  default_enabled BOOLEAN NOT NULL DEFAULT false,
  rollout_percentage INTEGER CHECK (rollout_percentage BETWEEN 0 AND 100),
  owner TEXT NOT NULL,
  reason TEXT NOT NULL,
  expires_at TIMESTAMPTZ,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE feature_flag_overrides (
  flag_key TEXT NOT NULL REFERENCES feature_flags(flag_key) ON DELETE CASCADE,
  scope_type TEXT NOT NULL CHECK (scope_type IN ('guild','module','user','founder')),
  scope_id TEXT NOT NULL,
  enabled BOOLEAN NOT NULL,
  reason TEXT NOT NULL,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (flag_key, scope_type, scope_id)
);
```

## Required Launch Flags

```txt
music.roadmap_only
translations.mesh.enabled
translations.native_webhook.enabled
cross_server_alliance.enabled
cross_server_alliance.auto_enforce_bans
advanced_economy.marketplace.enabled
trust_watchlist.enabled
founder_access.enabled
runtime_config.diff_publish
```

## Kill Switches

Each high-risk module must define a kill switch that disables side effects while preserving configuration.

Example:

```txt
translation.delivery.kill_switch = true
```

Effect:

- routes stay configured
- no translated messages are sent
- dashboard shows degraded state
- audit event `module.kill_switch_activated` emitted

# 11 — Data Model

## Core tables

```txt
users
discord_accounts
guilds
guild_sync_state
discord_roles_cache
discord_channels_cache
discord_events_cache
discord_webhooks_cache
module_catalog
guild_modules
module_settings
module_feature_flags
entitlements
subscriptions
trial_entitlements
founder_accounts
founder_server_entitlements
dashboard_access_rules
dashboard_access_permissions
audit_logs
jobs
job_runs
outbox_events
webhook_deliveries
analytics_events
analytics_rollups
```

## Config rule

Use typed tables for hot queries and JSONB for flexible module config.

## Runtime config

Raw settings compile into one guild runtime config blob stored in Postgres, Redis, and bot memory.

# Discord Capability Policy

Modules must depend on TJARVIS capability keys, not hardcoded Discord permission names.

## Why

Discord permissions evolve. TJARVIS must support permission-policy versioning so a module can ask for `discord.events.create` instead of directly assuming a specific permission forever.

## Tables

```sql
CREATE TABLE discord_permission_policies (
  policy_version INTEGER PRIMARY KEY,
  discord_api_version TEXT NOT NULL,
  active BOOLEAN NOT NULL DEFAULT false,
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE discord_permission_capabilities (
  policy_version INTEGER NOT NULL REFERENCES discord_permission_policies(policy_version),
  capability_key TEXT NOT NULL,
  required_permissions TEXT[] NOT NULL,
  optional_permissions TEXT[] NOT NULL DEFAULT '{}',
  notes TEXT,
  PRIMARY KEY (policy_version, capability_key)
);

CREATE TABLE module_required_capabilities (
  module_id TEXT NOT NULL,
  feature_key TEXT NOT NULL,
  capability_key TEXT NOT NULL,
  required BOOLEAN NOT NULL DEFAULT true,
  fallback_behavior TEXT,
  PRIMARY KEY (module_id, feature_key, capability_key)
);
```

## Capability examples

```txt
discord.messages.send -> SEND_MESSAGES
discord.messages.manage -> MANAGE_MESSAGES
discord.webhooks.manage -> MANAGE_WEBHOOKS
discord.roles.manage -> MANAGE_ROLES
discord.members.moderate -> MODERATE_MEMBERS
discord.events.create -> CREATE_EVENTS
discord.events.manage -> MANAGE_EVENTS
discord.channels.manage -> MANAGE_CHANNELS
discord.threads.manage -> MANAGE_THREADS
discord.reactions.add -> ADD_REACTIONS
```

## Health scanner output

Do not say only "missing permission". Say:

```txt
Feature: Event creation
Required capability: discord.events.create
Current missing permission: CREATE_EVENTS
Fix: grant Create Events to TJARVIS role in Discord.
```

## Versioning rule

A permission policy is immutable once active in production. New Discord changes create a new policy version and a migration/check process.

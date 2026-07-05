# Runtime Config Compiler

The bot must consume compiled guild runtime config, not raw dashboard settings.

## Compile inputs

- guild_modules
- module_settings live rows
- dashboard access rules
- active entitlements
- synced roles/channels/webhooks
- permission health results
- module manifests

## Compile output

```json
{
  "guild_id": "123",
  "version": 42,
  "enabled_modules": ["events", "translations"],
  "event_routes": {
    "MESSAGE_CREATE": ["translations", "moderation", "auto_responder"],
    "INTERACTION_CREATE": ["events", "tickets"]
  },
  "features": {
    "events.waitlists": true,
    "translations.mesh": true
  },
  "entitlements": {
    "access_tier": "founder",
    "features": ["translations.mesh", "events.pro"]
  },
  "channel_index": {
    "111": { "modules": ["translations"], "route_ids": ["r1"] }
  },
  "limits": {
    "translations.characters_monthly": 1000000
  }
}
```

## Publish process

1. Validate module settings against schema.
2. Validate permissions/capabilities.
3. Validate entitlements/limits.
4. Compile runtime config.
5. Store new runtime_config_versions row.
6. Mark active version in transaction.
7. Publish Redis invalidation event.
8. Bot evicts old guild config and loads new version.

## Independent module draft/live

A guild can have:

```txt
Events = live
Translations = draft
Tickets = disabled
```

Publishing one module must not force all draft modules live.

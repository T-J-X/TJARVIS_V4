# API Contract Baseline

The Rust Axum API is the source of truth. Next.js dashboard must use typed clients generated from OpenAPI or an equivalent schema pipeline.

## Core routes

```txt
GET    /v1/me
GET    /v1/me/guilds
GET    /v1/guilds/:guild_id
POST   /v1/guilds/:guild_id/sync
GET    /v1/guilds/:guild_id/sync-state
GET    /v1/guilds/:guild_id/access-summary

GET    /v1/guilds/:guild_id/modules
PUT    /v1/guilds/:guild_id/modules/:module_id
POST   /v1/guilds/:guild_id/modules/:module_id/publish
POST   /v1/guilds/:guild_id/modules/:module_id/test

GET    /v1/guilds/:guild_id/access-rules
POST   /v1/guilds/:guild_id/access-rules
PATCH  /v1/guilds/:guild_id/access-rules/:rule_id
DELETE /v1/guilds/:guild_id/access-rules/:rule_id

GET    /v1/guilds/:guild_id/audit-logs
GET    /v1/guilds/:guild_id/health
```

## Error shape

```json
{
  "error": {
    "code": "MISSING_DISCORD_CAPABILITY",
    "message": "TJARVIS cannot create events in this server.",
    "details": {
      "capability": "discord.events.create",
      "missing_permission": "CREATE_EVENTS",
      "fix": "Grant Create Events to the TJARVIS role."
    }
  }
}
```

## Mobile UI requirement

API responses must include display labels for synced Discord objects so mobile screens do not need extra calls to render human-friendly names.

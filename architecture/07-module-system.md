# 07 — Module System

## Module contract

Each module has:

```txt
module_id
name
summary
pricing class
launch status
required Discord permissions
required intents
events consumed
commands registered
webhooks requested
aliases supported
settings schema
dashboard layout
docs metadata
health checks
retention policy
```

## Module states

```txt
Disabled
Enabled
Draft
Live
Needs Setup
Permission Issue
Roadmap
```

## Subfeatures

Subfeatures are toggles inside module cards or module pages. They are not separate modules unless sold or permissioned independently.

## Module card rule

Collapsed card: summary, enabled state, feature count, health.
Expanded card: quick toggles only.
Configure page: full builder/editor/preview.

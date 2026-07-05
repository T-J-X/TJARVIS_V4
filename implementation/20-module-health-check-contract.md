# Module Health Check Contract

## Purpose

Every module must expose a health result for dashboard cards, setup wizard, publish checks, and support triage.

## Health States

```txt
ready
needs_setup
missing_permission
missing_entitlement
broken_reference
rate_limited
degraded
disabled
roadmap
sync_required
external_account_required
role_hierarchy_failed
intent_required
```

## Health Result Shape

```json
{
  "module_id": "events",
  "guild_id": "123",
  "state": "missing_permission",
  "severity": "blocking",
  "summary": "TJARVIS cannot create Discord scheduled events.",
  "details": "CREATE_EVENTS is missing in this server.",
  "fixes": [
    {
      "label": "Grant Create Events permission",
      "type": "manual_discord_action",
      "docs_url": "/docs/events/permissions#create-events"
    }
  ],
  "checked_at": "2026-07-05T00:00:00Z"
}
```

## Severity

```txt
info
warning
blocking
critical
```

## Required Checks Per Module

Each module must check:

- enabled/disabled state
- required Discord capabilities
- required privileged intents
- required entitlements
- broken channel/role/webhook references
- role hierarchy conflicts
- external account connections
- rate-limit/throttle state
- pending migration/config version mismatch

## Dashboard Contract

Collapsed module card shows:

```txt
Enabled · 4/9 features active · Ready
```

or:

```txt
Enabled · Needs Setup
```

Global entitlement chips remain in the top navbar/access drawer only.

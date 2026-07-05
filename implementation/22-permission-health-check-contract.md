# Permission Health Check Contract

## Purpose

TJARVIS must diagnose Discord permission and role hierarchy problems before users publish broken module configurations.

## Capability-Based Checks

Modules declare required capabilities, not raw hardcoded permissions.

Example:

```txt
module_required_capabilities:
  discord.messages.send
  discord.webhooks.manage
  discord.events.create
```

The Discord capability policy maps these to current Discord permission requirements.

## Check Types

```txt
guild_permission
channel_permission
role_hierarchy
privileged_intent
webhook_access
external_account
entitlement
```

## Result Shape

```json
{
  "capability": "discord.events.create",
  "state": "missing",
  "scope": "guild",
  "module_id": "events",
  "blocking": true,
  "message": "TJARVIS needs Create Events to publish Discord scheduled events.",
  "fix_hint": "Grant Create Events to the TJARVIS role or move the role higher if inherited permissions are blocked."
}
```

## Role Hierarchy Checks

Required for:

- reaction roles
- verification roles
- welcome role assignment
- booster perks
- applications role grants
- event attendee roles
- invite reward roles
- XP reward roles

If target role is equal/higher than TJARVIS bot role, block publish.

## Permission Drift

Gateway role/channel updates must re-run affected health checks and mark module references as degraded if needed.

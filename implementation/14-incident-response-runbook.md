# Implementation 14 — Incident Response Runbook

## Severity levels

### SEV1

- bot offline globally
- database unavailable
- production migration failure
- mass moderation mistake
- token/secret exposure
- cross-server abuse propagation

### SEV2

- flagship module unavailable
- high Discord API failure rate
- shard group degraded
- dashboard unavailable
- payment/entitlement outage

### SEV3

- single module degraded
- single guild issue
- dashboard UI bug
- delayed jobs backed up

## First response checklist

1. Identify impacted service/module.
2. Check shard health.
3. Check API/worker health.
4. Check Postgres/Redis health.
5. Check Discord API/rate-limit errors.
6. Check recent deploys/migrations.
7. Disable affected module or feature flag if needed.
8. Preserve logs and audit trail.
9. Communicate status if public/customer impact.

## Emergency disable switches

Required switches:

```txt
module.disable.global.<module_id>
module.disable.guild.<guild_id>.<module_id>
translations.disable_mesh.global
cross_server_alliance.disable_global
moderation.disable_auto_actions_global
discord_delivery.pause_global
webhooks.pause_global
```

## Do not do during incident

- Do not run destructive DB commands without backup/approval.
- Do not rotate tokens unless exposure is confirmed or likely.
- Do not mass-delete user data.
- Do not let Codex perform production mutation automatically.

## Post-incident review

Every SEV1/SEV2 requires:

- timeline
- root cause
- blast radius
- user/customer impact
- missing alert
- prevention action
- owner
- due date

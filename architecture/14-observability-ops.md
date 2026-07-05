# 14 — Observability and Operations

## Required observability

- Structured logs.
- Metrics by module.
- Discord API rate limit metrics.
- Webhook delivery failures.
- Job queue latency.
- Translation queue latency.
- Guild sync failures.
- Permission scanner warnings.

## Environments

```txt
Development: Ubuntu server / Docker
Staging: VPS/cloud VM
Production: managed Postgres + Redis + scalable bot/API/worker
```

## Health surfaces

Dashboard module health must show missing permissions, stale sync, broken refs, failed jobs, expired entitlements, and rate-limit backoff.

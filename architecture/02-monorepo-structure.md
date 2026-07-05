# 02 — Monorepo Structure

```txt
tjarvis/
  apps/
    bot/
    api/
    worker/
    dashboard/
    docs/

  crates/
    core/
    modules/
    discord/
    billing/
    db/
    auth/
    telemetry/
    webhooks/
    scheduler/

  packages/
    ui/
    config/
    sdk/

  infra/
    docker/
    terraform-or-pulumi/
    cloudflare/
    monitoring/

  docs/
    architecture/
    modules/
    operations/
```

## Rule

Shared business rules live in Rust crates. The dashboard calls the API; it does not own product truth.

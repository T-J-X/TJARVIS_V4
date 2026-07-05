# 12 — Runtime Performance

## Hot path

```txt
Discord event
  -> guild runtime config from memory
  -> Redis if missing/stale
  -> Postgres if missing
  -> dispatch only subscribed enabled modules
```

## Avoid

- Postgres query per Discord message.
- Module-by-module config loading on hot path.
- Storing every translated message body forever.
- Unbounded queues.

## Required systems

- Compiled guild config.
- Redis invalidation.
- Durable jobs.
- Outbox delivery.
- Rate-limit aware Discord HTTP and webhook sending.

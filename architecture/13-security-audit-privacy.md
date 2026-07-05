# 13 — Security, Audit, and Privacy

## Security principles

- API enforces all permissions.
- Dashboard UI is not trusted.
- Bot tokens/webhook tokens encrypted.
- Founder/admin grant actions audited.
- Sensitive module actions gated separately.

## Audit strategy

Store enough metadata to trace actions, but avoid unnecessary content retention.

## Translation retention

Default:

```txt
Full translated message content: not stored
Message mapping metadata: 30 days
Error/retry metadata: 30-90 days
Configurable retention: off / 7 / 30 / 90 days
```

## Confession identity reveal

Must require high permission, confirmation, and audit log entry.

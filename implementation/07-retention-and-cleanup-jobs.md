# Retention and Cleanup Jobs

Retention must be module-specific and visible in dashboard where it affects privacy/cost.

## Defaults

| Data | Default retention |
|---|---:|
| Translation message content | Not stored |
| Translation mapping metadata | 30 days |
| Translation delivery errors | 30-90 days |
| Audit logs | 90 days |
| Ticket transcripts | Indefinite until server policy configured |
| Raw analytics events | 30-90 days |
| Analytics rollups | 12-24 months depending plan |
| Webhook delivery attempts | 30 days |
| Dead-letter jobs | 90 days |

## Founder rule

Founder access does not bypass retention, safety, queue, or Discord API limits.

## Cleanup job behavior

Cleanup jobs must:

- Process in small batches.
- Use indexed retention columns.
- Emit metrics.
- Never delete active config.
- Respect legal/safety hold flags.

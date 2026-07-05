# Cross-Server Alliance Abuse Controls

Cross-server features are powerful and must default to safe modes.

## Required controls

- Mutual consent from every guild.
- Alliance join code or signed invite flow.
- Per-feature opt-in: relay, ban sync, leaderboard, registry.
- Provenance on every relayed message.
- Per-guild emergency disable.
- Per-alliance rate limits.
- Audit trail for every cross-server action.
- Owner/Admin-only activation.

## Ban sync modes

```txt
Observe only
Recommend action
Require approval
Auto-enforce
```

Default must be `Require approval` or safer.

## Relay provenance

Every relayed message must internally record:

- source guild
- source channel
- source message id
- actor user id where available
- relay alias
- target guild/channel
- delivery idempotency key

## Emergency disable

One click must stop all outbound and inbound alliance actions for a guild.

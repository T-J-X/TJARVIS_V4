# Codex Prompt — Discord Sync Layer

## Goal

Implement guild sync for roles, channels, events, webhooks, permissions, and health scanning.

## Read

- `architecture/03-discord-sync-layer.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/04-rate-limit-idempotency-contract.md`

## Tasks

1. Sync guild metadata.
2. Sync roles.
3. Sync channels/categories/forums/voice.
4. Sync scheduled events.
5. Sync TJARVIS-managed webhooks.
6. Compute bot permission health.
7. Expose sync API.
8. Add dashboard status contract.

## Acceptance criteria

- no ID-pasting required for normal setup
- deleted roles/channels become broken references
- sync is idempotent
- manual sync and incremental sync both work

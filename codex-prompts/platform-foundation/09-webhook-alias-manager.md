# Codex Prompt — Webhook Alias Manager Foundation

## Goal

Implement the central webhook and alias manager used by modules.

## Read

- `architecture/10-webhook-alias-manager.md`
- `implementation/04-rate-limit-idempotency-contract.md`
- `implementation/12-secrets-and-env-contract.md`

## Tasks

1. Implement alias model.
2. Implement webhook token encryption boundary.
3. Implement delivery queue integration.
4. Implement module allowlist/channel allowlist.
5. Implement audit metadata.
6. Add tests.

## Acceptance criteria

- no raw webhook token returned to dashboard
- aliases can be scoped by module/channel
- delivery is idempotent
- rate limits handled by delivery layer

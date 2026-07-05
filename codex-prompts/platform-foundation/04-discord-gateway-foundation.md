# Codex Prompt — Discord Gateway Foundation

## Goal

Implement the bot gateway foundation with shard lifecycle, event normalization, and module dispatch skeleton.

## Read

- `implementation/02-gateway-sharding-contract.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/04-rate-limit-idempotency-contract.md`
- `architecture/12-runtime-performance.md`

## Tasks

1. Implement shard configuration model.
2. Implement shard ownership/health tracking.
3. Implement event normalization.
4. Implement module dispatcher skeleton.
5. Implement reconnect/resume/invalid-session handling skeleton.
6. Add metrics/logging.
7. Add tests with gateway event fixtures.

## Forbidden

- Do not implement feature modules.
- Do not request unnecessary privileged intents.

## Acceptance criteria

- gateway can start in dev/staging config
- shard health metrics exist
- normalized event fixtures test successfully

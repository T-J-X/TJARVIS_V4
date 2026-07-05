# Implementation 09 — Test Strategy

## Purpose

TJARVIS has 34 launch modules plus platform services. Testing must be a contract, not an afterthought.

## Required test layers

### 1. Rust unit tests

Required for:

- module config validators
- entitlement checks
- runtime config compiler
- rate-limit bucket logic
- idempotency key generation
- recurrence expansion
- translation fanout calculation
- ticket state transitions

### 2. Rust integration tests

Required for:

- database repositories
- migrations
- API handlers
- worker jobs
- outbox delivery lifecycle
- Discord event normalization
- module dispatch

Use isolated test database schemas or disposable containers.

### 3. Contract tests

Required for:

- OpenAPI route responses
- dashboard typed client compatibility
- module manifest shape
- runtime config JSON shape
- webhook delivery payloads

### 4. Discord event fixture tests

Create fixtures for:

- MESSAGE_CREATE
- MESSAGE_UPDATE
- MESSAGE_DELETE
- INTERACTION_CREATE
- GUILD_MEMBER_ADD
- GUILD_MEMBER_UPDATE
- ROLE_CREATE/UPDATE/DELETE
- CHANNEL_CREATE/UPDATE/DELETE
- VOICE_STATE_UPDATE
- GUILD_SCHEDULED_EVENT_CREATE/UPDATE/DELETE

Fixtures must test:

- enabled module path
- disabled module path
- missing entitlement path
- missing permission path
- duplicate event path
- malformed payload path

### 5. Dashboard tests

Use Playwright for:

- first-time setup wizard
- server selector
- sync Discord data flow
- module control centre
- mobile/iPad layouts
- draft/publish
- test button success/failure toasts
- permission health warnings
- empty states
- locked/pro/trial/founder states

### 6. Migration tests

Every migration must verify:

- up migration applies
- rollback strategy exists or no-rollback decision documented
- tenant boundary by guild_id is preserved
- indexes exist for expected query paths
- retention jobs can identify rows to purge

### 7. Security regression tests

Required for:

- dashboard RBAC
- owner/admin authority
- module-specific role access
- founder access not bypassing limits
- webhook token secrecy
- transcript privacy
- anonymous identity reveal gate
- cross-server alliance consent

## Minimum module test matrix

Every module must test:

1. happy path
2. disabled module path
3. entitlement denied path
4. missing Discord permission path
5. invalid config path
6. duplicate event/idempotency path
7. rate-limited delivery path
8. rollback/revert config path
9. mobile dashboard smoke path
10. audit/metrics emission path

## Acceptance gate

A module cannot be considered complete until the test matrix passes and the module acceptance checklist is signed off.

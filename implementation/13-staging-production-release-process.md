# Implementation 13 — Staging and Production Release Process

## Environments

### Local

Used for development, disposable data, fake/test Discord guilds.

### Staging

Used for integration testing with a staging Discord application and staging guild.

### Production

Used for public/customer servers.

## Release flow

```txt
feature branch
  ↓
PR + CI
  ↓
develop
  ↓
staging deploy
  ↓
staging smoke tests
  ↓
release candidate
  ↓
manual production approval
  ↓
production deploy
  ↓
post-deploy checks
```

## Migration release rules

- Backward-compatible migrations first.
- Deploy schema before code that requires it.
- Avoid destructive migrations in same release as feature code.
- Data backfills run as controlled jobs.
- Large backfills require progress tracking and abort/resume support.

## Discord command release rules

- New commands sync to staging first.
- Production command sync must be logged.
- Failed command sync must not block bot startup.
- Command definitions are versioned.

## Rollback rules

Every release must define:

- code rollback path
- migration rollback or forward-fix path
- config rollback path
- feature flag disable path

## Post-deploy checks

- bot connected
- shard health green
- API health green
- worker health green
- Redis reachable
- Postgres reachable
- runtime config compiler works
- sample module health checks pass
- no 429 spike
- no panic/error spike

## v0.4 Production Approval Authority

Only the platform owner/TJX may approve production deploys unless explicit written delegation exists in the release ticket.

Codex may not approve production deploys.
Contractors may not approve production deploys by default.
Approval must be recorded in the PR or release ticket.

Production release approval must include:

```txt
approver
release version
commit/PR SHA
modules affected
migration impact
rollback plan
known risks
approval timestamp
```

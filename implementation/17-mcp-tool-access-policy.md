# Implementation 17 — MCP / Tool Access Policy

## Principle

Tools should provide context, verification, and staging automation. They should not provide uncontrolled production mutation.

## Must-have tools

### GitHub

Use for:

- reading repo
- creating branches
- opening PRs
- reviewing diffs
- linking issues
- reading CI results

Access:

- read/write on feature branches
- no direct write to main
- no production secrets

### Filesystem

Allowed paths:

```txt
/architecture
/implementation
/modules
/contractor-prompts
/codex-prompts
/docs
/apps
/crates
/migrations
/tests
```

Forbidden paths:

```txt
.env
.env.*
secrets
private keys
production dumps
Stripe keys
Discord token
OAuth secrets
```

### PostgreSQL read-only

Use for:

- schema inspection
- index inspection
- read-only query review
- migration verification in staging

No production writes.

### Docs/Search

Use for current documentation checks:

- Discord API
- Twilight
- Axum
- SQLx
- Next.js
- Stripe
- Docker
- Tailscale
- PostgreSQL
- Redis

### Playwright

Use for dashboard QA:

- setup wizard
- module centre
- access control
- mobile/iPad layouts
- error states
- preview/test/publish flows

## Add soon

### Sentry/Observability

Read-only production access is acceptable for debugging.

### Cloud provider

Safe:

- read logs
- read metrics
- inspect deployments
- trigger staging deploy

Unsafe:

- delete databases
- mutate production networking
- rotate secrets
- production deploy without approval

### Redis inspection

Use for:

- runtime config cache
- queues
- rate-limit buckets
- shard coordination

Read-only or staging-only initially.

## Add later

### Stripe

Use only for billing/entitlement implementation.
Stripe is an input to TJARVIS entitlements, not the source modules call directly.

## Absolutely avoid early

- production database write access
- Discord bot token operations
- secrets-manager write access
- production deploy mutation
- billing mutation access
- mass role/channel mutation
- user DM/send-message tools

## Operating rule

Every tool grant must answer:

1. Why does Codex need this?
2. What can it read?
3. What can it write?
4. Can it affect production?
5. How is misuse contained?

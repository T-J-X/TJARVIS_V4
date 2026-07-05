# Implementation 12 — Secrets and Environment Contract

## Rule

Secrets are never committed, never pasted into prompts, and never exposed to Codex unless explicitly required for a controlled staging task.

## Secret categories

```txt
Discord bot token
Discord OAuth client secret
Stripe secret key
Stripe webhook signing secret
Postgres production URL
Redis production URL
Tailscale auth key
JWT/session signing secret
Webhook encryption key
Object storage credentials
Sentry DSN with write scope
```

## Environment separation

```txt
local
staging
production
```

Each environment has separate:

- Discord application/bot where practical
- database
- Redis
- Stripe webhook endpoint
- OAuth redirect URI
- domain/subdomain

## File policy

Allowed in repo:

```txt
.env.example
.env.local.example
.env.staging.example
```

Forbidden in repo:

```txt
.env
.env.*.real
*.pem
*.key
production dumps
Stripe export files
Discord token notes
```

## Codex/tool access

Agents may read examples and schemas.
Agents may not read production `.env` files.
Agents may not rotate secrets.
Agents may not modify production secret stores.

## Webhook token storage

Discord webhook tokens must be encrypted at rest.
Do not log webhook tokens.
Do not return webhook tokens through dashboard APIs.
Only server-side delivery workers may decrypt tokens.

## Founder/internal grants

Founder grants are commercial entitlements, not secrets. However, founder admin pages are sensitive and must require platform-super-admin access.

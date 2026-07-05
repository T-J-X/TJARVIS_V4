# Implementation 10 — Local Development Environment

## Target development host

Primary development environment:

- Ubuntu Server 26.04
- Accessed over Tailscale SSH
- i9 12th gen class CPU
- 32 GB RAM
- 2 TB storage
- Docker currently installed/running

## Local services

Use Docker Compose for local development services:

- Postgres
- Redis
- optional LibreTranslate
- optional mailhog/local webhook inspector
- optional grafana/prometheus/loki stack

Do not put production secrets in local Compose files.

## Recommended local ports

| Service | Port |
|---|---:|
| Postgres | 5432 |
| Redis | 6379 |
| API | 8080 |
| Bot health | 8081 |
| Worker health | 8082 |
| Dashboard | 3000 |
| LibreTranslate | 5000 |

## Required developer commands

Create these commands in a `justfile`, `makefile`, or `taskfile`:

```bash
just dev-up
just dev-down
just db-reset
just migrate
just test
just test-rust
just test-dashboard
just lint
just fmt
just seed
just compile-runtime-config GUILD_ID=<id>
```

## Environment files

Use checked-in templates only:

```txt
.env.example
.env.local.example
.env.staging.example
```

Never commit:

```txt
.env
.env.local
.env.production
Discord bot token
Stripe keys
OAuth client secret
Tailscale auth key
Postgres production URL
Redis production URL
```

## Docker cleanup

The clean-reset scripts live in:

```txt
ops/ubuntu-26.04-clean-reset/
```

They are intentionally destructive and require explicit confirmation variables.

## Tailscale rule

Do not remove or disable Tailscale during cleanup. It is the remote access path.

Tailscale SSH may be used, but normal SSH over the Tailscale IP is also acceptable depending on the server policy.

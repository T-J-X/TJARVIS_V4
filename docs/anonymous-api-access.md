# Unauthenticated setup and access summaries

The [API provider contract](slice-42-provider-composition.md) gives a
configured repository no authority over a guild. The existing access
summary and setup endpoints have no authenticated actor. A static sample
previously said that an anonymous caller was an owner and administrator,
could continue setup and could edit Events.

Both GETs still return HTTP 200 with the existing placeholder indicator
and response shape. Setup blocks at the authority step. The dashboard
and module decisions preserve the requested scopes and levels but report
no grant and no effective level. The sample access rules on a different
endpoint remain fixtures. They cannot authorize requests.

## Acceptance

- [x] Exercise both routes through the in-process Axum router for two
  guilds. Compare anonymous calls with self-asserted user, customer,
  guild, owner, administrator, entitlement and founder claims.
- [x] Verify setup flags, blocker, next step and permission previews.
  A provider whose getters panic confirms no repository lookup.
- [x] Keep the OpenAPI route matrix, placeholder status and write
  responses unchanged. No dashboard, schema, delivery or billing changes.

This implements the placeholder behavior for platform prompt 08 and
architecture 04–05 only. Customer linkage and membership checks still
need a trusted identity source. No authentication endpoint or commercial
eligibility rule is introduced.

```sh
cargo test --locked --offline -p tjarvis-api --all-features
cargo clippy --locked --offline -p tjarvis-api --all-targets --all-features -- -D warnings
```

## Dashboard response checks

The [typed client](../apps/dashboard/app/lib/api/client.ts) validates the
current anonymous [API contract](../apps/api/openapi/openapi.yaml) at runtime.
Both the named wrappers and `apiRequestJson` check the method and canonical
path before fetching. Prefer the named wrappers for their route-specific
TypeScript types. The generic type argument alone cannot verify a response.

The client rejects a standalone `*` guild before any fetch, matching
the [runtime guild check](../crates/core/src/runtime_config.rs). A config,
publish or test action also needs one concrete module target. Pass original
IDs to the named wrappers. An embedded asterisk stays literal. The literal
ID `%2A` becomes the path segment `%252A`. A raw `%2A` segment is a
noncanonical encoding of the wildcard. Rule IDs keep their own path rules.

The 11 reads require HTTP 200, JSON, the expected placeholder and the
complete route shape. The eight server reads must identify the requested
guild. Nested health entries and module checks must agree with their parent.
Anonymous identity, membership, guild modules and audit history stay empty.
Setup cannot proceed and access decisions confer no authority. The static
catalogue can describe modules without enabling them.

Reject the entire response if a module reference is a standalone wildcard,
even when all related fields agree. This covers the catalogue, setup lists
and checks, decision scopes, rules and nested health results. Check each
rule recipient for empty values, surrounding whitespace, control characters
and a standalone wildcard. Different sample rules can name different
subjects. An [access evaluation](access-boundaries.md) still requires a
single verified subject and independently resolved grants.

The seven action wrappers still submit to their existing routes. A client
response check cannot undo a request or replace server authorization. These
actions currently accept only their own structured HTTP 501 error. Other
responses, unexpected fields, redirects and transport errors produce a fixed
message without copying raw data to the caller. Requests disable caching.
The [guards](../apps/dashboard/app/lib/api/response-guards.ts) deliberately
require coordinated updates for new fields, authenticated reads or action
successes. No dashboard page switches data sources in this change.

### Reproduce offline

With the locked dependencies cached, use Node 24 and the pinned pnpm in an
isolated checkout with no service credentials. Run from the repository root.

```sh
cargo test --locked --offline -p tjarvis-api --test route_smoke
cd apps/dashboard
pnpm install --frozen-lockfile --ignore-scripts --offline
pnpm run typecheck
pnpm run lint
node --test tests/api-client.test.cjs
pnpm run build
```

The [client test](../apps/dashboard/tests/api-client.test.cjs) compiles the
actual client in a temporary directory and starts the existing Axum route
smoke test with `TJARVIS_PRINT_CLIENT_FIXTURES=1` for that child process only.
The smoke test uses an in-process router. The client receives those synthetic
responses and deliberate mutations through a mock transport. No server,
external endpoint, account or database is needed.

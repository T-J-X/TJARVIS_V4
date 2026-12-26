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

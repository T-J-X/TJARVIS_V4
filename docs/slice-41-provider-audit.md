# Slice 41 · Repository composition audit

The six exported PostgreSQL constructors each accept the same shared handle.
The API integration test checks that the resulting types satisfy the six
thread-safe repository traits. The builder rejects incomplete input. Default
state has no provider and retains placeholder mode.

| API getter | Implementation in `crates/db/src` |
| --- | --- |
| `guild_repo` | `guild_read_repository.rs` |
| `module_repo` | `module_read_repository.rs` |
| `runtime_config_repo` | `runtime_config_repository.rs` |
| `entitlement_repo` | `entitlement_read_repository.rs` |
| `audit_log_repo` | `audit_log_repository.rs` |
| `setup_repo` | `setup_repository.rs` |

The API library and binary currently compile their own route modules.
Both start with placeholders. `AppState::with_repositories` changes only
the optional provider. A configured provider alone grants no authority.

## Boundary for slice 42

Build the concrete set in the DB crate from an already shared client.
Pass that set to an API adapter using the existing trait-only builder.
The injecting owner keeps responsibility for driving and stopping the
connection. The existing `DbConnection` owns a raw client and a private
task handle. Moving out its public client would detach that task, so
leave the startup path untouched. No pool, new connection, environment
lookup, router switch or implicit fallback belongs in composition.

## Acceptance

- [x] All six constructor and trait boundaries checked together.
- [x] Unconfigured state and empty-builder failure covered.
- [x] No runtime, schema, authorization, UI or Discord behavior changes.

Run `cargo test --locked -p tjarvis-api --test provider_contract` and
`cargo test --locked -p tjarvis-api --test route_smoke`. These tests do
not attempt database I/O. Query dispatch requires a separate fixture.

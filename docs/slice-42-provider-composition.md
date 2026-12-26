# Slice 42 · Runtime repository composition

One pre-existing PostgreSQL session suffices for a bounded module read.
Production sizing and pooling remain open. There is no new environment
variable. An eventual startup path owns configuration, connection creation
and driver supervision. It must keep credentials out of logs. The current
binary still starts in placeholder mode.

For a caller already driving a connection, the following code builds a
state without running SQL. The existing trait-only builder checks all six
inputs and propagates a missing repository as a typed error.

```rust
use std::sync::Arc;
use tjarvis_api::{ApiRepositories, AppState};
use tjarvis_db::PostgresRepositories;

let repositories = PostgresRepositories::new(shared_client);
let provider = ApiRepositories::from_postgres(repositories)?;
let state = AppState::with_repositories(Arc::new(provider));
```

The DB crate wraps the client once per concrete repository. The API owns
the resulting trait objects. Cloning the API provider or state shares
those same objects. Neither constructor grants access to guild data.
Unconfigured state still has no provider and both states retain the
placeholder flag. No route is switched in this slice.

## Acceptance

- [x] Type checks, API smoke tests, and strict library Clippy passed.
- [x] A separate in-memory driver test used the actual adapter and all six
  getter methods. It checked each missing builder input, six references
  to the same handle, release on drop, zero SQL at construction, empty
  results, blank guild rejection, and a successful read after a failure.
- [x] No new connections, tasks, pool, schema, writes, runtime boot, UI,
  Discord calls or permission changes.

Run `cargo test --locked -p tjarvis-api --test provider_contract --test route_smoke`.
The private handoff includes the independent `provider-probe` fixture and
its locked test instructions. Its scripted responses exercise the driver
and adapters. They do not validate SQL against a database engine.

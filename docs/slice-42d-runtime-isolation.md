# Slice 42D · Tenant-safe runtime configuration saves

The original driver could not bind the compiled JSON string to a JSONB
parameter. With correctly typed values, its SQL exposed two further faults.
PostgreSQL could check the single-active index before the unreferenced
deactivation finished. A conflict on the global configuration ID could
also move another guild's row.

The corrected [repository](../crates/db/src/runtime_config_repository.rs)
still executes one statement against [migration 0003](../migrations/0003_runtime_config.sql).
It binds compiled JSON as text and converts it in PostgreSQL. It consumes
the deactivation result before applying the new active row. The two
operations exclude one another's target ID.

On PostgreSQL 18, `MERGE` matches both the configuration ID and guild ID.
A matched update never changes either key. A foreign ID takes the insert
path and fails the primary key constraint. That error rolls back the
entire statement, including any previous deactivation. Merely skipping a
conflicting row could commit the deactivation. SQL failures still map to
`DbUnavailable` without exposing the provider error.

## Acceptance

- [x] Original driver failure, unique-index failure and foreign transfer
  reproduced using synthetic data in a disposable in-memory database.
- [x] Corrected driver passed activation, repeat save, inactive draft,
  promotion of an existing draft with a revised payload and hash, and
  retrieval of the latest active version.
- [x] Duplicate versions, invalid JSON, and foreign ID collisions in
  active and inactive saves failed without changing either tenant.
- [x] Strict DB library Clippy, formatting and DB tests pass. No
  schema, connection, trait signature, API or worker changes.

Run the `runtime` case in the private `db-conformance` fixture. It uses
the actual Rust driver over standard I/O and PostgreSQL 18.7 in memory.
The fixture has one session. It cannot establish concurrent behavior.
Simultaneous first inserts may return a constraint error. Never retry an
ambiguous publish automatically. The existing ID-only getter remains
unsuitable as an authorization boundary. The separate worker scaffold
generates version-only IDs and must resolve that collision risk before
integration.

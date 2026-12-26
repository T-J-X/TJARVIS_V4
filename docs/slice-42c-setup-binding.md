# Slice 42C · Nullable setup observation times

The driver rejected the fifth parameter of `set_setup_state` before
execution. The row uses `Option<String>` and the server inferred
`TIMESTAMPTZ`, even for a missing value. The existing upsert now binds
text and casts it to the column type inside PostgreSQL. It preserves
SQL nulls, the guild key, and the existing text projection on reads.

## Acceptance

- [x] Reproduced the failure with a null and a valid offset timestamp
  through the original repository. Neither write reached execution.
- [x] PostgreSQL 18.7 in memory now describes parameter five as text
  (OID 25). Both values round-trip, the offset represents the expected
  UTC instant, readiness updates and another guild stays unchanged.
- [x] Invalid timestamp input fails without changing the prior row.
- [x] Locked DB tests, strict library Clippy and formatting pass.
  No schema, route, startup, or permission changes.

The private `db-conformance` fixture includes the reproducible driver
test. It uses three synthetic guilds and temporary tables. Run the
`setup` and `reads` cases on this branch. Runtime configuration has a
separate correction.

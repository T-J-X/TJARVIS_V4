# DB diagnostics and strict validation

The debug representation of a database URL could include query parameters.
With only synthetic marker data the old debug path printed the query value.
Diagnostics now use a fixed redaction for URLs with query options, fragments,
ambiguous credentials, invalid ports, extra path segments, control characters or unrecognized schemes. Simple
PostgreSQL endpoints retain their existing display with user information
masked. This only affects diagnostics. Keep full URLs out of logs.

The migration tool now returns its static checksum mismatch message directly.
Checksums, execution order and the failure response are unchanged.

## Acceptance

- [x] Reproduced the original query leak and checked redaction with synthetic
  options, ambiguous user information, malformed schemes, a multiline value
  and a normal IPv6 endpoint. No configuration files were read.
- [x] Passed DB tests and strict all-targets Clippy. The existing missing
  environment variable test was excluded from this package run.
- [x] No SQL, schema, driver lifecycle, API, worker or dashboard changes.

Run `cargo clippy --locked -p tjarvis-db --all-targets --no-deps -- -D warnings`
and `cargo test --locked -p tjarvis-db --test repository_contracts db_diagnostics`.
The migration tool was compiled only. No migration was run.

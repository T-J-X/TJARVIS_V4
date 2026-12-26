# Verifying a runtime publish response

Platform prompt 05 and the [runtime compiler contract](../implementation/05-runtime-config-compiler.md)
place invalidation after a new active configuration is stored. The worker
now checks the publisher's response against the submitted plan before it
reports a result or signals invalidation.

| Publisher response | Worker result | Invalidation markers |
| --- | --- | --- |
| Matching guild, config ID and version, published | Original result | 1 |
| Matching fields, unpublished | Original result | 0 |
| Any field mismatch, either publication flag | Fixed internal error | 0 |
| Publisher error | Original error | 0 |

A mismatched response does not prove whether a write occurred. Never
retry an ambiguous result automatically. The marker remains an
argument-free interface hook. It cannot evict a tenant cache. Actual
storage, cache wiring and changes to the version-based ID format remain
blocked by the [identifier decision](adr/2026-12-26-runtime-config-identifiers.md).

## Acceptance

- [x] Run eleven synthetic outcomes through `compile_and_publish`, with
  one publish attempt each and no premature or duplicate marker.
- [x] Reject a foreign guild even when its configuration ID and version
  match. Reject wrong IDs and wrong versions independently. The mismatch
  message never includes either guild, ID or version.
- [x] Preserve version generation, publisher error types, repository
  signatures and default disconnected startup. No schema, user
  interface, Discord operation or service credentials are involved.

```sh
cargo test --locked --offline -p tjarvis-worker --all-features
cargo clippy --locked --offline -p tjarvis-worker --all-targets --all-features -- -D warnings
```

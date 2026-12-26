# Worker compiler input boundaries

The compiler service checks the requested guild before lookup and rejects
a mismatched result, module, setting or entitlement before reducing rows
to module-only data. It returns a fixed internal input error on a mismatch.
No tenant ID is included in that error. Missing or nonpositive prior versions
still start at one. Exhausting the database BIGINT range yields
`InvalidVersion` before publication.

## Acceptance

- [x] A deliberately unchecked input fixture reproduced blank requests
  reaching storage, foreign input reaching publication, and integer
  overflow in the previous implementation.
- [x] Seven worker compiler tests now pass. They guard every row kind and
  both numeric boundaries. A publisher that panics on either publication
  or invalidation verifies that invalid requests stop earlier.
- [x] Strict compiler test Clippy and formatting pass. No new persistence,
  permission grants, queue, Redis, external connections or startup changes.

Run `cargo test --locked -p tjarvis-worker --test runtime_config_compiler`.
The worker binary remains a scaffold. Its real publish wiring is blocked
by the [identifier decision](adr/2026-12-26-runtime-config-identifiers.md).

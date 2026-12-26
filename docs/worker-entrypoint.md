# Worker library entry point

The compiler previously entered the build only through an integration
test's source-file inclusion. The worker library now compiles the existing
repository boundary and compiler. The same integration tests import the
library. Default worker state still has no provider. The CLI emits its
bootstrap messages and exits without starting a publisher or a cache.

## Acceptance

- [x] Strict all-targets worker Clippy and formatting pass. The default
  state is derived with the same empty provider.
- [x] All eight worker tests pass through the library. The worker binary
  prints the same scaffold message between its two bootstrap events.
- [x] No repository creation, startup wiring, persistence or live services.

Run `cargo test --locked -p tjarvis-worker` and
`cargo clippy --locked -p tjarvis-worker --all-targets --no-deps -- -D warnings`.
The [identifier decision](adr/2026-12-26-runtime-config-identifiers.md)
still blocks a real publisher.

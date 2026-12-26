# Direct compiler tenant check

The core compiler can be called independently of the worker. Direct calls
used to accept a module row from a different guild. The compiler now rejects
any such row with `RuntimeConfigError::GuildMismatch` before indexing or
building the result. This new variant carries no tenant data. Exhaustive
matches outside this export need to handle the variant.

## Acceptance

- [x] The previous implementation failed the direct-call isolation test.
- [x] Mixed live, draft and disabled rows fail with the same typed error.
  Existing valid input, ordering and entitlement tests still pass.
- [x] Six core and eight worker tests pass, with strict all-targets
  Clippy and formatting. No new configuration writes or runtime wiring.

Run `cargo test --locked -p tjarvis-core -p tjarvis-worker`.
The core input format does not include a guild field for individual settings
or entitlements. The worker validates them before conversion.

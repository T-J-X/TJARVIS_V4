# Runtime state conversion

The two infallible conversions now use Rust's `From<&str>`. The current
workspace callers have been updated. Code outside this export that used
`EntitlementState::from_str(value)` or `ModuleDeploymentState::from_str(value)`
should call `::from(value)` with a string slice. The wire format, enum
variants and serialized compiled settings are unchanged.

## Acceptance

- [x] Mixed case and all known states preserve existing behavior. Unknown,
  blank and whitespace-padded strings stay inactive. No implicit trimming
  was added.
- [x] Five core and four worker tests passed. Strict all-targets core
  Clippy and formatting passed.
- [x] No configuration publication, DB, access policy or route changes.

Use `cargo test --locked -p tjarvis-core -p tjarvis-worker` and
`cargo clippy --locked -p tjarvis-core --all-targets --no-deps -- -D warnings`.

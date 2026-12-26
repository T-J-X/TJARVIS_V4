# Webhook alias public projection

`WebhookAlias::to_public()` exposes two independent presence flags for
private references. Missing and empty references yield `false`. Any
nonempty string, including whitespace, yields `true`. These flags do
not validate credentials or grant permission to send.

## Acceptance

- [x] All 16 combinations of missing, empty, whitespace-only and populated
  references preserve the public fields, including guild, scope and enabled state.
- [x] Synthetic reference values stay out of public and internal alias
  debug output. Both populated reference wrappers display `[redacted]`.
- [x] All four webhook contract tests, formatting and strict Clippy pass.

This change is confined to the in-memory projection. It adds no persistence,
delivery behavior or dependencies. The tests exercise the Rust interfaces.
HTTP serialization and Discord delivery remain outside this scope.

```sh
cargo test --offline --locked -p tjarvis-webhooks
cargo clippy --offline --locked -p tjarvis-webhooks --all-targets --no-deps -- -D warnings
cargo --offline --locked fmt -p tjarvis-webhooks -- --check
```

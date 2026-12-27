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

## Checking a selected destination

The [alias manager](../architecture/10-webhook-alias-manager.md) supports
partial filters for discovery. `matches_filter` and `is_match` may succeed
when the caller leaves a dimension out. They do not bind a specific send.

Use `WebhookAlias::matches_delivery_scope` with an independently selected
guild, alias, source module and target channel. The alias must be enabled,
belong to that guild and still point to the selected target. Both allowlists
must match. An explicitly empty list leaves only its own dimension open.
Even a global scope cannot change the alias's guild or destination.

The check uses exact keys. It rejects empty, padded or control-bearing keys
and the literal `*`, including malformed entries alongside valid entries.
A stale selection fails after an alias is retargeted, even when both channels
are on the list. A missing scope must never be decoded as an empty one.

The caller must use a trusted, fully resolved in-memory alias. It must also
verify channel ownership, module access and permissions separately. A match
does not validate credentials, ensure freshness or enqueue a send. Storage,
mention safety, rate limits and idempotency remain separate
[delivery requirements](../implementation/04-rate-limit-idempotency-contract.md).

```sh
cargo test --offline --locked -p tjarvis-webhooks --test webhook_delivery_scope
```

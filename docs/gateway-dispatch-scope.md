# Guild scope at gateway dispatch

The Discord gateway foundation (platform prompt 04) requires a guild's
runtime configuration and capability checks before invoking a handler.
See [gateway routing](../implementation/02-gateway-sharding-contract.md)
and [capabilities](../implementation/03-discord-capability-policy.md).

The low-level dispatch helper now requires the payload, normalized event
and supplied context to identify exactly the same guild. This applies
even if the handler requires no capabilities. A guild create, update or
delete can carry `id` or `guild_id`. Every supplied value must agree.
On other events only `guild_id` identifies a guild. A resource's own
`id` does not grant access. The existing normalization precedence and
deduplication keys are unchanged.

READY stays a session event. It returns Ignored without inspecting
the module. Missing or contradictory guilds, absent names and malformed
event kinds return a fixed error without including identifiers. An
unrecognized but correctly scoped event can still pass this check.
Custom capability keys must be nonempty, unpadded and free of control
characters. All required capabilities must match their exact variants.

This check assumes a trusted caller supplies the guild's capabilities
and selects the handler from the current compiled routing table. It does
not authenticate users, choose paid features, establish shard ownership,
or validate all Discord protocol fields. No new subscription, bot
permission, persistence, delivery or network operation is added.

## Acceptance checks

- [x] Reject missing and conflicting scope before invoking module code.
- [x] Preserve guild lifecycle and resource ID behavior through raw frames.
- [x] Keep session traffic away from modules and reject missing event names.
- [x] Test malformed custom keys and retain the existing 65,536 built-in
  capability combinations, including empty requirements.
- [x] Test only synthetic fixtures. The existing no-op bootstrap remains
  available. No UI, writes, new rates or retries apply.

Run from the workspace root with the offline cache populated.

```sh
cargo test --locked --offline -p tjarvis-discord --all-features
cargo clippy --locked --offline -p tjarvis-discord --all-targets --all-features -- -D warnings
```

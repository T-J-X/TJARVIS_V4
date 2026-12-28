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

The exact wildcard `*` cannot identify one guild. The worker rejects
that request before lookup. Compilation and founder display also reject
it. Incremental sync and dispatch check the guild independently, even
when a decoded plan, context and frame all repeat the wildcard.
Opaque guild IDs such as `tenant*west` remain valid here. This check
leaves feature keys, message bodies and Discord capabilities unchanged.

Run the following synthetic controls from the workspace root.

```sh
cargo test --locked --offline -p tjarvis-core --test access_boundaries
cargo test --locked --offline -p tjarvis-worker --test catalogue_routing malformed_guild_requests
cargo test --locked --offline -p tjarvis-discord --test guild_dispatch
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch wildcard_guild
```

READY stays a session event. It and nonzero opcodes return Ignored
without inspecting the module. Missing or contradictory guilds, absent names and malformed
event kinds return a fixed error without including identifiers. An
unrecognized but correctly scoped event can still pass this check.
Custom capability keys must be nonempty, unpadded and free of control
characters. All required capabilities must match their exact variants.

When the normalized frame and context both supply a shard ID or both
supply an event sequence, the reported values must agree before
subscription lookup. An omitted value remains unknown. Zero is a real
observation. Individual diagnostics can require stronger evidence.
This comparison does not check replay, sequence ordering or shard ownership.

Run `cargo test --locked --offline -p tjarvis-bot --test compiled_scope`
alongside the Discord dispatch tests above. The fixtures stop on any
subscription check for a control frame or conflicting metadata. Both
absent and matching zero values keep their original behavior.

This check assumes a trusted caller supplies the guild's capabilities
and selects the handler from the current compiled routing table. It does
not authenticate users, choose paid features, establish shard ownership,
or validate all Discord protocol fields. No new subscription, bot
permission, persistence, delivery or network operation is added.

## Shard count and routing

`GuildShardRouting::new(count)` and `GatewayConfig::shard_plan()` now
return `Option`. A zero count yields `None`. Callers must handle it
before planning or routing and recompile against these Rust signatures.
The disconnected bootstrap checks its fixed development count. The
serialized configuration and successful plan shapes are unchanged.

For a positive count, routing still uses `(guild_id >> 22) % count`.
Planning produces the same ordered shard IDs and configured owner as before.
Use a trusted, capacity-checked count when materializing the entire plan.
These helpers neither contact Discord for a recommendation nor verify
ownership of a live shard.

Run `cargo test --locked --offline -p tjarvis-discord --test shard_routing`
to check zero counts, the wire round trip, formula boundaries and agreement
between routing and plans for all three count sources.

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

## Incremental sync

The [Discord sync layer](../architecture/03-discord-sync-layer.md) also uses
the guild check. Call `incremental_plan(expected_guild, &event)` with the guild
selected by the caller. The event and payload must agree with that guild.
Only dispatch frames with a known sync target produce a plan. The lower-level
`build_plan` maps a trusted event kind to targets and cannot validate a frame.

Guild lifecycle events retain all six targets. Roles, channels, scheduled
events and webhooks refresh only their own target. In particular, scheduled
event create, update and delete all refresh `ScheduledEvents`. Deletion does
not subscribe an Events handler. RSVP wires have no sync target here.

The [disconnected bootstrap](../apps/bot/src/gateway/bootstrap.rs) uses the
checked planner. Replaying a frame yields the same ordered targets. This
step does not fetch, persist, mark references broken or authorize a write.
Executors still need the [capability policy](../implementation/03-discord-capability-policy.md)
and [delivery safeguards](../implementation/04-rate-limit-idempotency-contract.md).

```sh
cargo test --locked --offline -p tjarvis-discord --test incremental_sync
cargo test --locked --offline -p tjarvis-bot --test compiled_scope
cargo run --locked --offline -p tjarvis-bot
```

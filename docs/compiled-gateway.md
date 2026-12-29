# Dispatch from a compiled guild plan

Platform prompts 04 and 05 meet at the bot's `gateway::dispatch_compiled`
entry point. A caller provides a trusted current configuration, a candidate
handler, a normalized gateway event and capabilities resolved for the guild.
The bot checks one handler per call using the plan already in memory.

## Routing checks

1. Accept only Discord dispatch frames (opcode zero) for the supported
   wire names. Keep READY and control traffic away from handlers. The
   worker version must fit a positive signed 64-bit integer. The payload,
   event, context and plan must agree on the guild before the bot asks
   for the handler ID.
2. Require one subscription for the exact uppercase wire name in the
   plan, and a launch module declaring that event. Only manifest labels
   are compared without regard to ASCII case. Lowercase compiled keys
   are distinct and cannot subscribe to uppercase events.
3. Require one enabled, unlocked entry and agreement across the module
   and aggregate receiver lists, deployment lists and route flags.
   Ambiguous entries cannot dispatch. Unrelated modules keep their routes.
4. Check all declared handler capabilities through the shared
   [gateway check](gateway-dispatch-scope.md), then invoke the handler once.

The [activation check](../apps/bot/src/compiled.rs) is also used by the
[Events member preview](../modules/07-events.md#check-rsvp-access-against-the-worker-plan).
That read requires the independently current worker version, member
permission and exact response eligibility. It cannot subscribe to a wire.
Dispatch still requires both route lists, both feature flags, the
declared wire and all handler capabilities.

The 15 supported wire names are listed in
[the router](../apps/bot/src/gateway/routing.rs). Four current manifest
labels have no direct mapping here. `timer_tick` is internal.
`audit_log`, `audit_log_entry` and `guild_voice_state_update` are not
substituted for other Discord events. New protocol mappings require review.

### Decode the original plan

Deserialize the worker's original JSON directly into `CompiledRuntimeConfig`.
The decoder rejects a second occurrence of a decoded field name in the
receiver map or either kind of feature flag map, even if its value agrees.
Each map is independent. A module's flags can still appear in the aggregate
view. An intermediate JSON object or store that collapses duplicate names
loses this evidence before the decoder can check it.

Run `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch compiled_keys`.
Two subscribers should receive the normal synthetic frame. Repeated names
must stop decoding before the first callback, including reversed values
and equivalent JSON escapes. The error omits the submitted key.

### Worker version range

The [worker](../apps/worker/src/runtime_config_compiler.rs) can issue
versions from 1 through `i64::MAX`. The general compiler and JSON type
still accept larger positive `u64` values. At the worker-plan dispatch
boundary, zero or a value above the worker maximum returns the existing
scope error before handler selection. Unsupported frames stay ignored.

Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch compiled_dispatch_accepts_the_last_worker_version`.
Both eligible subscribers should accept the last valid plan. Changing
its version outside the worker range must stop both before any callback.
This range check cannot establish authenticity, publication or freshness.
The [identifier decision](adr/2026-12-26-runtime-config-identifiers.md)
remains open.

## Selective access

The offline test sends synthetic guild IDs without message bodies through
the real worker plan, JSON serialization, gateway parser and dispatch
entry point. It explicitly grants Utilities in two guilds. An independent
Translations grant in the first guild changes through absent, active,
expired, trial, revoked and conflicting states. Utilities keeps receiving
messages in both guilds. The second guild and an unrelated live module
never gain translation access. These are synthetic resolved inputs.
They establish neither a purchase nor a general free allowance.

## Limits and acceptance

Module preflights that build or check operation keys require concrete
identifiers. Two matching `*` placeholders cannot establish a guild,
member, rule or action. This check applies only to identifier segments.
An exact trigger can still match a literal asterisk in a synthetic body.
Run `cargo test --locked --offline -p tjarvis-modules --test concrete_scope`
for panel intake, ban cases, reminders, join counts and content access.

- [x] Test all 36 handler outcomes in the two-guild example, plus missing
  capabilities, invalid frames, unsupported names and 18 contradictory
  configuration mutations.
- [x] Use a publisher that fails on any call. Preserve the bot's synthetic
  bootstrap and its ignored READY sample. Tests make no external calls.
- [x] Preserve Music's roadmap status. Add no module behavior, persistence,
  billing provider, user interface or Discord delivery.

The CLI remains a disconnected bootstrap. No live event loop uses this
function yet. A consistent stale or fabricated plan cannot be detected by
these checks. Loading a trusted current version, resolving identities and
entitlements, and enforcing feature-specific restrictions are separate
requirements. See [access decisions](access-boundaries.md#remaining-decisions)
and [runtime identifiers](adr/2026-12-26-runtime-config-identifiers.md).
Handlers must still enforce intent, safety, rate and idempotency rules
before any side effect. Repeated calls are not a deduplication mechanism.

```sh
cargo test --locked --offline -p tjarvis-bot -p tjarvis-discord --all-features
cargo clippy --locked --offline -p tjarvis-bot -p tjarvis-discord --all-targets --all-features -- -D warnings
cargo run --locked --offline -p tjarvis-bot
```

# Dispatch from a compiled guild plan

Platform prompts 04 and 05 meet at the bot's `gateway::dispatch_compiled`
entry point. A caller provides a trusted current configuration, a candidate
handler, a normalized gateway event and capabilities resolved for the guild.
The bot checks one handler per call using the plan already in memory.

## Routing checks

1. Accept only Discord dispatch frames (opcode zero) for the supported
   wire names. Keep READY and control traffic away from handlers. The
   compiled version must be positive. The payload, event, context and
   plan must agree on the guild before even asking for the handler ID.
2. Require one subscription for the exact uppercase wire name in the
   plan, and a launch module declaring that event. Only manifest labels
   are compared without regard to ASCII case. Lowercase compiled keys
   are distinct and cannot subscribe to uppercase events.
3. Require one enabled, unlocked entry and agreement across the module
   and aggregate receiver lists, deployment lists and route flags.
   Ambiguous entries cannot dispatch. Unrelated modules keep their routes.
4. Check all declared handler capabilities through the shared
   [gateway check](gateway-dispatch-scope.md), then invoke the handler once.

The 15 supported wire names are listed in
[the router](../apps/bot/src/gateway/routing.rs). Four current manifest
labels have no direct mapping here. `timer_tick` is internal.
`audit_log`, `audit_log_entry` and `guild_voice_state_update` are not
substituted for other Discord events. New protocol mappings require review.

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

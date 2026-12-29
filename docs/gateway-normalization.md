# Gateway event normalization

## Raw payload identifiers

Decode the original JSON frame directly into `RawGatewayEvent`. Use
`RawGatewayEvent::from_json_str` for text or deserialize into that type from
bytes or a reader. Converting a frame to `serde_json::Value` first can erase
earlier copies of a key. Normalization and dispatch cannot recover them.

The decoder rejects a second `id`, `guild_id`, `shard`, `channel_id`,
`message_id`, `parent_id`, `user_id` or `session_id` directly inside any
object-valued `d`, including READY and unknown frames. It compares decoded
keys, so escaped spellings count. Even equal values or an initial null fail.
The duplicate error contains no key or value.

A second null cannot overwrite a voice channel ID. A single null remains
distinct from an absent field. Nested checks cover user, author and message
identities and the thread archive flag described below.

A single resource ID and a single guild ID can coexist. The existing
[guild checks](gateway-dispatch-scope.md) still enforce agreement for guild
lifecycle events. A resource ID alone cannot establish guild scope on a
message. The decoder makes no permission or capability decisions.

## Nested user and author IDs

The same frame must never offer two identities at a path a consumer
reads. Decode `d.user.id`, `d.author.id` and `d.member.user.id` before
materializing JSON. A repeated key at any level of one of these paths
rejects the frame, even for equal values and escaped spellings. The
check works whether the event name comes before or after the payload.

The three paths remain distinct. A member, author and user can coexist
in one payload. Unrelated keys and array elements keep their existing
behavior. Missing or single values pass through unchanged. The consumer
still checks type, membership, origin and authority independently.

## Interaction message source

The [ticket claim example](../apps/bot/tests/fixtures/ticket_claim.rs)
compares the source of a verified component with `d.message.id` before
a private lookup. The original frame must contain at most one `d.message`
and at most one direct `id` inside it. A repeated key fails decoding
even when its two values agree. This check applies to every event name.

The separate direct `d.message_id` field cannot replace the nested ID.
Single values retain their original JSON type. No signature, staff
authority or right to read a ticket follows from a matching ID.

## Interaction button fields

The original frame may supply `d.type`, `d.data`, `d.data.component_type`
and `d.data.custom_id` at most once each. Duplicate fields at those exact
paths fail during decoding, including escaped names, equal values and
nulls. This holds even if the gateway event name comes after the payload
or is unknown. The error excludes component values.

Single values keep their JSON types. This check does not inspect nested
options or array items. A consumer still has to check the interaction
kind, button type, authenticated actor, original post and current access.
Follow the [component contract](../implementation/25-discord-command-versioning-contract.md)
for signature verification, versioning and duplicate interaction handling.
Run `cargo test --locked --offline -p tjarvis-discord --test gateway_duplicate_scope interaction_button_fields`
to check the original text, byte slices and reader input.

## Message content

Decode the original frame before inspecting `d.content`. A second direct
`content` key in an object-valued payload fails for every event name.
This includes escaped spellings, equal values and a null followed by text.
The error omits the body. A prebuilt JSON value may already have discarded
the first key.

An absent field, a single null and an empty string remain distinct. Content
inside nested objects or arrays is outside this check. The consumer still
needs independent permission and evidence that message content is available.

## Thread metadata

The decoder also rejects repeated `d.thread_metadata` and repeated
`d.thread_metadata.archived` in the original frame. This prevents a later
object or flag from replacing an earlier archive state. The rule applies to
every event name, including when the payload precedes the name.

Other fields within thread metadata, including deeper nested keys and
array elements, retain ordinary JSON behavior. A single metadata value
passes through unchanged. A consumer still needs a Boolean archive flag
to classify a thread as live or archived.
Decoding establishes neither visibility nor event order.

## Shard metadata

A frame can carry a top-level `shard` pair. READY can also carry `d.shard`,
as in the [bot fixture](../apps/bot/tests/fixtures/gateway_events/ready.json).
If both are present, the shard ID and count must agree. Pairs contain
two unsigned 32-bit integers with `id < count`. The optional envelope
treats JSON null as absent. A present READY payload field must be a pair.
Other event payloads cannot set the source shard.

Normalization checks the range and agreement even for directly constructed
raw events. A valid pair identifies the reported source. It cannot establish
shard ownership or grant permission. See the
[sharding contract](../implementation/02-gateway-sharding-contract.md).

## Acceptance

- [x] Conflicting, equal, escaped and mistyped repetitions fail through the
  raw parser and direct Serde deserialization in either field order.
- [x] An ambiguous frame cannot reach a matching compiled handler. An
  unambiguous synthetic message reaches it exactly once.
- [x] Member joins, ticket interactions and authored messages with
  repeated identity paths fail before handler selection. Valid controls
  reach each matching handler in both envelope orders.
- [x] READY preserves its payload and always has no single guild, including
  when exactly one guild is listed. Its key remains `READY:noguild:42` for
  sequence 42. Control frames retain scalar, array and null payloads.
- [x] The first element of a shard pair identifies the source. Absent
  metadata leaves the source unset. Malformed or conflicting pairs fail
  during decoding or normalization, before module selection.
- [x] Known and unknown event names retain their guild scope and exact keys.
  A missing sequence stays absent on the event and uses zero in the key.
  Neither shard ID nor shard count changes that key.

Run the synthetic fixtures from the workspace root with cached dependencies.
The tests need no Discord connection, gateway session or persistence.

```sh
cargo test --locked --offline -p tjarvis-discord
cargo test --locked --offline -p tjarvis-discord --test gateway_duplicate_scope
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch ambiguous_nested_identities
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch ambiguous_message_sources
cargo test --locked --offline -p tjarvis-bot --test gateway_event_fixtures --test compiled_scope
cargo clippy --locked --offline -p tjarvis-discord --all-targets --no-deps -- -D warnings
```

# Gateway event normalization

This change simplifies shard extraction, READY handling and key formatting
in `NormalizedGatewayEvent::from_raw`. The same synthetic inputs passed
before and after the change.

## Acceptance

- [x] READY preserves its payload and always has no single guild, including
  when exactly one guild is listed. Its key remains `READY:noguild:42` for
  sequence 42.
- [x] The first element of a shard pair identifies the source. An absent
  pair leaves the source unset. A malformed pair fails JSON decoding.
- [x] Known and unknown event names retain their guild scope and exact keys.
  A missing sequence stays absent on the event and uses zero in the key.
  Neither shard ID nor shard count changes that key.
- [x] Five unit tests and three bot fixtures pass. No gateway startup,
  Discord traffic, delivery, permission changes or persistence are involved.

```sh
cargo test --locked --offline -p tjarvis-discord
cargo test --locked --offline -p tjarvis-bot --test gateway_event_fixtures
cargo clippy --locked --offline -p tjarvis-discord --all-targets --no-deps -- -D warnings
```

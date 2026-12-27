# Gateway reconnect decisions

The [gateway contract](../implementation/02-gateway-sharding-contract.md#reconnectresume-policy)
requires jitter when re-identifying after an invalid session.
`ReconnectPolicy::decide` previously added the same half-span to every
retry, even after capping the base. Attempt 7 with the default policy
therefore scheduled 33 seconds against a 30-second maximum.

The policy keeps the existing zero-based attempts, doubling up to the
existing exponent limit of 16. It bounds the base by `max_delay_ms`, then
samples additive jitter within the configured percentage and remaining
headroom. A zero span or a base at the cap returns a fixed delay. The
calculation uses widened arithmetic before narrowing to milliseconds.

| Default attempt | Permitted delay |
| --- | --- |
| 0 | 250–300 ms |
| 6 | 16,000–19,200 ms |
| 7 | 30,000 ms |
| 8 and above | No retry |

## Acceptance

- [x] Invalid sessions still request re-identification. Other triggers
  keep their retry action. The attempt limit applies to both.
- [x] Zero jitter, near-cap delays and extreme integer inputs stay within
  the configured bounds without wrapping. Tests check ranges independently
  of the sampled value.
- [x] Terminal reasons retain the trigger category and exclude untrusted
  detail. The original trigger can still carry raw text. Keep it out of logs.

Run these tests from the workspace root with cached dependencies.

```sh
cargo test --locked --offline -p tjarvis-discord --lib --test reconnect_policy
cargo run --locked --offline -p tjarvis-bot
```

The disconnected bootstrap shows the configured attempt limit. It opens
no gateway connection. The policy only returns decisions. A live adapter
must still enforce identify concurrency and session limits before connecting.
No delivery retry, module, persistence or authentication contract changes.

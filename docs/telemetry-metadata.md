# Named telemetry metadata

`TelemetryEvent::with_metadata` now takes one `TelemetryMetadata` value.
This Rust source change affects callers that passed seven positional
arguments. The workspace had no such callers. External callers must move
each argument into its matching field and recompile.

```rust
use tjarvis_telemetry::TelemetryMetadata;

let event = event.with_metadata(TelemetryMetadata {
    guild_id: Some("guild-a".into()),
    module_id: Some("module-b".into()),
    actor_user_id: Some("actor-c".into()),
    target_type: Some("config".into()),
    target_id: Some("target-d".into()),
    metadata: serde_json::json!({"version": 7}),
    sensitive: true,
});
```

Each call replaces all seven fields. Use `..TelemetryMetadata::default()`
to reset omitted fields. The five optional strings default to `None`,
`metadata` to JSON null and `sensitive` to false. Sinks receive the full
payload even when `sensitive` is true. Keep secrets and private content out
of telemetry.

## Acceptance

- [x] Default and explicit events retain all 11 top-level fields. The Serde
  field count now matches the existing output.
- [x] Replacing metadata preserves event name, component, severity and
  timestamp. Tests distinguish the actor from the target and verify that
  a replacement clears omitted values.
- [x] No changes to sinks, permissions, event names or storage.

Run `cargo test --locked --offline -p tjarvis-telemetry` and
`cargo clippy --locked --offline -p tjarvis-telemetry --all-targets --all-features -- -D warnings`.

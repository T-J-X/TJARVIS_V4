# Slice 42B · Single API router entry point

The binary previously compiled its own copies of the API modules.
It now creates default state once, emits both bootstrap events through
that state's telemetry, and builds the library router. The listener
and error paths are unchanged. Tests can pass state through
`api_router_with_state` in process. The binary has no database startup,
new configuration, or route authorization changes.

## Acceptance

- [x] Both router entry points returned equal statuses and JSON for the
  18 operations in the existing OpenAPI matrix using default state.
- [x] All six route tests and three provider contract tests passed.
  The API test suite also checks both composition signatures.
- [x] Strict API Clippy passed for every target. Removing duplicate
  compilation eliminated four dead-code warnings. The setup assertion
  now checks a borrowed step ID without allocating a second string.
- [x] No new permissions, storage, networking, Discord or dashboard changes.

Run `cargo test --locked -p tjarvis-api` and
`cargo clippy --locked -p tjarvis-api --all-targets --no-deps -- -D warnings`.
The binary was compiled. The tests call the router without opening its
all-interface listener.

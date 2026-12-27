# Catalogue and routing regression checks

This platform slice adds offline Rust tests and a shared fixture. It covers
the current interfaces in isolation. No runtime, pricing, migration, CI,
dashboard or provider behavior changes.

## Acceptance checklist

- [x] Compare the registry with the documented 34 launch IDs plus Music.
  Only Music has roadmap status and roadmap pricing. Keep the fixture in
  `tests/fixtures/catalogue.rs` independent of the registry. Review any
  roster change against the numbered specs in `modules/`.
- [x] Exercise both sources of preselected module grants across View,
  Edit, Publish and Admin. Check scope isolation, Manage Guild alone and
  existing hard denials, including when admin authority is present.
- [x] Plan through `RuntimeConfigCompilerService::plan` with synthetic
  repository rows and a publisher that fails on any call. Check six
  deployment states against six explicit entitlement states per launch ID.
  Check the serialized receiver lists, duplicate settings, disjoint
  subscriptions, mixed draft and live states, reordered inputs, two guilds
  and a foreign grant at the end of a valid batch.
- [x] Pass a synthetic gateway event through `dispatch_with_noop` for all
  256 required sets against all 256 available sets of the eight built-in
  capabilities. Check callback counts and distinct custom keys.
- [x] Exercise the default Axum router in process. Compare anonymous reads
  with self-asserted user, customer, guild, founder and access claims.
  Check billing identity labels and fixture markers. Module and grant
  actions still return structured 501 responses, including for Music.
- [x] Limit checks to synthetic inputs. There are no changes to Discord
  delivery, rate limits, idempotency, retention, persistence or UI.
  Database migrations, live delivery and device testing are out of scope.

## What remains unverified

The catalogue API returns sample entries. Access summaries include sample
permission rows. Neither is a source of authenticated access. The permission
evaluator receives a prefiltered context without actor or guild identity.
The capability gate receives a supplied set and does not resolve grants.
These tests cannot establish end-to-end identity binding or bot dispatch.

The compiler tests supply one explicit row per module. A missing row
currently leaves a live module eligible, even for registry class Pro.
With multiple rows the last one wins. Unknown founder levels currently
report active. Registry pricing alone cannot establish eligibility.
The tests deliberately leave these unresolved cases outside their
expected outcomes.

[Founder access](../architecture/06-founder-access.md) already requires a
Discord user ID, server authority and non-stacking benefits. Binding users
to customers, handling unknown founder states and resolving missing or
conflicting records remain blocked on platform-owner decisions under
[implementation 18](../implementation/18-architecture-decision-records.md).
The compiler could receive a resolved grant or evaluate individual
entitlement keys. This slice selects neither approach.

## Reproduce

Use a populated Cargo cache and an environment without service credentials.
Run from the workspace root.

```sh
cargo test --locked --offline --workspace --all-features --test catalogue_routing
cargo test --locked --offline --workspace --all-features -- --test-threads=1
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings
```

The scope follows the QA reviewer prompt, architecture 04–07 and 12,
and implementation 03, 05, 09, 15 and 24. Passing these checks does
not complete a launch module's acceptance checklist.

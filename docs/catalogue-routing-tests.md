# Catalogue and routing regression checks

The original platform test slice added offline Rust tests and a shared
fixture. The [access checks](access-boundaries.md) now also cover runtime
decisions about missing and ambiguous inputs.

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
- [x] Request every tested event for every catalogue entry in synthetic
  worker rows. Deserialize the plan and verify handler selection, capability
  checks and callback counts through the [bot router](compiled-gateway.md).
  The [independent fixture](../apps/bot/tests/fixtures/catalogue_subscriptions.rs)
  lists accepted wires per entry and events with no recipients. Audit and
  Bump Reminders have no supported Discord wire today. Music is roadmap-only.
- [x] Check two guilds, conflicting payload keys, partial frames, control
  traffic, missing and repeated grants, a duplicated receiver and a stale
  plan falsely enabling Music. Revoking Translations must leave other edit
  handlers and the other guild alone. A custom key matching the display name
  of a required typed capability must still be denied.
- [x] Exercise the default Axum router in process. Compare anonymous reads
  with self-asserted user, customer, guild, founder and access claims.
  Check billing identity labels and fixture markers. Module and grant
  actions still return structured 501 responses, including for Music.
- [x] Limit checks to synthetic inputs. There are no changes to Discord
  delivery, rate limits, idempotency, retention, persistence or UI.
  Database migrations, live delivery and device testing are out of scope.

## Static catalogue

`GET /v1/modules/catalog` projects the [Rust registry](../crates/modules/src/lib.rs)
in manifest order. Its [public response](../apps/api/openapi/openapi.yaml)
has 16 fields per entry. The response remains a placeholder. It includes
the 34 launch targets and Music with `launch_status: roadmap`. A launch label
does not indicate a running handler, published commands or an enabled module.

The registry's category, launch and pricing labels use lowercase snake case
on this route. Pricing labels are provisional metadata. They confer no grant
and do not resolve differences between module briefs and dashboard fixtures.
The endpoint does not read guild repositories. Guild module state, customer
linkage and access decisions remain separate.

## When the bot’s highest role changes

The [shared role test](../apps/bot/tests/fixtures/permission_drift.rs)
uses two guilds with the same role and channel IDs. The bot’s highest role
moves in just one guild. The configured role stays where it was. Run
`cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch permission_drift`.

| Independently refreshed evidence | Welcome role | Reaction role |
| --- | --- | --- |
| Role refresh pending | Sync required | Unverified |
| Target now level with the bot | Hierarchy failed | Hierarchy failed |
| Hierarchy restored, channel hidden | Role check passes | Channel access missing |
| Full recovery or unaffected guild | Role check passes | References clear |

The worker requests both update types. Each frame can request a refresh
of the affected resource in the matching guild. Neither frame invokes
a module callback. The fixture supplies the resulting observations
separately. It does not run a refresh, calculate effective Discord
permissions, persist a health state or grant a role.

## What remains unverified

The catalogue API mirrors registry metadata. Access summaries include sample
permission rows. Neither is a source of authenticated access. The permission
evaluator receives a prefiltered context without actor or guild identity.
The capability gate receives a supplied set and does not resolve grants.
The bot checks use a synthetic capability and a recorder. They cover
routing to a callback. Customer identity, real permission lookup, privileged
intents, handler effects, replay protection and delivery remain unverified.

Missing or repeated entitlement rows now leave the module locked.
Unknown founder levels are inactive. This defensive behavior does not
resolve historical records, establish customer ownership or decide which
products qualify for free access. Those product decisions remain
[separate](access-boundaries.md#remaining-decisions).

## Reproduce

Use a populated Cargo cache and an environment without service credentials.
Run from the workspace root.

```sh
cargo test --locked --offline --workspace --all-features --test catalogue_routing
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch
cargo test --locked --offline --workspace --all-features -- --test-threads=1
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings
```

The scope follows the QA reviewer prompt, architecture 04–07 and 12,
and implementation 03, 05, 09, 15 and 24. Passing these checks does
not complete a launch module's acceptance checklist.

# Runtime access checks

The compiler and permission evaluator now reject incomplete or ambiguous
access inputs. The change is local to the Rust platform. It grants no
new product rights and adds no external dependencies or persistence.

## Compiler

- A module needs an exact launch ID from the existing registry, live
  deployment and one explicit active or trial entitlement row. The type
  must be nonempty, unpadded and free of control characters. It is opaque.
  The compiler does not interpret a billing plan or infer a tier.
- An absent row, multiple rows, a malformed type or a non-allowing state
  puts that module in the entitlement-locked list. Even identical grants
  are ambiguous. Reordering rows cannot turn a denial into a grant.
- Unknown and roadmap IDs remain disabled. A conflicting Boolean setting,
  malformed flag key or unparseable non-route flag disables only its module.
  The compiler cannot assume false is safe for a kill switch. Equal valid
  settings agree. Route subscriptions have positive polarity. An invalid
  route name is omitted and an invalid route value cannot enable it.
- Only enabled modules contribute runtime flags and subscriptions, in both
  the individual and aggregate views. Source settings are untouched.
  Disabled and locked diagnostics remain.
- Missing, wildcard-only, padded or control-bearing guild keys fail before
  worker lookup and during direct compilation. The worker checks each guild before
  conversion. Direct compilation checks the outer guild and module rows.
  Its settings and entitlements no longer carry guild keys.
- Unknown founder levels have no active status. A lifetime label also
  requires a well-formed guild key.

**Runtime read.** The [PostgreSQL reader](../crates/db/src/runtime_config_repository.rs)
uses one statement timestamp. A supplied start strictly in the future or
an expiry strictly in the past contradicts an active or trial state.
It withholds every allowing row for that guild and module. Dropping only
the contradictory row could leave a single grant where two rows previously
locked the module. Other modules, stored rows and the raw entitlement
listing are unchanged.

This guard leaves exact endpoint equality and absent bounds as they were.
It makes no lifetime or grace-period decision. A new read cannot expire a
previously compiled plan. Freshness and invalidation remain necessary.

**Compatibility impact.** The conservative default applies even to entries
labelled Free. Runtime inputs can include both historical and current rows
and carry no assigned subjects. A valid subscription can therefore remain
locked. Ordinary settings must be projected as Boolean flags before
compilation. Passing unrelated JSON
values such as channel IDs through this interface can disable a module.
The worker is still a scaffold. Do not use this projection as a complete
billing resolver or a central feature flag registry.

Use the private `runtime-window` fixture to compare signed and guarded
reads with the Rust driver and a plan-only worker. Include both orders of
a conflicting pair, an independent Utilities grant and matching module
IDs in different guilds. Verify unchanged raw rows as well as compiled
flags and routes. The workspace tests alone do not execute this SQL.

## Permission evaluator

The caller must already have selected one subject in one guild. The
evaluator checks exact recipient consistency across both grant lists and
all scopes. Each grant's source must match its list. Subjects are opaque,
nonempty and free of padding and control characters. A standalone `*`
cannot establish one recipient. An embedded asterisk remains literal.
This applies to each grant list separately and to matching records across
the two lists. Grants and hard denials must refer to known scopes.
The evaluator preserves explicit hard
denials first, then rejects malformed contexts and non-launch requests
before considering owner or administrator authority. A valid denial for
a roadmap module does not block other scopes. No recipient is added to
the diagnostic reasons.

A consistently wrong caller-selected recipient remains undetectable here.
The interface lacks an authenticated actor, a trusted guild membership
and a customer identity. Never feed request claims directly into it.

## Synthetic guild subscription

The [receipt normalizer](../crates/billing/src/guild_receipts.rs) covers
one synthetic Translations SKU. Supply the expected application, SKU and
guild independently, along with a complete snapshot and trusted time.
Untrusted request fields, a server role or a catalogue label cannot provide
those facts. No live receipt adapter is connected.

- **Scope.** A missing or mismatched guild, application or SKU, an invalid
  window, an unknown state or a repeated receipt ID invalidates the snapshot.
  This applies even if the duplicate is identical or inactive. Replaying a
  valid snapshot at the same evaluation time yields the same decision.
  Reject incomplete snapshots, including any row missing a required
  timestamp, before constructing the typed inputs.
- **Time.** An active receipt covers its start instant and excludes its end.
  Pending, deleted, expired and future rows contribute no access. Distinct
  overlapping receipts produce one grant until the last covering interval
  ends. Re-evaluate on every change and before the deadline. A compiled plan
  cannot observe expiry or revocation on its own.
- **Projection.** The test repository maps at most one grant to the existing
  worker input. A second resolved grant still locks the module. The compiler
  receives no receipt IDs or customer data. An independent Utilities grant
  stays active. Module access gives no user permissions or quota exemption.

An opaque receipt ID can even match a module ID. The
[catalogue regression](../apps/bot/tests/fixtures/mapped_grants.rs)
tries each launch ID in two guilds, with and without an independent
trial. The trusted SKU still targets only Translations. It checks both
the access lists and supported dispatch paths, including modules with
no gateway subscription.

Run the synthetic snapshot and compiled-dispatch checks from the repository root.

```sh
cargo test --locked --offline -p tjarvis-billing --test translation_receipts
cargo test --locked --offline -p tjarvis-bot --test selective_dispatch
cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch mapped_grants
```

### Subscription, mesh and viewer checks

The [synthetic mesh exercise](../apps/bot/tests/fixtures/sku_mesh.rs)
rebuilds a plan for each receipt snapshot. With an active receipt the
real mesh planner selects only the remaining unmapped destination. After
early deletion or at expiry the dispatcher skips the Translations
callback. Utilities keeps its own explicit grant. The same guild-local
message IDs in a second guild cannot reuse the first receipt.

The exercise separately passes either no grants or a manual View grant
to the permission evaluator. Only the context with that grant receives
a positive View decision. Neither case supplies Publish authority. These inputs
do not authenticate an actor, prove customer ownership or decide whether
a real dashboard may display a record.

Run `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch sku_mesh`.
All three tests must run. A recorded one-way copy that conflicts with
the pending mesh target makes the mapping ambiguous. Changing just its
route ID to an unrelated one restores the expected destination.
The fixture supplies origin and intent separately,
uses no message bodies and performs no webhook, provider or billing call.
It exercises fresh evaluations only. An old plan is still stale until
the platform replaces or invalidates it.

### Native route preview

Run `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch receipt_route`.
All four tests use a synthetic guild grant, the worker's serialized plan,
compiled dispatch and a [one-way route](../modules/08-translations-and-language-mesh.md).
An existing Spanish copy leaves one German destination on the same
channel pair. Only that route should ask for a matching webhook alias.
An empty, foreign, disabled or ambiguous alias result yields no target.
If a recorded mesh copy conflicts with the pending route, planning stops
before alias lookup. An unrelated mesh ID leaves the route available.
Nothing switches to embedded delivery.

Delete the only grant and compile again at the same instant. No module
remains enabled. With a separate Utilities grant, only Utilities responds.
The same event in a second guild cannot use the first guild's plan or
its receipt. A disabled module stays off even with a valid receipt.

The test supplies a complete alias result, checks uniqueness and calls
the [alias scope check](webhook-projection.md). It supplies origin and
intent separately and checks a preselected viewer's View and Publish
permissions independently. It authenticates nobody, loads no message
body and makes no delivery. A previously compiled plan still needs
invalidation when a grant changes.

For the [source observation](../modules/08-translations-and-language-mesh.md#check-a-reported-source-language)
check, only the pending German destination has an unresolved source.
One inspection follows selection and the alias check. Without a report
the source stays unconfirmed. French to German is absent from the
fixture inventory, while English to German is listed and still untested.
No observation changes the selected route. An early, expired, deleted or foreign
receipt, a disabled module or the wrong guild prevents inspection.
Unconfirmed origin, missing intent, a recorded copy, a mapping conflict
or a missing, disabled, ambiguous or foreign alias also stops the read.
Utilities keeps its own grant. No detector or provider runs.

### Recorded native copies

Run `cargo test --locked --offline -p tjarvis-bot --test selective_dispatch guild_subscription::receipt_changes::`.
Both [recorded copy checks](../apps/bot/tests/fixtures/receipt_changes.rs)
use the worker's serialized plan and the compiled dispatcher. Each
exercise covers both message updates and deletions.

With a current guild receipt, a live module and confirmed original,
intent and mapping evidence, only the recorded Spanish copy can reach
alias lookup. The German route shares its channel but has no recorded
copy. An unavailable snapshot and a confirmed empty snapshot both stop
before lookup, for different reasons. An absent, ambiguous, disabled
or wrong alias yields no address.

Recompile after deleting the receipt at the same instant and again
at its exclusive end. Neither plan should call Translations. A second
guild cannot reuse the receipt. Disabling the module also stops it.
Utilities keeps its own creation subscription. A manual View grant
does not change dispatch or give the viewer Publish permission.

This fixture selects addresses in memory. A current alias check cannot
prove which webhook originally sent a copy. These cases establish no
authority to edit, delete, send or read messages. A real caller still
needs authenticated evidence and a fresh plan.

## Remaining decisions

Under [implementation 18](../implementation/18-architecture-decision-records.md),
connecting real identities or resolving commercial eligibility is blocked
pending the platform owner's contract. The synthetic exercise uses one
resolved grant for one guild and module. A production contract still needs
authenticated source and beneficiary linkage, snapshot completeness,
revocation handling and a way to invalidate compiled plans on expiry.
No choice of role expansion, customer relationship, free allowance,
historical precedence or billing provider is made here.

## Acceptance checklist

- [x] Test missing, repeated, conflicting and malformed records through
  the core compiler and serialized worker plan with synthetic inputs.
- [x] Verify unrelated modules remain eligible, matching duplicates of
  settings remain deterministic and mixed deployment states stay isolated.
- [x] Exercise exact denials, placeholder and mixed subjects, wrong sources,
  invalid scopes, founder states, and owner and administrator authority.
- [x] Preserve scope and level checks for all 34 launch modules. Keep Music
  on the roadmap. No channel, interaction, publication or delivery is added.
- [x] Run workspace tests, formatting and strict Clippy. The two preexisting
  ordering tests now supply explicit grants and keep their original assertions.

References include architecture 01, 04–07, 12–13, implementation 05,
09, 15, 19, 24 and the founder safety contract. No UI, database migration,
Discord, rate-limit enforcement or live billing integration is included.

```sh
cargo test --locked --offline --workspace --all-features --test access_boundaries --test catalogue_routing
cargo test --locked --offline --workspace --all-features -- --test-threads=1
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-features --all-targets -- -D warnings
```

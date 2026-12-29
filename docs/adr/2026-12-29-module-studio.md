# Module Studio scope and cost checks

## Status

Proposed. TJX requested an optional paid module builder. The working
name is **Module Studio**. Integration is blocked pending TJX approval
under the [decision process](../../implementation/18-architecture-decision-records.md).
This proposal adds no launch ID, provider, price, permission or billing
contract. The only executable example is an offline test.

## Context

A server editor wants to configure a welcome reply or a weekly reading
reminder and try it with fictional members. A gallery could also offer
a cooperative word quiz. Each example should identify its inputs, visible
output, affected channels, required permissions and actions it cannot take.
Bot Identity and [public guild pages](2026-12-29-public-guild-pages.md)
have separate purposes and access decisions.

## Proposed decision

First compare **Luna** as the default with the worst case of a Luna
attempt followed by **Terra**, the sole fallback candidate. Estimate
both attempts in full. Do not infer that a failed attempt is free or
that a cheaper result is acceptable. Make no automatic selection.

The [Rust exercise](../../apps/bot/tests/module_studio_budget.rs) uses
fictional weights and integer units with no money value. Each attempt
costs the input bound times its weight plus the output bound times its
weight. Subtract used and held units before checking the requested
scenario. An unknown weight, ambiguous record, stale decision, overflow
or insufficient capacity withholds the estimate.

| Synthetic check | Calculation | Result |
| --- | --- | --- |
| Available in the selected guild | 40 less 9 used and 5 held | 26 units |
| Luna alone | 4 × 2 plus 2 × 3 | 14 units, 12 left |
| Include a possible Terra retry | 14 plus 4 × 1 plus 2 × 4 | 26 units, 0 left |
| Increase the hold by one | 25 available for 26 requested | Withheld |

Run `cargo test --locked --offline -p tjarvis-bot --test module_studio_budget`.
The decision inputs are synthetic and bound to actor, guild, draft,
revision, observation time and the proposed limits. An independent test
clock rejects a complete snapshot replayed at another instant. The
caller still has to supply current facts. No estimate reserves budget. The real permission evaluator denies the unregistered test label.

## Acceptance before integration

- Decide the module ID, authenticated customer linkage, paid coverage
  and editor permission independently. Recheck the current activation,
  authorization and destination at every boundary. Unknowns fail closed.
- Evaluate original PG-friendly tasks on the same synthetic inputs.
  Measure valid output, successful simulation, policy violations and
  resource use per accepted result separately. Keep the two model
  labels provisional until quality and costs are measured.
- Define a small versioned allowlist of commands, replies, safe triggers,
  recurrence and age-appropriate games. Rust must reject unknown fields,
  instructions to execute code, arbitrary network access, gambling,
  autonomous bans and privilege changes. Moderation configuration stays
  under its own authorized settings and preview.
- Simulate within a single guild without side effects. Display the exact
  actions and required rights. Require explicit, fresh approval of the
  same revision before any publish path. Invalidate approvals on edits,
  target changes, lost permissions or lost coverage.

## Alternatives and consequences

A curated gallery without generation could deliver common workflows
while keeping all spending disabled. A broader generator would need
separate provider review, bounded costs, reservation and retry safety,
privacy controls, audit and withdrawal. Arbitrary code execution is
excluded. The fixture cannot settle concurrent budget claims or verify
an actual provider's usage.

## Impact and approval

Future work would affect dashboard, API, Rust validation, worker,
security and billing. No changes to these runtime contracts are included.
The platform owner must approve the integration design before it ships.

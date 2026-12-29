# Module 33 — Advanced Economy & Mini-Games

## Status

Launch target with strict safety framing. This replaces the earlier "casino" wording.

## Product rule

The module uses simulated server currency only. It must not look like real-money gambling.

## Allowed scope

- Daily/weekly rewards.
- Streaks.
- Server currency balances.
- Economy store.
- Collectibles.
- Dice/coin-flip style mini-games using server currency.
- Marketplace for server-only items.
- Admin-configurable loss limits and channel locks.

## Prohibited scope

- No real-money conversion.
- No cash-like rewards.
- No paid entry.
- No external prize redemption.
- No better odds via paid module or purchase.
- Avoid public UI wording like casino, wager, gambling, jackpot unless legally reviewed.

## Dashboard

Use safe language:

- Economy
- Mini-games
- Rewards
- Store
- Marketplace
- Server currency

## Webhooks/aliases

Optional alias: `Arcade Host` or `Economy Clerk`.

## Retention

Transactions retained for anti-abuse and rollback. Aggregate balances retained while module active.

## Local acceptance · simulated server currency

The [transaction check](../crates/modules/src/economy.rs) validates a
proposal for one guild and member. It requires current administrator
opt-in, matching wallet evidence and an unused key in that guild. The
key is shared across actors in the guild. Keep the original key across
retries, even if the gateway sequence changes. A standalone `*` cannot
identify a transaction, even if the supplied observation calls it unused.
An asterisk inside a longer opaque key stays literal.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Arithmetic and scope | Run `cargo test --locked -p tjarvis-modules economy::`. Reject negative balances, integer overflow, mismatched users, unknown keys and lost opt-in. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch currency_check`. Check cross-guild reuse and independent retries. A wildcard attempt must leave the simulated key set unchanged. The mock checks sequential duplicates only. |
| Safety | The sample message grants no reward. The caller supplies the permitted activity, eligibility, limits and key. No transaction, wallet or session is written. |

The [schema](../implementation/high-risk-schemas/advanced-economy-mini-games-schema.md)
requires a unique transaction for every balance change. A successful check
does not reserve the key. Recording a unique transaction and applying a
change to the current wallet must be atomic. Durable identity, concurrent
retries, participation limits, retention and rollback remain open.

### Compare one simulated ledger change

Run `cargo test --locked --offline -p tjarvis-modules --lib economy::tests::ledger_change`.
The [offline check](../crates/modules/src/economy.rs) compares a trusted
proposal with wallet observations immediately before and after one isolated
operation. Supply the original unused-key evidence and every resulting row
for that guild and key, across all members. Preserve duplicates. Require
one row in total, matching the guild, member, key and signed amount. Both
balances must be present and their difference must match the entry.

Confirm completeness only for authoritative, paired observations. Withhold
confirmation if concurrent changes are possible. The comparison cannot
detect omitted rows or prove atomicity. It grants no permission to inspect
a wallet or retry an operation.

Run `cargo test --locked --offline -p tjarvis-modules --test economy_ledger`
to compare two servers using the same opaque key. The compiled routing
check above also retries after a match, an extra entry for another member
and a missing row. Each retry sees the same consumed key. No balance,
key reservation or record is persisted by the comparison.

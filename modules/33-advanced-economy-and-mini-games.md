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

# 05 — Billing and Entitlements

## Commercial model

- Free
- Pro
- Lifetime unlocks per server
- 3-day no-card trials
- Yearly/usage-aware modules where infrastructure cost matters
- Founder access by Discord user ID

## Product language

Server dashboard shows capability status, not payer identity.

Use:

```txt
Included
Pro Active
Lifetime Unlock
Trial Active
Add-on Active
Upgrade Required
```

Avoid:

```txt
Paid by
Payer
Customer
Purchased by
```

## Entitlement engine

Modules ask the entitlement engine:

```txt
can_use(guild_id, channel_id, entitlement_key)
```

Modules never query Stripe or Discord billing directly.

## Lifetime unlocks

Lifetime unlocks are per server. They unlock eligible modules for that server.

## Translations pricing

Founder includes translations. Public pricing should keep basic translation generous, but mesh/high-volume translations should be Pro/yearly/usage-aware because translation can create ongoing infrastructure cost.

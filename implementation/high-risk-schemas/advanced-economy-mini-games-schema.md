# Advanced Economy & Mini-Games — Deep Schema and Workflow

## Naming Rule

Use **Advanced Economy & Mini-Games**. Do not use casino branding in public UI.

## Safety Rules

- no real-money conversion
- no paid entry
- no cash-like rewards
- no external prize redemption
- no gambling language in public UI
- no module monetisation tied to better odds
- admin opt-in required
- daily loss/participation limits for riskier games

## Tables

```sql
CREATE TABLE economy_wallets (
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  balance BIGINT NOT NULL DEFAULT 0 CHECK (balance >= 0),
  lifetime_earned BIGINT NOT NULL DEFAULT 0,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (guild_id, user_id)
);

CREATE TABLE economy_transactions (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  amount BIGINT NOT NULL,
  reason TEXT NOT NULL,
  source_module TEXT NOT NULL,
  idempotency_key TEXT NOT NULL,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (guild_id, idempotency_key)
);

CREATE TABLE mini_game_sessions (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  game_type TEXT NOT NULL CHECK (game_type IN ('coin_flip','dice','slots_style','blackjack_style','duel','marketplace')),
  status TEXT NOT NULL CHECK (status IN ('created','active','completed','cancelled','expired')),
  participants JSONB NOT NULL DEFAULT '[]'::jsonb,
  result JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  completed_at TIMESTAMPTZ
);
```

## Idempotency

All currency changes require transaction idempotency. Never update balances without writing an economy transaction.

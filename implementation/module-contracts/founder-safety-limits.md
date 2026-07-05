# Founder Safety Limits

Founder access is premium/commercial access, not infinite infrastructure access.

## Locked UI

Show once in the top navbar/access drawer:

```txt
◆ Founder · Lifetime
```

Do not repeat Founder/Lifetime chips on every module card.

## Safety rule

Founder access must not bypass:

- Discord API limits.
- TJARVIS rate limits.
- Queue limits.
- Retention limits.
- Abuse detection.
- Emergency throttles.
- Permission checks.

## Translations

Founder translations are commercially free, including mesh features, but still metered and throttled to protect service health.

## Multiple founders

Multiple founders in the same server collapse to one server state:

```txt
founder_active = true
```

No stacking of quotas unless manually granted in internal admin tools.

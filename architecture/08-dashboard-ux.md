# 08 — Dashboard UX

## Design direction

- Clean Apple-style minimal.
- Discord-native dark UI.
- Linear/Vercel-style SaaS structure.
- Subtle sci-fi accents.
- No cheesy gaming-bot clutter.

## Main surfaces

```txt
/server/[guild_id]/setup
/server/[guild_id]/modules
/server/[guild_id]/access
/server/[guild_id]/logs
/server/[guild_id]/analytics
/account/billing
/admin/founders
/admin/grants
```

## Top navbar

Shows global server access once:

```txt
◆ Founder · Lifetime
Pro Active
Trial Active · 3d left
Health Ready
```

Under Founder, module cards do not repeat Founder/Lifetime labels.

## Feedback

All test buttons return:

- success toast;
- failure toast;
- exact reason;
- suggested fix;
- docs link if needed.

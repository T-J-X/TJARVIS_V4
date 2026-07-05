# Module Separation Rule

TJARVIS must not be implemented as one massive module prompt.

## Correct build shape

```txt
platform/core
platform/dashboard
platform/gateway
platform/billing
platform/sync
modules/events
modules/translations
modules/tickets
modules/moderation
...
```

## One module PR must include

- DB migration for that module.
- Rust module manifest.
- Runtime handlers.
- API routes.
- Dashboard route/components.
- Mobile behavior.
- Permission health checks.
- Test mode/preview where relevant.
- Unit/integration tests.
- Docs page.

## Explicit non-goals

A module PR must not:

- Modify global billing logic unless the module needs a new entitlement key.
- Bypass rate-limit delivery layer.
- Store Discord object names as source of truth.
- Add raw token storage.
- Assume role names like Admin/R5.

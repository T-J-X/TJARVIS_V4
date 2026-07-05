# Module Worker Contract

Every module must be buildable separately.

## Module manifest

```rust
pub struct ModuleDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ModuleCategory,
    pub launch_status: LaunchStatus,
    pub pricing: PricingModel,
    pub required_intents: Vec<GatewayIntent>,
    pub optional_intents: Vec<GatewayIntent>,
    pub required_capabilities: Vec<CapabilityKey>,
    pub entitlements: Vec<EntitlementKey>,
    pub events_consumed: Vec<NormalizedEventKind>,
    pub jobs: Vec<JobDefinition>,
    pub dashboard_panels: Vec<DashboardPanelDefinition>,
    pub config_schema_version: u32,
}
```

## Module build boundary

A module may own:

- Its DB tables.
- Its dashboard route/page.
- Its runtime handlers.
- Its jobs.
- Its docs.

A module may not own:

- Raw Discord token handling.
- Raw webhook token storage.
- Billing provider calls.
- Permission policy mapping.
- Global rate-limit handling.
- Gateway shard lifecycle.

## Separate Codex/contractor task rule

Each module gets a separate prompt/spec containing:

1. Module goal.
2. Owned tables.
3. Manifest.
4. API routes.
5. Dashboard screens.
6. Discord events/interactions.
7. Jobs/outbox usage.
8. Tests.
9. Explicit non-goals.

Do not ask Codex to build more than one module at a time unless it is a shared platform dependency.

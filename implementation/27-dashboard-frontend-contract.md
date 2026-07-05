# Implementation 27 — Dashboard Frontend Contract

## Purpose

The TJARVIS dashboard is a core product moat. It must be mobile/iPad-native, consistent across all modules, and powered by backend-owned API contracts.

The dashboard must not become 34 unrelated settings pages.

This contract is binding for all dashboard foundation work and every module dashboard page.

## Launch scope alignment

- 35 modules are documented.
- 34 modules are launch modules.
- Music is roadmap-only and must not be implemented for launch unless a later ADR explicitly unlocks it.

## Stack

Use this stack unless an ADR changes it:

- Next.js App Router
- TypeScript strict mode
- Tailwind CSS
- shadcn/ui or equivalent source-owned component foundation
- Zod for validation
- React Hook Form for complex module forms where useful
- TanStack Query or equivalent server-state layer where useful
- Generated typed API client from OpenAPI or equivalent schema pipeline
- Playwright for dashboard smoke/e2e tests

## Source-of-truth rules

- Rust Axum API is the source of truth.
- Dashboard must use generated typed API clients.
- Dashboard must not hardcode Discord role IDs, channel IDs, user IDs, or guild IDs.
- Dashboard must not own entitlement logic.
- Dashboard must not perform authorization only on the client.
- Dashboard must not infer Discord permissions locally without backend confirmation.
- Dashboard must render synced Discord objects using backend-provided labels and IDs.
- Dashboard must not directly call Discord APIs from client components.
- Dashboard must not store Discord tokens, Stripe secrets, bot tokens, webhook tokens, or founder/admin grants in frontend state beyond normal server-rendered/API-provided display state.
- Dashboard must not create module-specific layout systems that bypass the shared component system.

## Required app routes

Minimum dashboard routes:

```txt
/server/[guild_id]/setup
/server/[guild_id]/modules
/server/[guild_id]/modules/[module_id]
/server/[guild_id]/access
/server/[guild_id]/logs
/server/[guild_id]/analytics
/account/billing
/admin/founders
/admin/grants
```

Roadmap/admin-only routes may be added only through an ADR or explicit platform prompt.

## Required shared components

The dashboard foundation must provide or stub these shared components:

```txt
AppShell
ServerSelector
AccessStatusBar
AccessDrawer
ModuleControlCentre
ModuleCard
ExpandedModuleCard
ModuleConfigShell
QuickSetupPanel
AdvancedSettingsPanel
DiscordPreview
PublishBar
PermissionHealthPanel
ModuleHealthBadge
DiscordObjectSelect
RoleSelect
ChannelSelect
WebhookAliasSelect
AuditLogTable
EmptyState
ErrorState
LoadingState
ConfirmDialog
TestActionButton
MobileBottomNav
TabletSplitPanel
```

## Component ownership rules

- Shared dashboard components live in the shared dashboard/UI area, not inside individual module folders.
- Module folders may compose shared components, but must not fork them.
- If a module needs a new reusable pattern, document it in `implementation/23-dashboard-component-patterns.md` before implementation.
- If a module truly needs a custom surface, the module prompt must explain why and the PR must include an architecture compliance note.

## Module page contract

Every configurable module page must include:

- module status
- module health state
- enable/disable control where permitted
- quick setup section
- main builder/editor section where relevant
- preview section where relevant
- advanced settings section
- recent activity/logs section where relevant
- sticky save/test/publish/rollback bar
- permission/capability warnings
- entitlement lock state where relevant
- useful empty state
- useful error state
- mobile layout
- tablet layout
- desktop layout

## Module card contract

Every module card must show:

- module name
- one-line summary
- enabled/disabled state
- feature count where applicable
- health state
- configure action

Expanded cards may show:

- main enable toggle
- key subfeature toggles
- setup health summary
- configure button

Global entitlement labels such as Founder, Lifetime, or Pro must not be repeated on every module card when already represented in the top navbar/access drawer.

## Access display rules

Global access appears in:

```txt
AccessStatusBar
AccessDrawer
/account/billing
/admin/founders
/admin/grants
```

Module cards show access labels only for exceptions such as:

```txt
Roadmap
Upgrade required
Trial expired
External account required
Permission issue
Usage limit reached
```

Founder display is globally represented as:

```txt
◆ Founder · Lifetime
```

Do not show `◆ Founder · Lifetime` on every module card.

## API rules

- All API calls must use the generated typed client.
- No raw `fetch` calls outside the API client layer.
- All mutations must handle validation errors.
- All mutations must handle entitlement errors.
- All mutations must handle missing Discord capability errors.
- All mutations must handle stale runtime config errors.
- API errors must produce useful messages and suggested fixes.
- Client-side validation is for speed and UX; backend validation is authoritative.
- Authorization failures must be treated as backend-owned responses, not hidden frontend controls only.

## Toast rules

Success toasts must confirm the actual effect.

Example:

```txt
Saved. Live on Discord.
```

Failure toasts must include:

- what failed
- why it failed
- how to fix it where possible

Example:

```txt
Could not publish Events: CREATE_EVENTS permission is missing. Grant Create Events to the TJARVIS role.
```

Toasts must not expose internal stack traces, raw SQL errors, secrets, tokens, or webhook identifiers.

## Preview rules

Use Discord-like previews for modules where output appearance matters:

```txt
Events
Translations
Tickets
Welcome/Goodbye
Applications
Suggestions/Reports
Social Alerts
Starboard/Giveaways where relevant
Dynamic Channel Names
```

Previews must use synced backend data and module config drafts. They must not require real Discord sends unless the user clicks a test action.

## Mobile/iPad rules

Mobile and tablet support is not optional.

Rules:

- No horizontal scrolling for core tasks.
- No hover-only controls.
- Large touch targets.
- Sticky save/publish bar.
- Bottom navigation on mobile.
- Tablet split-panel layout where appropriate.
- Dense tables must become cards or grouped lists.
- Complex previews should move to drawers or final review steps.
- Advanced settings should use drawers/accordions on small screens.
- Searchable selects must be touch-friendly.
- Modals must remain usable on small screens.

## Builder adaptation rules

Complex builders must adapt by device:

### Events

Desktop:

```txt
Calendar/editor + Discord preview side by side
```

Tablet:

```txt
Calendar/editor + preview drawer
```

Mobile:

```txt
Step-based flow:
  details -> signup -> reminders -> preview -> test/publish
```

### Translations Mesh

Desktop:

```txt
Mesh graph + route cards
```

Tablet:

```txt
Graph overview + route bottom sheet
```

Mobile:

```txt
Route list first; graph read-only/summary unless specifically opened
```

### Access Control

Desktop:

```txt
Role/module matrix
```

Mobile:

```txt
Role cards + permission preset + module checklist
```

## Testing requirements

Each dashboard module must include:

- render smoke test
- mobile smoke test
- tablet smoke test
- save draft test
- publish test where applicable
- API error state test
- entitlement denied state test
- missing permission state test
- empty state test where relevant
- no-hardcoded-ID assertion where practical

Playwright tests must include at least one mobile viewport and one tablet viewport for module pages.

## Definition of done

A dashboard page is not complete until:

- TypeScript passes.
- Lint passes.
- Generated API client is current.
- Playwright smoke tests pass.
- Mobile layout reviewed.
- Tablet layout reviewed.
- No hardcoded Discord IDs.
- No frontend-only authorization.
- No inconsistent module layout.
- Product/UX review complete for flagship modules.
- Architecture compliance review complete.

## Prohibited patterns

Do not:

- build one-off module layouts without documenting the reusable pattern
- use raw Discord IDs in normal UI
- require ID-pasting for normal users
- hide important controls behind hover-only UI
- implement client-side-only auth checks
- call Stripe/Discord directly from frontend client code for privileged operations
- repeat global Founder/Lifetime/Pro chips on every module card
- bypass the generated API client
- swallow API errors with vague messages like `Something went wrong`

## Contractor/Codex rule

If a dashboard requirement is unclear, stop and document the gap. Do not invent new platform-wide dashboard patterns without an ADR.

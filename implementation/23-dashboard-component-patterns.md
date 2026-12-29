# Dashboard Component Patterns

## Purpose

The dashboard is a product moat. Contractors must not produce inconsistent forms for 34 modules.

## Required Patterns

### Read-only module catalogue

Render cards on the server from the selected guild's listing. Pass the
client only those cards, their public search fields, IDs and display
states. Keep access decisions, the fixture store and full health records
out of the search component.

- Put Attention and Active first. Keep roadmap entries out of setup links.
  Show No status where a server has no snapshot.
- Use the same display state for badge, filter count and ordering. These
  labels confer no access. Show the global access chip once in the header.
- Search names, summaries, categories and public class labels locally. Combine a literal
  search, one exact catalogue category and one pressed status filter.
  Keep the status totals for the whole server. Announce the filtered
  result count, including zero. Reset filters and grid or list layout
  when changing servers. Clearing filters preserves the layout.
- Render the registry class separately from setup and access. Check
  preview labels against the public Axum catalogue. A class, guild tier
  or founder label cannot establish a module grant. Do not infer access
  from an enabled flag or expose purchase controls in a preview.
- Keep every option visible without horizontal scrolling. Provide a
  keyboard-accessible reset and preserve space for the mobile navigation.
  Expanded checks expose only the selected module's own health details.

### Module Card

Collapsed state shows:

```txt
Module name
One-line summary
Enabled/Disabled
Feature count
Health state
```

Do not show global entitlement chips on every module when the navbar already shows global access.

### Expanded Module Card

Shows quick toggles only:

- main enable toggle
- key subfeature toggles
- setup health summary
- configure button

Complex config belongs on the full module page.

### Module Page

For the read-only inspector, use one module heading with the current
status, description and a scoped link back to the catalogue. Show the
catalogue class, server access, enablement and feature count separately.
Keep the global founder label in the app header. On cards show only
access exceptions such as a confirmed lock.

Use only the selected example's server-side worker diagnostics for
access. An absent, inconsistent or ambiguous sample leaves access
unavailable. A lock or unavailable result cannot expose a routing
form. An included module can still be disabled or need setup. Keep
permission checks, warnings and requested and effective levels visible
beside the sample configuration. Feature indicators are read-only.
Use native, labelled controls for interactive examples and retain
the current server context. No example enables an action on Discord.

For a disabled module with a local demonstration, keep the example
separate from configuration. Label it as a sample and use the current
server’s checked display names. A group of native radio buttons can
switch between fixed observations. Announce the selected result and
keep any waiting time separate from permission or rate-limit clearance.
Never turn a preview result into a delivery or publish control.

Required layout:

```txt
Header
  status, health, test/live, docs link

Quick Setup
  required fields only

Builder / Editor
  module-specific UX

Preview
  Discord-like preview where relevant

Advanced
  accordions/drawers

Logs / Recent Activity
  filtered module events

Sticky Save Bar
  draft, test, publish, rollback
```

### Mobile/iPad

- no horizontal scrolling for core tasks
- bottom/sticky save bar
- cards instead of dense tables
- tap info buttons instead of hover-only help
- preview moves to drawer or final step
- graph builders become list-first on mobile

### Toasts

Success:

```txt
Saved. Live on Discord.
```

Failure:

```txt
Could not publish Events: CREATE_EVENTS permission is missing.
```

Failure toasts must include a fix action or documentation link when possible.

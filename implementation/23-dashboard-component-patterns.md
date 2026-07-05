# Dashboard Component Patterns

## Purpose

The dashboard is a product moat. Contractors must not produce inconsistent forms for 34 modules.

## Required Patterns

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

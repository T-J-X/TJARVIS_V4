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

### Server access

Use one list of decisions for the selected server. Reuse the inspector’s
checked examples and the catalogue’s icons, class labels and module links.
Show inclusion or lock separately from activation. Count launch modules
without a decision separately, and keep Music outside that count. Without
any decisions, show an empty state and a link back to this server’s catalogue.
Never fill gaps from the tier, global chip, a URL parameter or another server.

Keep server health and permission checks beside the list on wide screens
and below it on phones. Label online members accurately. Keep the requested
and effective permissions separate from publishing readiness. Use the same
system type, compact headings and visible focus rings as the catalogue.
Make each row one keyboard link and keep controls at least 44 pixels tall.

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

### One-off schedule preview

Place the editor beside its output on a wide screen. Stack the controls
and provide a direct jump to the preview on narrow screens. Keep focus
on the destination after a jump, and provide a way back to the editor.
Use labelled local date and time controls with a named time zone. Never
substitute the device zone when the chosen zone or local time is invalid.
Withhold stale previews on missing, skipped or repeated local minutes.

The Events workshop is a local draft. The five example views share one
schedule, independent of the routing and role pickers. Keep the preview
channel visible and preserve the selected view when times change. A reset
or a server change discards the draft. No test, save or publish action
follows from a successful preview.

### Series preview

Keep the zone editable for **Once**, **Daily** and **Weekly**. Show
dates and weekdays in the event zone alongside the local start time.
Use UTC on the event card. Preserve elapsed duration and reminder lead
across clock changes. When a selected start is skipped or repeated,
identify the date and withhold the entire preview.

Show the first day in the weekly choices and identify it in writing.
Keep a selectable list of every visible
occurrence and previous and next controls. Add direct date buttons where
space allows. A longer series must show how many dates fit. For an ongoing
series show the event number and **Ongoing**. Require an explicit choice
to remove the limit. Keep the total disabled until that choice is cleared.

Update every preview for the selected occurrence. Hide earlier dates on
invalid input and never borrow signup or waitlist counts from another
date. Keep the [workshop checks](../modules/07-events.md#try-a-series-in-the-workshop)
independent of the routing and permission controls.

### Mesh route preview

Show one source and its outgoing paths in saved order. Use the same
channel labels, languages and written states for the map and the list.
Keep connectors in a separate gutter and mark missing destinations
explicitly. When the planner blocks a message, replace the previous
paths with the reason. A candidate makes no delivery promise.

Keep the list first on phones and let the reader reveal the map. On a
tablet show the map above the route cards. Open details in a sheet on
small screens and return focus to the originating card when it closes.
Use ordinary scrolling and visible buttons. No dragging or hover required.
The source and example choices stay local to the selected server and
independent of the role, channel and webhook alias pickers.

Pair the mesh with a **Single route** tab. Preserve the local example
when changing tabs and discard both drafts on server change. Show the
source and destination languages in text. Label written examples clearly.
On a phone stack the controls above the message. Report an unsupported
direction or missing alias in place of the destination message. Keep
language discovery separate from recorded test evidence and clear that
evidence on the first edit, even if the user later reverses the edit.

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

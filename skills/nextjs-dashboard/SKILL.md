---
name: nextjs-dashboard
description: Implement/review the Next.js dashboard, shared components, mobile/tablet UX, API client usage, and module pages.
---
# Nextjs Dashboard Skill

## Purpose

Implement/review the Next.js dashboard, shared components, mobile/tablet UX, API client usage, and module pages.

## Required operating rules

- Read `AGENTS.md` before making recommendations or code changes.
- Work on one bounded task only.
- Do not invent architecture. If a required behaviour is undefined, document the gap and propose an ADR.
- Do not request or use production secrets.
- Return blocking issues before non-blocking suggestions.

## Standard reading set

- `architecture/08-dashboard-ux.md`
- `architecture/09-responsive-ui-system.md`
- `implementation/08-api-contracts-openapi.md`
- `implementation/23-dashboard-component-patterns.md`
- `implementation/27-dashboard-frontend-contract.md`

## Dashboard checks

Start with the [task board](../../TASKS.md) and use the
[locked checks](../../implementation/28-codex-workspace-setup.md#reproduce-checks).
Report product behavior and visual acceptance separately.

- For product behavior, follow a synthetic server from the catalogue to a
  module. Check display class, grant, activation, capability and setup
  independently. Inspect both initial HTML and the component response
  while switching to a server without data. Verify drafts clear.
- For design, compare the first viewport and the result of an interaction
  at 320, 390, 820 and 1440 pixels. Check enlarged text, keyboard focus,
  touch targets and mobile navigation. Use the real loopback build and
  record the source tree and capture hashes in private review evidence.

In Events, include a time change that crosses midnight, an invalid
local time and a [weekly series](../../modules/07-events.md#try-a-series-in-the-workshop).
Compare the selected occurrence with the Rust results and keep signup
data scoped to that date. In Translations, check a [missing channel and
a recorded copy](../../modules/08-translations-and-language-mesh.md#follow-a-message-through-the-mesh)
in the map, list and details sheet. Test both modules after a server switch.

## Review output format

1. Blocking issues
2. Non-blocking issues
3. Missing tests
4. Missing docs
5. Files/contracts that need updates

## Completion rule

A task is not complete until the relevant acceptance checklist and architecture compliance requirements are satisfied.

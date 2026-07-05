# Codex Prompt — Dashboard Foundation

## Goal

Implement the Next.js dashboard foundation with mobile/iPad-native UX and module control centre skeleton.

## Read

- `architecture/08-dashboard-ux.md`
- `architecture/09-responsive-ui-system.md`
- `implementation/08-api-contracts-openapi.md`
- `implementation/10-local-dev-environment.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/23-dashboard-component-patterns.md`
- `implementation/27-dashboard-frontend-contract.md`

## Tasks

1. Implement layout shell.
2. Implement server selector.
3. Implement top access bar.
4. Implement Module Control Centre skeleton.
5. Implement mobile bottom navigation.
6. Implement iPad/tablet split-panel behaviour.
7. Implement toast system.
8. Implement empty/error/loading states.
9. Implement the shared dashboard component contract from `implementation/27-dashboard-frontend-contract.md`.
10. Wire dashboard API calls through the generated typed API client boundary/stub.
11. Add mobile and tablet Playwright smoke coverage for foundation routes.

## Acceptance criteria

- desktop/tablet/mobile layouts pass smoke tests
- module cards render from manifest data
- Founder chip displays only in top navbar/access drawer
- no module-level badge spam
- no raw `fetch` calls outside the API client layer
- no hardcoded Discord IDs in normal UI
- shared components exist or are stubbed with clear TODOs


## Additional guardrail

Do not create module-specific UI patterns unless they fit inside the shared dashboard component system. If a module needs a new reusable pattern, document it before implementation.

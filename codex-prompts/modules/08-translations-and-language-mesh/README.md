# Codex Prompt — Module 08: Translations And Language Mesh

## Goal

Implement Module 08: Translations And Language Mesh as an isolated TJARVIS module, following the architecture pack and module acceptance checklist.

This module is launch-scope unless the architecture pack says otherwise.

## Flagship bar

Translations must feel unique and premium: single routes, mesh graph, LibreTranslate backend, webhook-native mode, reply/reaction/edit/delete mirroring, loop guard, route pagination, preview modes, metering, throttles, and safe retention.

## Required reading

- `modules/08-translations-and-language-mesh.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/06-module-worker-contract.md`
- `implementation/05-runtime-config-compiler.md`
- `implementation/03-discord-capability-policy.md`
- `implementation/04-rate-limit-idempotency-contract.md`
- `implementation/09-test-strategy.md`
- `implementation/16-codex-agent-operating-model.md`

If this module persists data, also read:

- `implementation/01-database-schema-contract.md`
- `implementation/07-retention-and-cleanup-jobs.md`

If this module uses webhooks/aliases, also read:

- `architecture/10-webhook-alias-manager.md`
- `implementation/12-secrets-and-env-contract.md`

## Branch rule

Create one branch for this module or one slice of this module only.

Suggested branch:

```txt
feature/module-08-translations-and-language-mesh-foundation
```

## Implementation sequence

1. Read and summarise the module spec.
2. Define the module manifest.
3. Define Discord capabilities, events consumed, commands/interactions, and privileged-intent fallback.
4. Define DB migration or document no-persistence decision.
5. Define runtime config shape and compiler integration.
6. Implement backend/module handler skeleton.
7. Implement API endpoints.
8. Implement dashboard module card and configure page.
9. Implement mobile/tablet layout.
10. Implement webhook/alias integration if relevant.
11. Implement audit events, metrics, and tracing.
12. Implement tests from the test strategy.
13. Update docs.
14. Complete module acceptance checklist.

## Forbidden

- Do not modify unrelated modules.
- Do not implement billing provider internals unless this module specifically requires it.
- Do not bypass entitlement checks.
- Do not bypass Discord capability policy.
- Do not hardcode Discord role/channel IDs.
- Do not require ID-pasting for normal users.
- Do not use production secrets.

## Acceptance criteria

The module is only complete when `implementation/15-module-acceptance-checklist.md` is satisfied.

# Codex Prompt — Master Operating Model

You are working on TJARVIS, a premium modular Discord control plane built with Rust + Twilight, Rust + Axum, PostgreSQL, Redis, Next.js, Tailwind, and shadcn/ui.

## Non-negotiable rules

- Do not build all modules at once.
- Do not modify unrelated modules.
- Do not touch production secrets.
- Do not deploy production.
- Do not bypass the architecture pack.
- One module or platform slice per branch.
- Add tests and docs for every implementation.

## Always read first

- `README.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/16-codex-agent-operating-model.md`
- `implementation/17-mcp-tool-access-policy.md`
- relevant module spec
- relevant implementation contracts

## Definition of done

A task is not done until:

- implementation matches the relevant contracts
- tests pass
- docs are updated
- acceptance checklist is satisfied
- architecture compliance review has no blocking issues

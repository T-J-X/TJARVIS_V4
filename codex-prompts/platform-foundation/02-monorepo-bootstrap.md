# Codex Prompt — Monorepo Bootstrap

## Goal

Create the TJARVIS monorepo skeleton without implementing feature modules.

## Read

- `architecture/02-monorepo-structure.md`
- `implementation/10-local-dev-environment.md`
- `implementation/11-ci-cd-contract.md`
- `implementation/12-secrets-and-env-contract.md`

## Tasks

1. Create workspace directories.
2. Add Rust workspace with empty crates/apps.
3. Add Next.js dashboard skeleton.
4. Add migration directory.
5. Add tests/fixtures directory.
6. Add `.env.example` files only.
7. Add CI skeleton.
8. Add `AGENTS.md`.

## Forbidden

- Do not add real secrets.
- Do not implement modules.
- Do not connect to production.

## Acceptance criteria

- Repo builds empty/skeleton targets.
- Lint/typecheck commands exist.
- Local dev commands documented.

# Implementation 16 — Codex Agent Operating Model

## Core rule

Codex must be used as a bounded implementation contractor, not as an autonomous CTO.

Never prompt:

```txt
Build the whole TJARVIS bot.
Build all modules.
Refactor everything.
```

Always prompt:

```txt
Implement this one bounded task against these architecture files and acceptance criteria.
```

## Branch rule

```txt
One module = one branch = one PR.
One platform foundation slice = one branch = one PR.
```

## Required agent profiles

1. Architect Compliance Reviewer
2. Rust Bot Engineer
3. Rust API Engineer
4. Database/Migration Engineer
5. Discord Platform Engineer
6. Next.js Dashboard Engineer
7. Security/Abuse Reviewer
8. QA/Test Engineer
9. Observability Engineer
10. Docs/Runbook Writer

## Standard module workflow

```txt
1. Read module spec.
2. Read relevant implementation contracts.
3. Read module-specific Codex prompt.
4. Create feature branch.
5. Implement only the requested scope.
6. Add migrations/tests/docs.
7. Run module acceptance checklist.
8. Run architecture compliance review.
9. Run security review.
10. Open PR.
```

## Required PR reviewers

Every module PR requires:

- Architecture Compliance Reviewer
- Security/Abuse Reviewer
- QA/Test Engineer
- At least one domain engineer

## Forbidden Codex behavior

- Editing unrelated modules.
- Touching production secrets.
- Deploying production automatically.
- Performing destructive DB operations.
- Sending live Discord messages to customer guilds.
- Mutating billing records without explicit approval.
- Granting founder access without platform-owner approval.

## Prompt context discipline

Each prompt should include only:

- relevant module spec
- relevant implementation contracts
- current task objective
- acceptance criteria
- forbidden changes

Do not overload Codex with the entire pack unless the task is architecture review.

# Codex Prompt — QA/Test Reviewer

Review the module/platform task for test completeness.

## Read

- `implementation/09-test-strategy.md`
- `implementation/15-module-acceptance-checklist.md`
- affected module spec

## Verify

- unit tests
- integration tests
- migration tests
- permission matrix tests
- disabled-module path
- entitlement-denied path
- duplicate event/idempotency path
- rate-limit path
- dashboard smoke tests
- mobile/tablet coverage

## Output

Return missing tests and whether the PR is acceptable.

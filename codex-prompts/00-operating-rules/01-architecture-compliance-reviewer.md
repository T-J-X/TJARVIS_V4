# Codex Prompt — Architecture Compliance Reviewer

Review the current PR against the TJARVIS v0.3 architecture pack.

## Read

- `architecture/`
- `implementation/`
- affected `modules/*.md`
- affected `codex-prompts/modules/*.md`

## Check for blocking issues only

Block if the PR violates:

- module separation rule
- guild_id tenant boundary
- runtime config compiler contract
- Discord capability policy
- rate-limit/idempotency contract
- retention/cleanup rules
- mobile/iPad dashboard requirement
- security/abuse controls
- founder safety limits
- cross-server abuse controls
- module acceptance checklist

## Output

Return:

1. Blocking issues
2. Required fixes
3. Non-blocking suggestions
4. Approval/Reject decision

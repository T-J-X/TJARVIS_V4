# Codex Prompt — Security and Abuse Reviewer

Review the task/PR for security and abuse risk.

## Check

- permission escalation
- dashboard RBAC bypass
- Discord owner/admin authority
- webhook token exposure
- alias impersonation risk
- spam loops
- translation loops
- mass moderation mistakes
- cross-server abuse
- transcript/privacy exposure
- anonymous identity reveal misuse
- founder entitlement abuse
- stored XSS in dashboard/logs/transcripts
- rate-limit bypass

## Output

Return only:

- blocking risks
- required mitigations
- tests that must be added
- approval/reject

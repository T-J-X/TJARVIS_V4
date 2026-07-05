# Implementation 15 — Universal Module Acceptance Checklist

No module is complete until every applicable item is satisfied.

## Scope

- [ ] Module spec reviewed.
- [ ] Contractor prompt used.
- [ ] Module is built in its own branch/PR.
- [ ] No unrelated module changes.

## Manifest

- [ ] Module manifest exists.
- [ ] Module ID stable.
- [ ] Category set.
- [ ] Launch status set.
- [ ] Pricing/access state set.
- [ ] Required Discord capabilities declared.
- [ ] Required privileged intents declared.
- [ ] Intent fallback documented.

## Database

- [ ] Migration exists or no-persistence decision documented.
- [ ] `guild_id` tenant boundary present where needed.
- [ ] Foreign keys defined where appropriate.
- [ ] Unique constraints defined.
- [ ] Indexes match query paths.
- [ ] JSONB shape documented if used.
- [ ] Retention policy implemented if data is retained.

## Backend/runtime

- [ ] Event handlers implemented.
- [ ] Interaction handlers implemented.
- [ ] Slash commands/components/modals defined.
- [ ] Runtime config shape implemented.
- [ ] Runtime config compile path implemented.
- [ ] Disabled-module path works.
- [ ] Entitlement-denied path works.
- [ ] Missing-permission path works.
- [ ] Rate-limit/idempotency behavior implemented.
- [ ] Outbox/job behavior implemented if needed.

## API

- [ ] API routes implemented.
- [ ] RBAC enforced server-side.
- [ ] OpenAPI/typed client updated.
- [ ] Validation implemented.
- [ ] Error responses are useful.

## Dashboard

- [ ] Module card implemented.
- [ ] Expanded quick toggles implemented where relevant.
- [ ] Full configure page implemented where needed.
- [ ] Mobile layout tested.
- [ ] Tablet layout tested.
- [ ] Discord preview implemented where required.
- [ ] Test button implemented where relevant.
- [ ] Success/failure toasts implemented.
- [ ] Inline help/tooltips implemented.

## Webhook/alias

- [ ] Webhook usage declared.
- [ ] Alias support declared.
- [ ] Webhook tokens not exposed/logged.
- [ ] Delivery queue used for non-trivial sends.

## Observability

- [ ] Structured logs added.
- [ ] Metrics added.
- [ ] Tracing spans added.
- [ ] Module health check added.
- [ ] Error grouping signal added.

## Security/abuse

- [ ] Permission escalation reviewed.
- [ ] Spam/loop risk reviewed.
- [ ] Cross-server impact reviewed if applicable.
- [ ] Sensitive data retention reviewed.
- [ ] Founder access does not bypass safety limits.

## Tests

- [ ] Unit tests pass.
- [ ] Integration tests pass.
- [ ] Migration tests pass.
- [ ] Permission matrix tests pass.
- [ ] Duplicate event/idempotency tests pass.
- [ ] Rate-limit path tested.
- [ ] Dashboard smoke tests pass.

## Docs

- [ ] Module docs updated.
- [ ] User-facing setup docs updated.
- [ ] Troubleshooting docs updated.
- [ ] Screenshots added where useful.
- [ ] Runbook updated if needed.

## Review gates

- [ ] Architecture compliance review complete.
- [ ] Security review complete.
- [ ] QA review complete.
- [ ] Product/UX review complete for flagship modules.

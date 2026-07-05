# 04 — Risk Register

## High risks

### 34-module launch quality risk

Mitigation: every module gets a dedicated file, health checks, docs, responsive UX, and minimal viable flagship standard where relevant.

### Events depth risk

Mitigation: Events Studio is flagship and must compete with specialist bots.

### Tickets depth risk

Mitigation: Tickets includes panel builder, forms, claim/assign, private staff controls, transcripts, search, category routing, analytics, and Discord preview.

### Translation cost/retention risk

Mitigation: mesh/high-volume translations are usage-aware; founders included but backend rate limits remain; content is not stored forever by default.

### Privileged intents/review risk

Mitigation: required intents are declared per module; health checks show required capabilities; avoid requesting unnecessary intents globally.

### Mobile complexity risk

Mitigation: mobile-first layouts are mandatory; complex builders get step-based mobile flows.

### Webhook abuse risk

Mitigation: central Webhook & Alias Manager, safe allowed mentions, encrypted webhook tokens, delivery rate limits.

### Billing complexity risk

Mitigation: internal entitlement engine; modules never integrate directly with Stripe/Discord billing.

# Module 12 — Verification & Anti-Raid

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro advanced anti-raid**

## Purpose

Verification gate, captcha/Q&A, holding roles, mass-join detection, lockdown, age/avatar filters.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Preferred**
- Alias support: **Yes**

Webhook and alias use must go through the platform Webhook & Alias Manager. Modules never store raw webhook tokens.

## Preview decision

**Discord preview:** Required

Preview should show exactly how the module output will look in Discord where useful.

## Access/RBAC

Owner and Discord Administrator have full authority. Delegated Discord roles can be granted module-specific `view`, `edit`, and `publish` access from the TJARVIS Access Control page.

## Health checks

- Missing bot permissions.
- Missing role hierarchy.
- Missing channel access.
- Broken synced channel/role/event references.
- Missing webhook capability where required.
- Entitlement/trial/lifetime state.
- Draft/live mismatch.

## Storage and retention

Use typed tables for hot operational records and JSONB for flexible config. Store minimal content where privacy or volume matters. Retention must be explicit in the module implementation.

## MVP quality bar

This module must satisfy the global product bar: no ID-pasting, clean setup, mobile/iPad usable, permission-aware, and not cluttered.

## Try the dashboard example

Open `/server/guild-1111/modules/verification-and-anti-raid` on the
local dashboard. Turn on **Verification gate**, **Anti-Raid** or both.
The five methods change the welcome example. Anti-Raid adds a sample
moderator alert. Both controls start off and reset on a server switch.

Only the disabled module in the original synthetic workspace has this
example. A missing or ambiguous channel, role or module hides it. It
never evaluates a member, collects a challenge answer, changes a role,
or grants access to configuration. The [schema](../implementation/high-risk-schemas/verification-anti-raid-schema.md)
has one module switch. Persisting independent switches still needs a
decision. The lockdown setting controls a separate action.

From `apps/dashboard`, run `node --test tests/verification-example.test.cjs tests/ticket-example.test.cjs`
for the shared fixture checks. With a local production build and Playwright
Chromium available, run `pnpm run test:guild-scope http://127.0.0.1:3000`.
This checks keyboard and touch input, the disabled status, the rendered page
and the server component response after switching servers.

## Local acceptance · join rate

The [offline diagnostic](../crates/modules/src/verification.rs) compares a
trusted, current join count with the configured threshold for the same
guild and time window. It never increments the count. The threshold is
exceeded only when the supplied count is strictly greater. At a threshold
of ten, the eleventh join exceeds it.

- An unavailable member intent stops automatic checks with
  `intent_required`. Manual panels are a separate path.
- Select the evaluation instant independently, then request the count
  for the configured window ending at that instant. Pass the original
  instant to `check_join_rate`. A count from an earlier or later window
  is unavailable even if marked complete and the duration matches.
- A missing, partial or mismatched count cannot stand in for zero.
  Refresh the aggregate after changing the window or evaluation instant.
  The caller still verifies who supplied the count and its completeness.
- Nonpositive settings produce no comparison. Their operational meaning
  remains undecided.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Threshold | Run `cargo test --locked -p tjarvis-modules verification::` for exact boundaries, large counts, disabled settings, unknown intent and stale evidence. |
| Tenant isolation | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch join_rate` with the same synthetic member in two guilds. Updates cannot trigger a join comparison. |
| Privacy and enforcement | The diagnostic stores nothing and accepts no member identity or challenge content. Neither outcome grants a role, rejects a member or activates lockdown. |

The [verification workflow](../implementation/high-risk-schemas/verification-anti-raid-schema.md)
still requires a trusted counter, per-user and per-guild throttles, audited
decisions, a fresh role hierarchy check, owner controls and dashboard tests.

### Verified role preflight

Check a single verified role for an independently authenticated member.
The attempt and role observations must both describe the exact guild,
user, attempt and configured role at the same trusted instant. The caller
must verify expiry, membership continuity, supersession and current
configuration. Never include a challenge answer, risk score or rejection
reason in this check.

| Check | Evidence |
| --- | --- |
| Current evidence | Run `cargo test --locked -p tjarvis-modules --lib verification::verified_role::`. Missing or duplicate observations, uncertain eligibility, non-passed attempts, an unassignable role and unknown or insufficient hierarchy fail closed. |
| Guild isolation | Run `cargo test --locked -p tjarvis-modules --test verified_check`. A second guild can have the same local IDs and a different outcome. A join count supplies no role authority. Recheck both sources after a role change. |

The check cannot grant a role or decide lockdown. The platform still
owns authorization, attempt throttling, duplicate prevention, assignment
and audit. No verification attempt is stored or updated.

### Check the welcome channel before verification

The [welcome channel check](../crates/modules/src/verification/welcome_channel.rs)
answers whether a specific unverified member can see the configured
channel and the bot could post a direct channel message there. Supply
the trusted guild, member and evaluation instant independently, with
one current enabled setting and one matching observation. A missing
or ambiguous record yields no confirmation.

Resolve both sets of permissions after channel overrides. The member
needs visibility. The bot needs its own channel access and posting
capability. Recheck the setting and observation after a role or channel
change. Neither a join count nor a general bot capability is sufficient.

| Check | Command |
| --- | --- |
| Current settings, member visibility and bot access | `cargo test --locked --offline -p tjarvis-modules --lib verification::welcome_channel::` |
| Join and update routes, changed visibility and grant removal | `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch verification_welcome::` |

The synthetic caller assumes confirmed member intent. An absent send
capability or a custom one with the same label blocks the callback.
This diagnostic cannot establish that other channels are hidden. It
does not authenticate a member, verify an answer, grant a role, authorize
delivery or send a message. Current intent, access and membership checks
remain with the platform.

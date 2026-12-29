# Module 05 — Activity & Audit Logging

## Launch status

**Launch**

## Pricing decision

**Basic free, Pro advanced retention/search**

## Purpose

Private moderator notifications, deleted message logs, voice/server/channel/mod events. Core audit service is platform-level.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Preferred**
- Alias support: **Yes**

Webhook and alias use must go through the platform Webhook & Alias Manager. Modules never store raw webhook tokens.

## Preview decision

**Discord preview:** Useful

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

## Local acceptance · staff notification examples

In the [local dashboard](../README.md#run-locally), open **Acme Operations**
and choose **Modules → Activity & Audit Logging → Inspect**. Select a
configuration publication, missing permission or closed ticket. The card
shows a [standard event name](../implementation/21-audit-event-taxonomy.md)
and an illustrative severity. Reload to return to the first example.

The examples contain no actors, targets or messages. Selection stays in
memory and sends nothing. **Disabled** and **Configuration unavailable**
are expected. Creator Hub has no matching configuration snapshot and
shows no example. Unknown servers return a missing page.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Boundary for this slice |
| --- | --- |
| Dashboard | Run `pnpm run test:guild-scope` against the loopback production build. Check keyboard and touch selection, disabled status, narrow phone, tablet, desktop and server isolation. |
| Response identity | From `apps/dashboard`, run `node --test tests/audit-check.test.cjs`. The loopback guard checks the exact component response before forwarding it to the browser. A second request to the same URL cannot reuse the first result. |
| [Server switch](../apps/dashboard/tests/audit-switch.cjs) | Select the closed-ticket example. Check the URL, browser storage and requests during the change. Switch servers without a reload and verify the second page and its component stream contain no example. Reopen the first preview and check the default after reload. |
| API and privacy | Run `cargo test --locked -p tjarvis-api --test anonymous_access`. Anonymous and self-asserted roles see empty records in both fixtures, including with repositories configured. |
| Storage | No history reads, writes, migration or logging of interactions. [Retention, deletion and holds](../docs/adr/2026-12-26-audit-log-mapping.md#consequences-and-impacted-areas) remain open. |
| Operational work | The [router](../docs/compiled-gateway.md) has no approved audit dispatch. Keep delivery off. Real output requires authenticated guild access, approved permission and entitlement checks, synced draft data, alias support, rate limits and duplicate protection. |

This example leaves the full module checklist open. It cannot test Discord
delivery, grant access, publish settings or verify a server's permissions.

### Recheck the staff channel

The [destination check](../crates/modules/src/audit.rs) requires one
enabled configuration and one current confirmation for its exact
default channel. The caller supplies the trusted guild and confirms
both staff-only visibility and effective posting access. A missing,
stale, foreign or duplicate observation makes the destination unavailable.
No fallback channel is selected.

Use `check_default_log_channel` to inspect the current default. To check
the same choice again, keep the result of `select_default_log_channel`
in memory. It holds only the original guild and channel. If staff change
the default from private channel A to healthy channel B, the current
default passes, but A’s `recheck` fails. Select B separately. Switching
guilds also fails, even when the channel identifiers match.

After a channel, role or configuration change, refresh the affected guild.
Pass empty slices while a lookup is incomplete. Call `recheck` with the
independently selected guild, the current evaluation time and fresh results
for both settings and channel access. Matching timestamps alone cannot
prove completeness, freshness or continuous privacy between checks.

| Check | Local evidence |
| --- | --- |
| Private destination | Run `cargo test --locked --offline -p tjarvis-modules --lib audit::` for a changed default, a guild switch, duplicate evidence, lost permissions and recovery. |
| Scoped refresh | Run `cargo test --locked --offline -p tjarvis-bot --test catalogue_dispatch audit_destination`. Check that channel and role updates and deletions request the correct refresh, pending evidence fails and no Audit callback runs. |

The check reads no history or message text and persists nothing. A positive
result establishes channel health only. It cannot grant access or post a
notification. [Permission drift](../implementation/22-permission-health-check-contract.md)
still needs a trusted source of fresh channel and role observations.

### Count alias activity by severity

An authorized reviewer can use the [offline summary](../crates/modules/src/audit/summary.rs)
to answer a narrow question such as how many failed alias operations were
recorded as warnings. Select one exact [alias action](../implementation/21-audit-event-taxonomy.md)
and supply a complete, bounded batch for all five actions in one guild.
The UTC interval includes its start and excludes its end. Total each
[recorded severity](../implementation/high-risk-schemas/activity-audit-logging-schema.md)
without inferring severity from the action.

An empty, complete batch returns zero counts. An incomplete read, a
sensitive row or a malformed or foreign record withholds the entire
summary, even if the selected action differs. Treat a nil event UUID
as missing. Within one batch, identical metadata for the same UUID counts
once. A conflicting copy invalidates the result.

| Acceptance check | Command |
| --- | --- |
| Time bounds, scope and duplicate events | `cargo test --locked --offline -p tjarvis-modules --lib audit::summary::` |
| All five producer actions, shared IDs and private output | `cargo test --locked --offline -p tjarvis-modules --test alias_summary` |

Before any lookup, authorize the reviewer for all five actions in the
requested guild and interval. Check retention and read completeness.
Keep totals private. The calculation reads no actor, alias, target or
message, stores nothing and grants no access. The current audit repository
lacks severity and sensitivity fields. Never invent defaults to connect it.
